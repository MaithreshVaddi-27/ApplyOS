mod skills;

use anyhow::Result;
use applyos_core::{
    compute_dedupe_key, detect_board_host, detect_latex_engines, evaluate_posting, resolve_paths,
    resolve_runtime_targets, ApplyosStore, Candidate, InstallScope, LatexEngineKind, ScoringModel,
    StoredPosting, TrackerEntry,
};
use applyos_docgen::{
    compile_with_existing_latex, keyword_gaps, render_standalone_cv, select_grounded_bullets,
    CandidateProfile,
};
use applyos_providers::{ats, build_http_client, run_external_portal_plugin};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "applyos-rs", version, about = "ApplyOS native Rust CLI & interactive TUI")]
struct Cli {
    /// Output format (`json` or `table`).
    #[arg(long, global = true, default_value = "table")]
    format: String,

    /// Use global user directories (AppSupport / XDG / AppData).
    #[arg(long, global = true)]
    global: bool,

    /// Use isolated `.applyos/` project workspace.
    #[arg(long, global = true)]
    project: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum LatexChoice {
    Lualatex,
    Xelatex,
    Pdflatex,
}

impl From<LatexChoice> for LatexEngineKind {
    fn from(value: LatexChoice) -> Self {
        match value {
            LatexChoice::Lualatex => Self::LuaLaTeX,
            LatexChoice::Xelatex => Self::XeLaTeX,
            LatexChoice::Pdflatex => Self::PdfLaTeX,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum TrackerAction {
    List,
    Import,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize global or per-project ApplyOS SQLite DB & directories (importing CSV/JSON if present).
    Init,
    /// Standalone setup writing `profile.json`.
    Setup {
        #[arg(long)]
        name: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        location: Option<String>,
        #[arg(long, default_value = "fresher")]
        stage: String,
        #[arg(long, value_delimiter = ',')]
        skills: Vec<String>,
        #[arg(long)]
        grad_year: Option<u32>,
    },
    /// Fetch postings from Greenhouse/Darwinbox/Keka or an external `--format json` plugin into SQLite.
    Scrape {
        #[arg(long, default_value = "greenhouse")]
        board: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, default_value = "")]
        query: String,
        #[arg(long)]
        plugin_cli: Option<PathBuf>,
    },
    /// Score stored postings in SQLite using `framework/scoring.json` + 9 gates.
    Rank {
        #[arg(long, default_value = "*")]
        query: String,
        #[arg(long, default_value = "fresher")]
        stage: String,
        #[arg(long, value_delimiter = ',')]
        skills: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        locations: Vec<String>,
        #[arg(long)]
        grad_year: Option<u32>,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Build tailored `.md` + `.tex` outputs and optionally compile with whichever LaTeX engine exists.
    Apply {
        ref_url: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        company: Option<String>,
        #[arg(long)]
        description: String,
        #[arg(long)]
        location: Option<String>,
        #[arg(long)]
        profile: Option<PathBuf>,
        #[arg(long)]
        compile: bool,
        #[arg(long)]
        latex_engine: Option<LatexChoice>,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Read or import tracker rows into SQLite.
    Tracker {
        action: TrackerAction,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        csv_path: Option<PathBuf>,
    },
    /// Query archived postings via embedded SQLite FTS5.
    Search {
        query: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Launch interactive `ratatui` TUI (or `--snapshot` for non-TTY summary).
    Ui {
        #[arg(long)]
        snapshot: bool,
    },
    /// Inspect installed LaTeX engines across MacTeX / TeX Live / TinyTeX / MiKTeX.
    LatexDetect {
        #[arg(long)]
        engine: Option<LatexChoice>,
    },
    /// Install ApplyOS workflow/engineering skills & read-only agents globally or per-project.
    InstallSkills {
        #[arg(long)]
        dry_run: bool,
    },
    /// Remove ApplyOS-installed skills/agents while preserving user-owned ones.
    UninstallSkills,
    /// Generate an offline CSP-hardened HTML pipeline report.
    Report {
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Show resolved paths, DB status, and runtime skill/agent directories.
    Doctor,
}

fn scope_from_flags(global: bool, project: bool) -> InstallScope {
    if global {
        InstallScope::Global
    } else if project {
        InstallScope::Project
    } else {
        InstallScope::Auto
    }
}

fn find_scoring_model(cwd: &std::path::Path) -> ScoringModel {
    let candidates = [
        cwd.join("framework").join("scoring.json"),
        cwd.join("..").join("framework").join("scoring.json"),
    ];
    for p in candidates {
        if let Ok(m) = ScoringModel::from_file(&p) {
            return m;
        }
    }
    ScoringModel::default()
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let cwd = std::env::current_dir()?;
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let paths = resolve_paths(scope_from_flags(cli.global, cli.project), &cwd, &home);

    match cli.command {
        Commands::Init => {
            for d in [&paths.workspace_dir, &paths.input_dir, &paths.output_dir, &paths.profile_dir] {
                std::fs::create_dir_all(d)?;
            }
            let store = ApplyosStore::open(&paths.db_path)?;
            let imported_seen = store.import_seen_json(&paths.seen_json_path).unwrap_or(0);
            let imported_csv = store.import_tracker_csv(&paths.tracker_csv_path).unwrap_or(0);
            println!(
                "Initialized native Rust ApplyOS ({}): {} (imported seen={imported_seen}, tracker={imported_csv})",
                if paths.is_global { "global" } else { "project" },
                paths.db_path.display()
            );
        }
        Commands::Setup { name, email, location, stage, skills, grad_year } => {
            std::fs::create_dir_all(&paths.profile_dir)?;
            let profile = CandidateProfile {
                schema_version: Some(1),
                name,
                email,
                location,
                stage: Some(stage),
                grad_year,
                skills,
                ..Default::default()
            };
            let dest = paths.profile_dir.join("profile.json");
            std::fs::write(&dest, serde_json::to_string_pretty(&profile)?)?;
            println!("Saved profile: {}", dest.display());
        }
        Commands::Scrape { board, slug, query, plugin_cli } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let rows = if let Some(cli_path) = plugin_cli {
                run_external_portal_plugin(&cli_path, &board, &query, 25).await?
            } else {
                let client = build_http_client()?;
                let s = slug.unwrap_or_else(|| "groww".into());
                match board.as_str() {
                    "greenhouse" => ats::fetch_greenhouse(&client, &s, &s, &query).await?,
                    "darwinbox" => ats::fetch_darwinbox(&client, &s, &s, &query).await?,
                    "keka" => ats::fetch_keka(&client, &s, &s, &query).await?,
                    other => anyhow::bail!("native board '{other}' not mapped (pass --plugin-cli for external portals)"),
                }
            };
            for r in &rows {
                let key = compute_dedupe_key(&r.company, &r.title, r.location.as_deref(), &r.url);
                store.upsert_posting(&StoredPosting {
                    id: r.id.clone(),
                    dedupe_key: key,
                    title: r.title.clone(),
                    company: r.company.clone(),
                    location: r.location.clone(),
                    posted_date: r.date.clone(),
                    url: r.url.clone(),
                    portal: r.portal.clone(),
                    description: String::new(),
                    rank_score: None,
                    verdict: None,
                })?;
            }
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                println!("Scraped & stored {} posting(s) into {}", rows.len(), paths.db_path.display());
            }
        }
        Commands::Rank { query, stage, skills, locations, grad_year, limit } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let model = find_scoring_model(&cwd);
            let cand = Candidate { stage, skills, locations, grad_year, ..Default::default() };
            let fts_q = if query.trim() == "*" || query.trim().is_empty() { "a OR e OR i OR o OR u" } else { query.trim() };
            let rows = store.search_fts(fts_q, limit).unwrap_or_default();
            let mut scored = Vec::new();
            for mut p in rows {
                let eval = evaluate_posting(&p.title, &p.description, p.location.as_deref(), &cand, &model);
                p.rank_score = Some(eval.score);
                p.verdict = Some(eval.verdict.as_str().to_string());
                let _ = store.upsert_posting(&p);
                scored.push((p, eval));
            }
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&scored)?);
            } else {
                for (p, ev) in scored {
                    println!("[{:.0} · {} · pass={}] {} — {}", ev.score, ev.verdict.as_str(), ev.pass, p.title, p.company);
                }
            }
        }
        Commands::Apply { ref_url, title, company, description, location, profile, compile, latex_engine, out_dir } => {
            let prof_path = profile.unwrap_or_else(|| paths.profile_dir.join("profile.json"));
            let prof = if prof_path.exists() {
                CandidateProfile::from_file(&prof_path)?
            } else {
                CandidateProfile { name: "Candidate".into(), email: "you@example.com".into(), ..Default::default() }
            };
            let detected = detect_board_host(&ref_url);
            let role_title = title.unwrap_or_else(|| format!("{:?} Role", detected.board));
            let comp = company.or(detected.slug).unwrap_or_else(|| "Unknown".into());
            let model = find_scoring_model(&cwd);
            let cand = Candidate {
                stage: prof.stage.clone().unwrap_or_else(|| "fresher".into()),
                skills: prof.skills.clone(),
                locations: prof.location.clone().into_iter().collect(),
                grad_year: prof.grad_year.or(prof.graduation_year),
                ..Default::default()
            };
            let eval = evaluate_posting(&role_title, &description, location.as_deref(), &cand, &model);
            let (covered, gaps) = keyword_gaps(&role_title, &description, &prof.skills);
            let bullets = select_grounded_bullets(&prof, &covered, 6);
            let tex = render_standalone_cv(&prof, &bullets);

            let target_dir = out_dir.unwrap_or_else(|| paths.output_dir.clone());
            std::fs::create_dir_all(&target_dir)?;
            let tex_path = target_dir.join("cv.tex");
            std::fs::write(&tex_path, tex)?;

            let compiled = if compile {
                compile_with_existing_latex(&tex_path, &target_dir, latex_engine.map(Into::into))?
            } else {
                None
            };

            let store = ApplyosStore::open(&paths.db_path)?;
            store.upsert_tracker(&TrackerEntry {
                date: "2026-12-06".into(),
                company: comp.clone(),
                role: role_title.clone(),
                status: "drafted".into(),
                notes: format!("gaps: {}", gaps.join(", ")),
                url: ref_url.clone(),
            })?;

            println!(
                "Pack built: {} @ {} [{:.0} · {}] -> {} (pdf: {:?})",
                role_title,
                comp,
                eval.score,
                eval.verdict.as_str(),
                tex_path.display(),
                compiled.map(|(k, p)| format!("{k:?}:{}", p.display()))
            );
        }
        Commands::Tracker { action, status, csv_path } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            match action {
                TrackerAction::Import => {
                    let src = csv_path.unwrap_or_else(|| paths.tracker_csv_path.clone());
                    let n = store.import_tracker_csv(&src)?;
                    println!("Imported {n} tracker row(s) from {}", src.display());
                }
                TrackerAction::List => {
                    let rows = store.list_tracker(status.as_deref())?;
                    if cli.format == "json" {
                        println!("{}", serde_json::to_string_pretty(&rows)?);
                    } else {
                        for r in rows {
                            println!("{} | {} | {} | {}", r.date, r.company, r.role, r.status);
                        }
                    }
                }
            }
        }
        Commands::Search { query, limit } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let rows = store.search_fts(&query, limit)?;
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                for r in rows {
                    println!("{} — {} ({})", r.title, r.company, r.url);
                }
            }
        }
        Commands::Ui { snapshot } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            if snapshot {
                let tracker = store.list_tracker(None)?;
                let postings = store.search_fts("a OR e OR i OR o OR u", 50).unwrap_or_default();
                let state = applyos_tui::TuiState::new(
                    if paths.is_global { "global".into() } else { "project".into() },
                    tracker,
                    postings,
                );
                println!("{}", state.sanity_summary()?);
            } else {
                let label = if paths.is_global { "global".into() } else { "project".into() };
                applyos_tui::run_interactive_tui(label, &store)?;
            }
        }
        Commands::LatexDetect { engine } => {
            let discovery = detect_latex_engines(engine.map(Into::into));
            if let Some(sel) = discovery.selected {
                println!(
                    "Selected: {} ({:?}) — {}",
                    sel.command.display(),
                    sel.distribution,
                    sel.version
                );
            } else {
                println!("No LaTeX engine found; .tex and Markdown outputs remain available.");
            }
        }
        Commands::InstallSkills { dry_run } => {
            let (count, ops) = skills::install_skills_for_scope(paths.is_global, &cwd, &home, dry_run)?;
            println!(
                "Bundled skills: {count}, operations: {ops} ({})",
                if dry_run { "dry-run" } else if paths.is_global { "global" } else { "project" }
            );
        }
        Commands::UninstallSkills => {
            let removed = skills::uninstall_skills_for_scope(paths.is_global, &cwd, &home);
            println!("Removed {removed} ApplyOS skill/agent entry(s).");
        }
        Commands::Report { out } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let rows = store.list_tracker(None)?;
            let stored_count = store.count_postings().unwrap_or(0);
            let html = skills::render_html_report(
                if paths.is_global { "global" } else { "project" },
                &rows,
                stored_count,
            );
            let dest = out.unwrap_or_else(|| paths.output_dir.join("report.html"));
            if let Some(p) = dest.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::write(&dest, html)?;
            println!("Wrote report: {}", dest.display());
        }
        Commands::Doctor => {
            let runtimes = resolve_runtime_targets(paths.is_global, &cwd, &home);
            let latex = detect_latex_engines(None);
            let store = ApplyosStore::open(&paths.db_path)?;
            let summary = serde_json::json!({
                "scope": if paths.is_global { "global" } else { "project" },
                "dbPath": paths.db_path,
                "storedPostings": store.count_postings().unwrap_or(0),
                "latex": latex.selected.map(|l| format!("{:?}", l.kind)),
                "moderncvAvailable": latex.moderncv_available,
                "pdftotextAvailable": latex.pdftotext_available,
                "runtimeTargets": runtimes.iter().map(|t| t.skills_dir.clone()).collect::<Vec<_>>(),
            });
            println!("{}", serde_json::to_string_pretty(&summary)?);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_scope_precedence_cleanly() {
        assert_eq!(scope_from_flags(true, false), InstallScope::Global);
        assert_eq!(scope_from_flags(false, true), InstallScope::Project);
        assert_eq!(scope_from_flags(false, false), InstallScope::Auto);
    }
}
