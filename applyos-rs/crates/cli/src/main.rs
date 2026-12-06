mod skills;

use anyhow::Result;
use applyos_core::{
    compute_dedupe_key, detect_board_host, detect_latex_engines, evaluate_posting, resolve_paths,
    resolve_runtime_targets, ApplyosStore, Candidate, EvaluationResult, InstallScope,
    LatexEngineKind, ScoringModel, StoredPosting, TrackerEntry,
};
use applyos_docgen::{
    build_application_pack, compile_with_existing_latex, verify_pdf_ats, ApplicationPack,
    AtsCheckResult, CandidateProfile,
};
use applyos_providers::{
    ats,
    boards::{load_registry_companies, scrape_boards_concurrent},
    build_http_client, run_external_portal_plugin,
};
use clap::{Parser, Subcommand, ValueEnum};
use serde::Deserialize;
use std::path::{Path, PathBuf};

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

#[derive(Debug, Subcommand)]
enum TrackerSubcommand {
    List {
        #[arg(long)]
        status: Option<String>,
    },
    Import {
        #[arg(long)]
        csv_path: Option<PathBuf>,
    },
    Set {
        company: String,
        role: String,
        #[arg(long)]
        status: String,
        #[arg(long, default_value = "")]
        notes: String,
        #[arg(long, default_value = "2026-12-06")]
        date: String,
        #[arg(long, default_value = "")]
        url: String,
    },
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize global or per-project ApplyOS SQLite DB & directories (importing CSV/JSON if present).
    Init {
        #[arg(long)]
        with_skills: bool,
    },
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
    /// Fetch postings concurrently across native ATS/boards or an external `--format json` plugin into SQLite.
    Scrape {
        #[arg(long, value_delimiter = ',', default_value = "remoteok,remotive,arbeitnow")]
        boards: Vec<String>,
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
    /// Build tailored `.md` + `.tex` packs (single posting or `--batch file.json`) and compile via installed LaTeX.
    Apply {
        ref_url: Option<String>,
        #[arg(long)]
        batch: Option<PathBuf>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        company: Option<String>,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long)]
        location: Option<String>,
        #[arg(long)]
        profile: Option<PathBuf>,
        #[arg(long)]
        template: Option<PathBuf>,
        #[arg(long)]
        compile: bool,
        #[arg(long)]
        latex_engine: Option<LatexChoice>,
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Manage application tracker entries in SQLite (`list`, `set`, `import`).
    Tracker {
        #[command(subcommand)]
        sub: TrackerSubcommand,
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
    /// Print the shared ApplyOS machine-readable contract schema.
    Contract,
    /// Show resolved paths, DB status, and runtime skill/agent directories.
    Doctor,
}

#[derive(Debug, Deserialize)]
struct BatchInputEntry {
    #[serde(rename = "ref")]
    ref_url: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    company: Option<String>,
    #[serde(default)]
    location: Option<String>,
}

/// Build a single machine-readable JSON record for an `apply` run.
#[allow(clippy::too_many_arguments)]
fn build_apply_json_entry(
    ref_url: &str,
    company: &str,
    title: &str,
    eval: &EvaluationResult,
    pack: &ApplicationPack,
    md_path: &Path,
    tex_path: &Path,
    compiled: Option<&(LatexEngineKind, PathBuf)>,
    ats: Option<&AtsCheckResult>,
) -> serde_json::Value {
    serde_json::json!({
        "ref": ref_url,
        "company": company,
        "title": title,
        "evaluation": eval,
        "templateKind": pack.template_kind,
        "gaps": pack.gaps,
        "traces": pack.traces,
        "markdownPath": md_path,
        "texPath": tex_path,
        "compiled": compiled.map(|(k, p)| serde_json::json!({
            "engine": format!("{k:?}"),
            "pdfPath": p,
        })),
        "ats": ats,
    })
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
    for p in [
        cwd.join("framework").join("scoring.json"),
        cwd.join("..").join("framework").join("scoring.json"),
    ] {
        if let Ok(m) = ScoringModel::from_file(&p) {
            return m;
        }
    }
    ScoringModel::default()
}

fn find_registry_yaml(cwd: &std::path::Path) -> Option<PathBuf> {
    [
        cwd.join("applyos").join("packages").join("provider").join("registry.yaml"),
        cwd.join("..").join("applyos").join("packages").join("provider").join("registry.yaml"),
    ]
    .into_iter()
    .find(|p| p.is_file())
}

fn contract_json() -> serde_json::Value {
    serde_json::json!({
        "contractVersion": 1,
        "runtime": "rust",
        "trackerColumns": [
            "date", "company", "sector", "role", "role_type", "channel", "status",
            "contact_person", "fit_rating", "notes", "cv_file", "cover_letter_file", "source", "deadline"
        ],
        "trackerStatuses": [
            "drafted", "applied", "interview", "offer", "hired", "rejected",
            "no_response", "offer_declined", "withdrawn"
        ]
    })
}

fn safe_slug(company: &str, role: &str) -> String {
    let raw: String = format!("{company}-{role}")
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    raw.trim_matches('-').chars().take(64).collect()
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let cwd = std::env::current_dir()?;
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let paths = resolve_paths(scope_from_flags(cli.global, cli.project), &cwd, &home);

    match cli.command {
        Commands::Init { with_skills } => {
            for d in [&paths.workspace_dir, &paths.input_dir, &paths.output_dir, &paths.profile_dir] {
                std::fs::create_dir_all(d)?;
            }
            let store = ApplyosStore::open(&paths.db_path)?;
            let imported_seen = store.import_seen_json(&paths.seen_json_path).unwrap_or(0);
            let imported_csv = store.import_tracker_csv(&paths.tracker_csv_path).unwrap_or(0);
            if with_skills {
                let _ = skills::install_skills_for_scope(paths.is_global, &cwd, &home, false)?;
            }
            println!(
                "Initialized native Rust ApplyOS ({}): {} (imported seen={imported_seen}, tracker={imported_csv})",
                if paths.is_global { "global" } else { "project" },
                paths.db_path.display()
            );
        }
        Commands::Setup { name, email, location, stage, skills: skill_list, grad_year } => {
            std::fs::create_dir_all(&paths.profile_dir)?;
            let profile = CandidateProfile {
                schema_version: Some(1),
                name,
                email,
                location,
                stage: Some(stage),
                grad_year,
                skills: skill_list,
                ..Default::default()
            };
            let dest = paths.profile_dir.join("profile.json");
            std::fs::write(&dest, serde_json::to_string_pretty(&profile)?)?;
            println!("Saved profile: {}", dest.display());
        }
        Commands::Scrape { boards, slug, query, plugin_cli } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let (rows, warnings) = if let Some(cli_path) = plugin_cli {
                let board_label = boards.first().cloned().unwrap_or_else(|| "plugin".into());
                (run_external_portal_plugin(&cli_path, &board_label, &query, 25).await?, Vec::new())
            } else {
                let client = build_http_client()?;
                if let Some(s) = slug {
                    let b = boards.first().map(String::as_str).unwrap_or("greenhouse");
                    let rows = match b {
                        "greenhouse" => ats::fetch_greenhouse(&client, &s, &s, &query).await?,
                        "darwinbox" => ats::fetch_darwinbox(&client, &s, &s, &query).await?,
                        "keka" => ats::fetch_keka(&client, &s, &s, &query).await?,
                        "lever" => applyos_providers::boards::fetch_lever(&client, &s, &s, &query).await?,
                        "smartrecruiters" => applyos_providers::boards::fetch_smartrecruiters(&client, &s, &s, &query).await?,
                        "ashby" => applyos_providers::boards::fetch_ashby(&client, &s, &s, &query).await?,
                        other => anyhow::bail!("unsupported explicit slug board '{other}'"),
                    };
                    (rows, Vec::new())
                } else {
                    let seeds = find_registry_yaml(&cwd)
                        .and_then(|p| load_registry_companies(&p).ok())
                        .unwrap_or_default();
                    scrape_boards_concurrent(&client, &boards, &query, &seeds).await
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
                    description: r.description.clone().unwrap_or_default(),
                    rank_score: None,
                    verdict: None,
                })?;
            }
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "rows": rows, "warnings": warnings }))?);
            } else {
                println!("Scraped & stored {} posting(s) into {} ({} warning(s))", rows.len(), paths.db_path.display(), warnings.len());
                for w in warnings {
                    eprintln!("warn: {w}");
                }
            }
        }
        Commands::Rank { query, stage, skills: skill_list, locations, grad_year, limit } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let model = find_scoring_model(&cwd);
            let cand = Candidate { stage, skills: skill_list, locations, grad_year, ..Default::default() };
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
        Commands::Apply { ref_url, batch, title, company, description, location, profile, template, compile, latex_engine, out_dir } => {
            let prof_path = profile.unwrap_or_else(|| paths.profile_dir.join("profile.json"));
            let prof = if prof_path.exists() {
                CandidateProfile::from_file(&prof_path)?
            } else {
                CandidateProfile { name: "Candidate".into(), email: "you@example.com".into(), ..Default::default() }
            };
            let custom_tpl = template.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
            let discovery = detect_latex_engines(latex_engine.map(Into::into));
            let model = find_scoring_model(&cwd);
            let target_dir = out_dir.unwrap_or_else(|| paths.output_dir.clone());
            std::fs::create_dir_all(&target_dir)?;

            let is_batch = batch.is_some();
            let entries: Vec<BatchInputEntry> = if let Some(batch_file) = batch {
                let raw = std::fs::read_to_string(&batch_file)?;
                let items: Vec<BatchInputEntry> = serde_json::from_str(&raw)?;
                if items.is_empty() {
                    anyhow::bail!("batch file {} is empty", batch_file.display());
                }
                items
            } else {
                let u = ref_url.ok_or_else(|| anyhow::anyhow!("supply <ref_url> or --batch <file.json>"))?;
                vec![BatchInputEntry {
                    ref_url: u,
                    description,
                    title: title.clone(),
                    company: company.clone(),
                    location: location.clone(),
                }]
            };

            let store = ApplyosStore::open(&paths.db_path)?;
            let mut json_packs = Vec::with_capacity(entries.len());
            for item in entries {
                let detected = detect_board_host(&item.ref_url);
                let role_title = item.title.or_else(|| title.clone()).unwrap_or_else(|| format!("{:?} Role", detected.board));
                let comp = item.company.or_else(|| company.clone()).or(detected.slug).unwrap_or_else(|| "Unknown".into());
                let item_loc = item.location.or_else(|| location.clone());
                let cand = Candidate {
                    stage: prof.stage.clone().unwrap_or_else(|| "fresher".into()),
                    skills: prof.skills.clone(),
                    locations: prof.location.clone().into_iter().collect(),
                    grad_year: prof.grad_year.or(prof.graduation_year),
                    ..Default::default()
                };
                let eval = evaluate_posting(&role_title, &item.description, item_loc.as_deref(), &cand, &model);
                let pack = build_application_pack(&prof, &comp, &role_title, &item.description, custom_tpl.as_deref(), discovery.moderncv_available);
                let slug = safe_slug(&comp, &role_title);
                let md_path = target_dir.join(format!("{slug}-resume.md"));
                let tex_path = target_dir.join(format!("{slug}-cv.tex"));
                std::fs::write(&md_path, &pack.resume_markdown)?;
                std::fs::write(&tex_path, &pack.tex)?;

                let compiled = if compile {
                    compile_with_existing_latex(&tex_path, &target_dir, latex_engine.map(Into::into))?
                } else {
                    None
                };
                let ats_status = compiled.as_ref().map(|(_, pdf)| verify_pdf_ats(pdf, &prof.name));

                store.upsert_tracker(&TrackerEntry {
                    date: "2026-12-06".into(),
                    company: comp.clone(),
                    role: role_title.clone(),
                    status: "drafted".into(),
                    notes: format!("gaps: {}", pack.gaps.join(", ")),
                    url: item.ref_url.clone(),
                })?;

                if cli.format == "json" {
                    json_packs.push(build_apply_json_entry(
                        &item.ref_url,
                        &comp,
                        &role_title,
                        &eval,
                        &pack,
                        &md_path,
                        &tex_path,
                        compiled.as_ref(),
                        ats_status.as_ref(),
                    ));
                } else {
                    println!(
                        "Pack built [{}]: {} @ {} [{:.0} · {}] -> {} (pdf: {:?}, ats: {:?})",
                        pack.template_kind,
                        role_title,
                        comp,
                        eval.score,
                        eval.verdict.as_str(),
                        tex_path.display(),
                        compiled.map(|(k, p)| format!("{k:?}:{}", p.display())),
                        ats_status.map(|a| a.extracted_chars)
                    );
                }
            }
            if cli.format == "json" {
                let payload = if is_batch {
                    serde_json::json!({ "count": json_packs.len(), "packs": json_packs })
                } else {
                    json_packs.into_iter().next().unwrap_or_else(|| serde_json::json!({}))
                };
                println!("{}", serde_json::to_string_pretty(&payload)?);
            }
        }
        Commands::Tracker { sub } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            match sub {
                TrackerSubcommand::Import { csv_path } => {
                    let src = csv_path.unwrap_or_else(|| paths.tracker_csv_path.clone());
                    let n = store.import_tracker_csv(&src)?;
                    println!("Imported {n} tracker row(s) from {}", src.display());
                }
                TrackerSubcommand::Set { company, role, status, notes, date, url } => {
                    store.upsert_tracker(&TrackerEntry { date, company: company.clone(), role: role.clone(), status: status.clone(), notes, url })?;
                    println!("Updated tracker: {company} / {role} -> {status}");
                }
                TrackerSubcommand::List { status } => {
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
        Commands::Contract => {
            println!("{}", serde_json::to_string_pretty(&contract_json())?);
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
    fn resolves_scope_and_contract_schema() {
        assert_eq!(scope_from_flags(true, false), InstallScope::Global);
        assert_eq!(scope_from_flags(false, true), InstallScope::Project);
        assert_eq!(scope_from_flags(false, false), InstallScope::Auto);
        let c = contract_json();
        assert_eq!(c["trackerColumns"].as_array().unwrap().len(), 14);
        assert_eq!(c["trackerStatuses"].as_array().unwrap().len(), 9);
    }

    #[test]
    fn apply_json_entry_includes_ats_and_traces() {
        let prof = CandidateProfile {
            name: "Asha Rao".into(),
            email: "asha@example.com".into(),
            skills: vec!["Rust".into(), "SQLite".into()],
            ..Default::default()
        };
        let model = ScoringModel::default();
        let cand = Candidate {
            stage: "fresher".into(),
            skills: prof.skills.clone(),
            locations: vec!["Bengaluru".into()],
            ..Default::default()
        };
        let eval = evaluate_posting("Software Engineer", "Build Rust SQLite systems", Some("Bengaluru"), &cand, &model);
        let pack = build_application_pack(&prof, "Acme", "Software Engineer", "Rust SQLite backend", None, false);
        let ats = AtsCheckResult { checked: true, ok: true, extracted_chars: 180, reason: "ok".into() };
        let val = build_apply_json_entry(
            "https://boards.greenhouse.io/acme/jobs/1",
            "Acme",
            "Software Engineer",
            &eval,
            &pack,
            Path::new("/tmp/acme-resume.md"),
            Path::new("/tmp/acme-cv.tex"),
            Some(&(LatexEngineKind::XeLaTeX, PathBuf::from("/tmp/acme-cv.pdf"))),
            Some(&ats),
        );
        assert_eq!(val["company"], "Acme");
        assert_eq!(val["compiled"]["engine"], "XeLaTeX");
        assert_eq!(val["ats"]["extracted_chars"], 180);
    }
}
