mod mcp;
mod skills;
mod wizard;

use anyhow::Result;
use applyos_ai::harness_status;
use applyos_core::{
    atomic_write, audit_provenance_markdown, collapse_plan, compute_dedupe_key,
    contains_word_ascii, detect_board_host, detect_latex_engines,
    evaluate_posting_with_judgment, filter_closing_soon, parse_judgment_by_url,
    render_ics_event, resolve_paths, resolve_runtime_targets, restore_pii,
    scan_posting_integrity, scrub_pii, verification_info, ApplyosStore, CalendarEvent,
    Candidate, CollapseRow, EvaluationResult, InstallScope, JudgmentInput, LatexEngineKind,
    PiiMap, ScoringModel, StoredPosting, TrackerEntry,
};
use applyos_docgen::{
    build_application_pack, build_document_manifest, build_interview_prep, compile_with_existing_latex, validate_profile_value, verify_pdf_ats,
    ApplicationPack, AtsCheckResult, CandidateProfile,
};
use applyos_providers::{
    boards::{fetch_board_for_slug, fetch_posting_detail, parse_registry_companies, scrape_boards_concurrent},
    build_http_client, build_liveness_client, check_liveness, run_external_portal_plugin,
};
use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
    Export {
        #[arg(long)]
        out: Option<PathBuf>,
    },
    Set {
        company: String,
        role: String,
        #[arg(long)]
        status: String,
        #[arg(long, default_value = "")]
        notes: String,
        #[arg(long)]
        date: Option<String>,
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
    /// Guided setup (interactive terminal) or flag-based setup writing `profile.json`; `--from-profile <path>` imports one.
    Setup {
        #[arg(long, conflicts_with = "from_resume")]
        from_profile: Option<PathBuf>,
        /// Import identity + skills from a PDF resume via local pdftotext (nothing is uploaded).
        #[arg(long)]
        from_resume: Option<PathBuf>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        email: Option<String>,
        #[arg(long)]
        location: Option<String>,
        #[arg(long)]
        stage: Option<String>,
        #[arg(long, value_delimiter = ',')]
        skills: Vec<String>,
        #[arg(long)]
        grad_year: Option<u32>,
        #[arg(long)]
        ctc_floor: Option<f64>,
        #[arg(long)]
        stipend_floor: Option<f64>,
        #[arg(long)]
        notice_period: Option<u32>,
        #[arg(long)]
        timezone: Option<String>,
    },
    /// Fetch postings concurrently across native ATS/boards or an external `--format json` plugin into SQLite.
    Scrape {
        #[arg(long, value_delimiter = ',', default_value = "remoteok,remotive,arbeitnow")]
        boards: Vec<String>,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, default_value = "")]
        query: String,
        /// Target market region filter (`all`, `global`, `us`, `eu`, `india`).
        #[arg(long, default_value = "global")]
        market: String,
        /// Optional ISO country filter for multi-country boards (e.g. `USA`, `DEU`, `GBR`, `IND`).
        #[arg(long)]
        country: Option<String>,
        #[arg(long)]
        plugin_cli: Option<PathBuf>,
    },
    /// Score stored postings in SQLite using `framework/scoring.json` + 9 gates.
    Rank {
        #[arg(long, default_value = "*")]
        query: String,
        #[arg(long)]
        profile: Option<PathBuf>,
        #[arg(long)]
        stage: Option<String>,
        #[arg(long, value_delimiter = ',')]
        skills: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        locations: Vec<String>,
        #[arg(long)]
        grad_year: Option<u32>,
        #[arg(long)]
        stipend_floor: Option<f64>,
        #[arg(long)]
        ctc_floor: Option<f64>,
        #[arg(long)]
        notice_period: Option<u32>,
        #[arg(long)]
        timezone: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Staleness threshold in days (flag postings older than N days).
        #[arg(long, default_value_t = 30)]
        max_age: i64,
        /// Judgment file {version, byUrl:{"<url>":{behavioral,career}}} (ADR-0012). Without it scores are flagged incomplete.
        #[arg(long)]
        judgment: Option<PathBuf>,
        /// Zero-token liveness pre-check (Phase 1.3): closed postings are excluded before scoring; could-not-tell is scored with a note.
        #[arg(long)]
        liveness: bool,
        /// Phase C: fetch full live posting text for the top-N passing rows and re-run gates on it (0 = off).
        #[arg(long, default_value_t = 0)]
        verify: usize,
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
        /// Fetch full live posting details over HTTPS when cached/pasted description is empty.
        #[arg(long)]
        fetch: bool,
        #[arg(long)]
        stipend_floor: Option<f64>,
        #[arg(long)]
        ctc_floor: Option<f64>,
        #[arg(long)]
        notice_period: Option<u32>,
        #[arg(long)]
        timezone: Option<String>,
        /// Build CV pack even when a hard-stop gate fails.
        #[arg(long)]
        force: bool,
        /// Judgment file (ADR-0012): single {version,dimensions} for one ref, or {version,byUrl} with --batch.
        #[arg(long)]
        judgment: Option<PathBuf>,
    },
    /// Fetch and display full details for one official posting URL (caching into SQLite).
    Detail {
        url: String,
    },
    /// Analyze missing high-demand skills across archived SQLite postings against profile skills.
    Upskill {
        #[arg(long)]
        profile: Option<PathBuf>,
        #[arg(long, default_value_t = 12)]
        limit: usize,
    },
    /// Generate a grounded STAR + technical interview prep guide for a target role/company.
    Interview {
        #[arg(long)]
        company: String,
        #[arg(long)]
        role: String,
        #[arg(long)]
        url: Option<String>,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long)]
        profile: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        fetch: bool,
    },
    /// Manage application tracker entries in SQLite (`list`, `set`, `import`, `export`).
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
    /// Run deterministic posting-integrity & prompt-injection scan on a local file.
    Guard {
        file: PathBuf,
    },
    /// Audit claim provenance in a markdown story bank or interview prep file.
    Provenance {
        file: PathBuf,
    },
    /// Deterministically scrub or restore emails, phone numbers, and tokens locally.
    Pii {
        #[arg(value_parser = ["scrub", "restore"])]
        action: String,
        /// Input text file.
        file: PathBuf,
        /// Output file path (defaults to stdout when omitted).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Mapping file path (written on scrub, read on restore).
        #[arg(long)]
        map: PathBuf,
        /// Optional exact sensitive tokens to scrub.
        #[arg(long, value_delimiter = ',')]
        tokens: Vec<String>,
    },
    /// List stored postings with closing deadlines within the next N days.
    Deadlines {
        #[arg(long, default_value_t = 14)]
        days: i64,
    },
    /// Export an interview or application deadline to an RFC-5545 `.ics` calendar file.
    Ics {
        #[arg(long)]
        title: String,
        #[arg(long)]
        start: String,
        #[arg(long, default_value_t = 60)]
        duration_minutes: u32,
        #[arg(long, default_value = "")]
        location: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Show configured AI provider, budget caps, and offline fallback status (never prints secrets).
    AiStatus,
    /// Run a native Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio.
    Mcp,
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

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct SkillGapItem {
    skill: String,
    demand_count: usize,
    sample_roles: Vec<String>,
}

const TRACKED_SKILL_TOKENS: &[&str] = &[
    "rust", "typescript", "javascript", "python", "go", "java", "c++", "sql", "sqlite",
    "postgresql", "redis", "kafka", "docker", "kubernetes", "aws", "gcp", "azure", "react",
    "next.js", "node.js", "graphql", "linux", "terraform", "pytorch", "microservices",
];

fn text_has_skill_token(haystack_lower: &str, token: &str) -> bool {
    if token.contains('+') || token.contains('#') || token.contains('.') {
        haystack_lower.contains(token)
    } else {
        contains_word_ascii(haystack_lower, token)
    }
}

pub(crate) fn compute_skill_gaps(
    postings: &[StoredPosting],
    profile_skills: &[String],
    limit: usize,
) -> Vec<SkillGapItem> {
    let owned: Vec<String> = profile_skills.iter().map(|s| s.trim().to_lowercase()).collect();
    let mut freq: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for p in postings {
        let hay = format!("{} {}", p.title, p.description).to_lowercase();
        for &tok in TRACKED_SKILL_TOKENS {
            if owned.iter().any(|s| s == tok) {
                continue;
            }
            if text_has_skill_token(&hay, tok) {
                let entry = freq.entry(tok).or_default();
                let label = format!("{} @ {}", p.title, p.company);
                if entry.len() < 3 && !entry.contains(&label) {
                    entry.push(label);
                } else if !entry.contains(&label) {
                    entry.push(String::new());
                }
            }
        }
    }
    let mut ranked: Vec<SkillGapItem> = freq
        .into_iter()
        .map(|(skill, mut hits)| {
            let count = hits.len();
            hits.retain(|h| !h.is_empty());
            SkillGapItem {
                skill: skill.to_string(),
                demand_count: count,
                sample_roles: hits,
            }
        })
        .collect();
    ranked.sort_by(|a, b| b.demand_count.cmp(&a.demand_count).then_with(|| a.skill.cmp(&b.skill)));
    ranked.truncate(limit);
    ranked
}

pub(crate) fn load_profile_or_default(profile: Option<PathBuf>, profile_dir: &Path) -> Result<CandidateProfile> {
    let explicit = profile.is_some();
    let prof_path = profile.unwrap_or_else(|| profile_dir.join("profile.json"));
    if prof_path.exists() {
        CandidateProfile::from_file(&prof_path)
    } else if explicit {
        // Mirror TS loadProfileFile: an explicitly named missing profile is
        // an error, never a silent default (only the implicit default path
        // may fall back when no profile has been set up yet).
        anyhow::bail!("profile not found: {}", prof_path.display())
    } else {
        Ok(CandidateProfile {
            name: "Candidate".into(),
            email: "you@example.com".into(),
            ..Default::default()
        })
    }
}

struct PackArtifactPaths<'a> {
    ref_url: &'a str,
    company: &'a str,
    title: &'a str,
    md_path: &'a Path,
    tex_path: &'a Path,
    pitch_path: &'a Path,
    manifest_path: &'a Path,
}

/// Build a single machine-readable JSON record for an `apply` run.
fn build_apply_json_entry(
    eval: &EvaluationResult,
    pack: &ApplicationPack,
    artifacts: &PackArtifactPaths<'_>,
    compiled: Option<&(LatexEngineKind, PathBuf)>,
    ats: Option<&AtsCheckResult>,
    compile_note: Option<&str>,
) -> serde_json::Value {
    let mut entry = serde_json::json!({
        "ref": artifacts.ref_url,
        "company": artifacts.company,
        "title": artifacts.title,
        "evaluation": eval,
        "templateKind": pack.template_kind,
        "gaps": pack.gaps,
        "traces": pack.traces,
        "markdownPath": artifacts.md_path,
        "texPath": artifacts.tex_path,
        "pitchPath": artifacts.pitch_path,
        "manifestPath": artifacts.manifest_path,
        "compiled": compiled.map(|(k, p)| serde_json::json!({
            "engine": format!("{k:?}"),
            "pdfPath": p,
        })),
        // Top-level mirror so consumers need not dig into `compiled`.
        "pdfPath": compiled.map(|(_, p)| p),
        "ats": ats,
    });
    // Phase B: a requested-but-unavailable/failed compile is stated, never
    // silent — the Markdown pack beside it is the deliverable.
    if let Some(note) = compile_note {
        entry["compileNote"] = serde_json::json!(note);
    }
    entry
}

fn load_judgment_single(path: &Path) -> Result<JudgmentInput> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("judgment file not readable {}: {e}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| anyhow::anyhow!("judgment file is not valid JSON {}: {e}", path.display()))?;
    JudgmentInput::parse(&value).map_err(|e| anyhow::anyhow!(e))
}

fn load_judgment_by_url(path: &Path) -> Result<std::collections::HashMap<String, JudgmentInput>> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("judgment file not readable {}: {e}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| anyhow::anyhow!("judgment file is not valid JSON {}: {e}", path.display()))?;
    parse_judgment_by_url(&value).map_err(|e| anyhow::anyhow!(e))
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

/// Provider registry embedded at compile time (ADR-0011 H1-02), so the
/// standalone binary seeds company boards without a repo checkout.
const EMBEDDED_REGISTRY: &str =
    include_str!("../../../../applyos/packages/provider/registry.yaml");

pub(crate) fn find_scoring_model(cwd: &std::path::Path) -> ScoringModel {
    match ScoringModel::load_from_cwd(cwd) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

fn find_registry_yaml_text(cwd: &std::path::Path) -> String {
    for p in [
        cwd.join("applyos").join("packages").join("provider").join("registry.yaml"),
        cwd.join("..").join("applyos").join("packages").join("provider").join("registry.yaml"),
    ] {
        if let Ok(text) = std::fs::read_to_string(&p) {
            return text;
        }
    }
    EMBEDDED_REGISTRY.to_string()
}

/// Canonical contract snapshot embedded at compile time (ADR-0011 H3):
/// generated from TS `contractDocument()` into `framework/contract.json`
/// and parity-guarded by `framework.test.ts` on the TS side.
const EMBEDDED_CONTRACT: &str = include_str!("../../../../framework/contract.json");

fn contract_json() -> serde_json::Value {
    let mut doc: serde_json::Value = serde_json::from_str(EMBEDDED_CONTRACT)
        .expect("framework/contract.json must be valid JSON");
    // Keep the Rust CLI's historical top-level aliases working alongside the
    // canonical TS document (`tracker.columns` / `tracker.statuses`).
    let columns = doc["tracker"]["columns"].clone();
    let statuses = doc["tracker"]["statuses"].clone();
    if let Some(obj) = doc.as_object_mut() {
        obj.insert("runtime".into(), serde_json::json!("rust"));
        obj.insert("trackerColumns".into(), columns);
        obj.insert("trackerStatuses".into(), statuses);
    }
    doc
}

fn today_iso() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

fn safe_slug(company: &str, role: &str, ref_url: &str) -> String {
    let raw: String = format!("{company}-{role}")
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let prefix: String = raw.trim_matches('-').chars().take(52).collect();
    let base = if prefix.is_empty() { "posting".to_string() } else { prefix };
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in ref_url.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{base}-{:06x}", hash & 0x00ff_ffff)
}

pub(crate) fn collect_deadline_rows(
    paths: &applyos_core::ResolvedPaths,
) -> Result<Vec<applyos_core::DeadlineRow>> {
    let mut rows: Vec<applyos_core::DeadlineRow> = Vec::new();
    let mut seen_keys: std::collections::HashSet<(String, String, String)> =
        std::collections::HashSet::new();
    if paths.db_path.is_file() {
        if let Ok(store) = ApplyosStore::open(&paths.db_path) {
            if let Ok(db_rows) = store.list_deadline_rows() {
                for row in db_rows {
                    if let Some(ref dl) = row.2 {
                        seen_keys.insert((row.0.to_lowercase(), row.1.to_lowercase(), dl.clone()));
                    }
                    rows.push(row);
                }
            }
        }
    }
    if paths.seen_json_path.is_file() {
        let raw = std::fs::read_to_string(&paths.seen_json_path)?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        let iter: Box<dyn Iterator<Item = &serde_json::Value>> = match &parsed {
            serde_json::Value::Array(arr) => Box::new(arr.iter()),
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::Array(arr)) = map.get("jobs") {
                    Box::new(arr.iter())
                } else {
                    Box::new(map.values())
                }
            }
            _ => Box::new(std::iter::empty()),
        };
        for item in iter {
            let company = item["company"].as_str().unwrap_or("Unknown").to_string();
            let role = item["title"]
                .as_str()
                .or_else(|| item["role"].as_str())
                .unwrap_or("Role")
                .to_string();
            let deadline = item["deadline"].as_str().map(ToString::to_string);
            let url = item["url"].as_str().unwrap_or("").to_string();
            if let Some(ref dl) = deadline {
                if !seen_keys.insert((company.to_lowercase(), role.to_lowercase(), dl.clone())) {
                    continue;
                }
            }
            rows.push((company, role, deadline, url));
        }
    }
    Ok(rows)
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
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "initialized": true,
                    "scope": if paths.is_global { "global" } else { "project" },
                    "dbPath": paths.db_path.display().to_string(),
                    "imported": { "seen": imported_seen, "tracker": imported_csv },
                }))?);
            } else {
                println!(
                    "Initialized native Rust ApplyOS ({}): {} (imported seen={imported_seen}, tracker={imported_csv})",
                    if paths.is_global { "global" } else { "project" },
                    paths.db_path.display()
                );
            }
        }
        Commands::Setup {
            from_profile,
            from_resume,
            name,
            email,
            location,
            stage,
            skills: skill_list,
            grad_year,
            ctc_floor,
            stipend_floor,
            notice_period,
            timezone,
        } => {
            std::fs::create_dir_all(&paths.profile_dir)?;
            let any_flags = name.is_some()
                || email.is_some()
                || location.is_some()
                || stage.is_some()
                || !skill_list.is_empty()
                || grad_year.is_some()
                || ctc_floor.is_some()
                || stipend_floor.is_some()
                || notice_period.is_some()
                || timezone.is_some();
            let mut import_report: Vec<String> = Vec::new();
            let mut profile = if let Some(src_path) = from_profile {
                CandidateProfile::from_file(&src_path)?
            } else if let Some(resume_path) = from_resume {
                // Phase D: conservative local extraction. Only fields the
                // parser could evidence are set; the report printed below
                // states exactly what was/was not extracted. Flags still
                // override/fill via the block below.
                let text = wizard::extract_pdf_text(&resume_path)?;
                let parsed = wizard::parse_resume_text(&text);
                import_report = parsed.report.clone();
                if cli.format != "json" {
                    for line in &parsed.report {
                        println!("{line}");
                    }
                }
                CandidateProfile {
                    schema_version: Some(1),
                    name: parsed.name.unwrap_or_default(),
                    email: parsed.email.unwrap_or_default(),
                    phone: parsed.phone,
                    grad_year: parsed.grad_year,
                    graduation_year: parsed.grad_year,
                    skills: parsed.skills,
                    ..Default::default()
                }
            } else if any_flags {
                CandidateProfile {
                    schema_version: Some(1),
                    name: name.clone().unwrap_or_default(),
                    email: email.clone().unwrap_or_default(),
                    ..Default::default()
                }
            } else if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                let stdin_handle = std::io::stdin();
                let mut input = stdin_handle.lock();
                let mut output = std::io::stdout();
                wizard::run_wizard(&mut input, &mut output)?
            } else {
                anyhow::bail!("setup: pass --name and --email (see --help), or run in a terminal for guided setup");
            };
            if let Some(n) = name {
                profile.name = n;
            }
            if let Some(e) = email {
                profile.email = e;
            }
            if let Some(loc) = location {
                profile.location = Some(loc);
            }
            if let Some(st) = stage {
                profile.stage = Some(st);
            } else if profile.stage.is_none() {
                profile.stage = Some("fresher".into());
            }
            if !skill_list.is_empty() {
                profile.skills = skill_list;
            }
            if let Some(gy) = grad_year {
                profile.grad_year = Some(gy);
            }
            if let Some(cf) = ctc_floor {
                profile.ctc_floor = Some(cf);
            }
            if let Some(sf) = stipend_floor {
                profile.stipend_floor = Some(sf);
            }
            if let Some(np) = notice_period {
                profile.notice_period_days = Some(np);
            }
            if let Some(tz) = timezone {
                profile.timezone = Some(tz);
            }
            if profile.schema_version.is_none() {
                profile.schema_version = Some(1);
            }
            if profile.name.trim().is_empty() || profile.email.trim().is_empty() {
                anyhow::bail!("setup: name and email are required — add --name/--email or complete guided setup (resume import could not evidence them)");
            }
            // Validate before writing (flags, import overrides, and wizard
            // alike): an invalid profile must never reach disk to fail
            // later at rank/apply time with a less actionable error.
            let value = serde_json::to_value(&profile)?;
            for w in validate_profile_value(&value)? {
                eprintln!("warning: profile: {w}");
            }
            let dest = paths.profile_dir.join("profile.json");
            let json = serde_json::to_string_pretty(&profile)?;
            atomic_write(&dest, json.as_bytes())?;
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "saved": true,
                    "profilePath": dest.display().to_string(),
                    "name": profile.name,
                    "email": profile.email,
                    "stage": profile.stage,
                    "skills": profile.skills,
                    "importReport": import_report,
                }))?);
            } else {
                println!("Saved profile: {}", dest.display());
            }
        }
        Commands::Scrape { boards, slug, query, market, country, plugin_cli } => {
            if let Some(ref c) = country {
                std::env::set_var("APPLYOS_COUNTRY", c);
            }
            let mut store = ApplyosStore::open(&paths.db_path)?;
            let (rows, mut warnings) = if let Some(cli_path) = plugin_cli {
                let board_label = boards.first().cloned().unwrap_or_else(|| "plugin".into());
                (run_external_portal_plugin(&cli_path, &board_label, &query, 25).await?, Vec::new())
            } else {
                let client = build_http_client()?;
                if let Some(s) = slug {
                    let b = boards.first().map(String::as_str).unwrap_or("greenhouse");
                    match fetch_board_for_slug(&client, b, &s, &s, &query).await {
                        Ok(rows) => (rows, Vec::new()),
                        Err(e) => (Vec::new(), vec![format!("{b}: {e}")]),
                    }
                } else {
                    let mut seeds = parse_registry_companies(&find_registry_yaml_text(&cwd));
                    let m_low = market.trim().to_lowercase();
                    if m_low != "all" {
                        seeds.retain(|s| s.region == m_low || s.region == "global");
                    }
                    let (rows, mut ws) = scrape_boards_concurrent(&client, &boards, &query, &seeds).await;
                    if m_low != "all" && m_low != "global" {
                        ws.push(format!(
                            "market filter '{m_low}' applies to registry company seeds only; aggregate boards are collected unfiltered and filtered at rank by location"
                        ));
                    }
                    (rows, ws)
                }
            };

            // Audit 0.2 honesty: name what this engine cannot reach instead
            // of silently dropping it. The robots gate is enforced in the
            // shared fetch helper (providers::robots) — denied sources
            // surface above as per-board warnings naming the policy.
            for portal in ["linkedin", "naukri", "internshala", "cutshort", "wellfound", "wayup"] {
                warnings.push(format!(
                    "skipped (engine): {portal} is a standalone CLI only — bun run .agents/skills/{portal}-search/cli/src/cli.ts search"
                ));
            }

            // Collapse same-requisition multi-city rows before storing,
            // mirroring `collapseReqSpread` in the TS scrape flow.
            let plan_source: Vec<CollapseRow> = rows
                .iter()
                .map(|r| CollapseRow {
                    company: r.company.clone(),
                    title: r.title.clone(),
                    location: r.location.clone(),
                    url: r.url.clone(),
                })
                .collect();
            let rows: Vec<_> = collapse_plan(&plan_source)
                .iter()
                .map(|e| {
                    let mut row = rows[e.keep].clone();
                    row.location = e.location.clone();
                    row
                })
                .collect();

            let batch_rows: Vec<StoredPosting> = rows
                .iter()
                .map(|r| {
                    let key = compute_dedupe_key(&r.company, &r.title, r.location.as_deref(), &r.url);
                    StoredPosting {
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
                    }
                })
                .collect();
            store.upsert_postings_batch(&batch_rows)?;
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "rows": rows, "warnings": warnings }))?);
            } else {
                println!("Scraped & stored {} posting(s) into {} ({} warning(s))", rows.len(), paths.db_path.display(), warnings.len());
                for w in warnings {
                    eprintln!("warn: {w}");
                }
            }
        }
        Commands::Rank {
            query,
            profile,
            stage,
            skills: skill_list,
            locations,
            grad_year,
            stipend_floor,
            ctc_floor,
            notice_period,
            timezone,
            limit,
            max_age,
            judgment,
            liveness,
            verify,
        } => {
            let judgment_by_url = match &judgment {
                Some(path) => load_judgment_by_url(path)?,
                None => std::collections::HashMap::new(),
            };
            let mut store = ApplyosStore::open(&paths.db_path)?;
            let model = find_scoring_model(&cwd);
            let prof = load_profile_or_default(profile, &paths.profile_dir)?;
            let cand = Candidate {
                stage: stage.or(prof.stage).unwrap_or_else(|| "experienced".into()),
                skills: if skill_list.is_empty() { prof.skills } else { skill_list },
                locations: if locations.is_empty() { prof.location.into_iter().collect() } else { locations },
                grad_year: grad_year.or(prof.grad_year).or(prof.graduation_year),
                stipend_floor: stipend_floor.or(prof.stipend_floor),
                ctc_floor: ctc_floor.or(prof.ctc_floor),
                notice_period_days: notice_period.or(prof.notice_period_days),
                timezone: timezone.or(prof.timezone),
            };
            let rows = if query.trim() == "*" || query.trim().is_empty() {
                store.list_postings(limit).unwrap_or_default()
            } else {
                store.search_fts(query.trim(), limit).unwrap_or_default()
            };
            // Phase C liveness: concurrent (chunks of 4), order-preserving.
            // Each result stays indexed to its row; closed rows are excluded
            // from scoring exactly as before.
            let live_results: Vec<Option<applyos_core::LivenessResult>> = if liveness {
                let client = build_liveness_client()?;
                let mut out: Vec<Option<applyos_core::LivenessResult>> = vec![None; rows.len()];
                for (chunk_start, chunk) in rows.chunks(4).enumerate() {
                    let mut set = tokio::task::JoinSet::new();
                    for (off, row) in chunk.iter().enumerate() {
                        let c = client.clone();
                        let idx = chunk_start * 4 + off;
                        let url = row.url.clone();
                        set.spawn(async move { (idx, check_liveness(&c, &url).await) });
                    }
                    while let Some(joined) = set.join_next().await {
                        if let Ok((idx, res)) = joined {
                            out[idx] = Some(res);
                        }
                    }
                }
                out
            } else {
                Vec::new()
            };
            let mut scored: Vec<(StoredPosting, EvaluationResult)> = Vec::with_capacity(rows.len());
            for (idx, mut p) in rows.into_iter().enumerate() {
                let live = live_results.get(idx).and_then(|o| o.as_ref());
                let mut live_note: Option<String> = None;
                let mut liveness_str: Option<&str> = None;
                if let Some(live) = live {
                    liveness_str = Some(live.status.as_str());
                    match live.status {
                        applyos_core::LivenessStatus::Closed => {
                            eprintln!("liveness closed: {} ({})", p.url, live.reason);
                            continue;
                        }
                        applyos_core::LivenessStatus::CouldNotTell => {
                            live_note = Some(format!("liveness could-not-tell: {}", live.reason));
                        }
                        applyos_core::LivenessStatus::Open => {}
                    }
                }
                let mut eval = evaluate_posting_with_judgment(
                    &p.title,
                    &p.description,
                    p.location.as_deref(),
                    p.posted_date.as_deref(),
                    Some(max_age),
                    &cand,
                    &model,
                    judgment_by_url.get(&p.url),
                );
                if let Some(note) = live_note {
                    eval.notes.push(note);
                }
                let evidence = if p.description.trim().is_empty() { "none" } else { "stored" };
                eval.verification = Some(verification_info(
                    liveness_str,
                    evidence,
                    &p.description,
                    p.posted_date.as_deref(),
                    max_age,
                ));
                p.rank_score = Some(eval.score);
                p.verdict = Some(eval.verdict.as_str().to_string());
                scored.push((p, eval));
            }
            // Phase C top-N fetch verification: re-run gates on live posting
            // text for the highest-scoring passing rows. A fetch that flips
            // a row to FAIL keeps it visible with pass=false — never
            // presented as verified-eligible.
            if verify > 0 {
                let mut order: Vec<usize> = scored
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, e))| e.pass)
                    .map(|(i, _)| i)
                    .collect();
                order.sort_by(|&a, &b| scored[b].1.score.partial_cmp(&scored[a].1.score).unwrap_or(std::cmp::Ordering::Equal));
                let targets: Vec<usize> = order.into_iter().take(verify).collect();
                if !targets.is_empty() {
                    let client = build_http_client()?;
                    // (description, location) pairs — PostingDetail itself is not nameable here.
                    let mut fetched: std::collections::HashMap<usize, Result<(String, Option<String>), String>> =
                        std::collections::HashMap::new();
                    for chunk in targets.chunks(4) {
                        let mut set = tokio::task::JoinSet::new();
                        for &idx in chunk {
                            let c = client.clone();
                            let url = scored[idx].0.url.clone();
                            set.spawn(async move {
                                let r = fetch_posting_detail(&c, &url).await
                                    .map(|d| (d.description, d.row.location))
                                    .map_err(|e: anyhow::Error| e.to_string());
                                (idx, r)
                            });
                        }
                        while let Some(joined) = set.join_next().await {
                            if let Ok((idx, r)) = joined {
                                fetched.insert(idx, r);
                            }
                        }
                    }
                    for idx in targets {
                        match fetched.remove(&idx) {
                            Some(Ok((fetched_desc, fetched_loc))) if !fetched_desc.trim().is_empty() && fetched_desc.len() > scored[idx].0.description.len() => {
                                let (row, old_eval) = &mut scored[idx];
                                let was_pass = old_eval.pass;
                                row.description = fetched_desc;
                                if row.location.is_none() {
                                    row.location = fetched_loc;
                                }
                                let mut new_eval = evaluate_posting_with_judgment(
                                    &row.title,
                                    &row.description,
                                    row.location.as_deref(),
                                    row.posted_date.as_deref(),
                                    Some(max_age),
                                    &cand,
                                    &model,
                                    judgment_by_url.get(&row.url),
                                );
                                new_eval.verification = Some(verification_info(
                                    Some("open"),
                                    "fetched",
                                    &row.description,
                                    row.posted_date.as_deref(),
                                    max_age,
                                ));
                                if was_pass && !new_eval.pass {
                                    let fails: Vec<String> = new_eval.gates.iter().filter(|g| g.verdict == applyos_core::GateVerdict::FAIL).map(|g| g.gate.clone()).collect();
                                    new_eval.notes.push(format!("verification fetch changed evaluation: now FAIL ({})", fails.join(", ")));
                                } else {
                                    new_eval.notes.push("verified against live posting text (fetched this run)".into());
                                }
                                row.rank_score = Some(new_eval.score);
                                row.verdict = Some(new_eval.verdict.as_str().to_string());
                                *old_eval = new_eval;
                            }
                            Some(Ok(_)) => {
                                scored[idx].1.notes.push("verify fetch returned no fuller description; stored evidence kept".into());
                            }
                            Some(Err(e)) => {
                                let short: String = e.chars().take(160).collect();
                                scored[idx].1.notes.push(format!("verify fetch failed: {short}"));
                            }
                            None => {}
                        }
                    }
                }
            }
            let updated_rows: Vec<StoredPosting> = scored.iter().map(|(p, _)| p.clone()).collect();
            store.upsert_postings_batch(&updated_rows)?;
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&scored)?);
            } else if scored.is_empty() {
                println!("No postings stored yet — nothing to rank. Run `applyos-rs scrape` first (or `apply --batch <file.json>` to build packs from pasted postings), then rank again.");
            } else {
                for (p, ev) in scored {
                    let eligibility = if ev.pass { "eligible" } else { "ineligible" };
                    let checked = if ev.verification.as_ref().map(|v| v.verified).unwrap_or(false) {
                        "checked online"
                    } else {
                        "not checked online"
                    };
                    let incomplete: Vec<String> = ev.explanation.iter().filter(|d| d.status != "scored").map(|d| d.name.clone()).collect();
                    let incomplete_note = if incomplete.is_empty() {
                        String::new()
                    } else {
                        format!(" (incomplete score: {} not scored)", incomplete.join(", "))
                    };
                    println!("[{:.0} · {} · {} · {}] {} — {}{}", ev.score, ev.verdict.as_str(), eligibility, checked, p.title, p.company, incomplete_note);
                }
            }
        }
        Commands::Apply {
            ref_url,
            batch,
            title,
            company,
            description,
            location,
            profile,
            template,
            compile,
            latex_engine,
            out_dir,
            fetch,
            stipend_floor,
            ctc_floor,
            notice_period,
            timezone,
            force,
            judgment,
        } => {
            let prof = load_profile_or_default(profile, &paths.profile_dir)?;
            let custom_tpl = template.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
            let discovery = detect_latex_engines(latex_engine.map(Into::into));
            let model = find_scoring_model(&cwd);
            let target_dir = out_dir.unwrap_or_else(|| paths.output_dir.clone());
            std::fs::create_dir_all(&target_dir)?;

            let is_batch = batch.is_some();
            let (judgment_single, judgment_by_url) = match (&judgment, is_batch) {
                (Some(path), true) => (None, load_judgment_by_url(path)?),
                (Some(path), false) => (Some(load_judgment_single(path)?), std::collections::HashMap::new()),
                (None, _) => (None, std::collections::HashMap::new()),
            };
            let entries: Vec<BatchInputEntry> = if let Some(batch_file) = batch {
                let raw = std::fs::read_to_string(&batch_file)?;
                let items: Vec<BatchInputEntry> = serde_json::from_str(&raw)?;
                if items.is_empty() {
                    anyhow::bail!("batch file {} is empty", batch_file.display());
                }
                items
            } else {
                let u = match ref_url {
                    Some(u) => u,
                    None if title.is_some() || company.is_some() || !description.trim().is_empty() => {
                        format!(
                            "pasted://{}",
                            safe_slug(
                                company.as_deref().unwrap_or("company"),
                                title.as_deref().unwrap_or("role"),
                                &description,
                            )
                        )
                    }
                    None => anyhow::bail!("supply <ref_url>, --batch <file.json>, or --title/--description"),
                };
                vec![BatchInputEntry {
                    ref_url: u,
                    description,
                    title: title.clone(),
                    company: company.clone(),
                    location: location.clone(),
                }]
            };

            let store = ApplyosStore::open(&paths.db_path)?;
            let client = if fetch { Some(build_http_client()?) } else { None };
            let mut json_packs = Vec::with_capacity(entries.len());
            for mut item in entries {
                let mut evidence_source = if item.description.trim().is_empty() { "none" } else { "provided" };
                let detected = detect_board_host(&item.ref_url);
                if item.description.trim().is_empty() {
                    if let Ok(Some(cached)) = store.find_posting_by_url(&item.ref_url) {
                        if !cached.description.is_empty() {
                            item.description = cached.description;
                            evidence_source = "stored";
                        }
                        if item.title.is_none() {
                            item.title = Some(cached.title);
                        }
                        if item.company.is_none() {
                            item.company = Some(cached.company);
                        }
                        if item.location.is_none() {
                            item.location = cached.location;
                        }
                    } else if let Some(ref c) = client {
                        if let Ok(det) = fetch_posting_detail(c, &item.ref_url).await {
                            evidence_source = "fetched";
                            item.description = det.description.clone();
                            if item.title.is_none() {
                                item.title = Some(det.row.title.clone());
                            }
                            if item.company.is_none() {
                                item.company = Some(det.row.company.clone());
                            }
                            if item.location.is_none() {
                                item.location = det.row.location.clone();
                            }
                            let key = compute_dedupe_key(&det.row.company, &det.row.title, det.row.location.as_deref(), &det.row.url);
                            let _ = store.upsert_posting(&StoredPosting {
                                id: det.row.id,
                                dedupe_key: key,
                                title: det.row.title,
                                company: det.row.company,
                                location: det.row.location,
                                posted_date: det.row.date,
                                url: det.row.url,
                                portal: det.row.portal,
                                description: det.description,
                                rank_score: None,
                                verdict: None,
                            });
                        }
                    }
                }
                let role_title = item.title.or_else(|| title.clone()).unwrap_or_else(|| format!("{:?} Role", detected.board));
                let comp = item.company.or_else(|| company.clone()).or(detected.slug).unwrap_or_else(|| "Unknown".into());
                let item_loc = item.location.or_else(|| location.clone());
                let cand = Candidate {
                    stage: prof.stage.clone().unwrap_or_else(|| "experienced".into()),
                    skills: prof.skills.clone(),
                    locations: prof.location.clone().into_iter().collect(),
                    grad_year: prof.grad_year.or(prof.graduation_year),
                    stipend_floor: stipend_floor.or(prof.stipend_floor),
                    ctc_floor: ctc_floor.or(prof.ctc_floor),
                    notice_period_days: notice_period.or(prof.notice_period_days),
                    timezone: timezone.clone().or_else(|| prof.timezone.clone()),
                };
                let item_judgment = judgment_single.as_ref().or_else(|| judgment_by_url.get(&item.ref_url));
                let mut eval = evaluate_posting_with_judgment(&role_title, &item.description, item_loc.as_deref(), None, None, &cand, &model, item_judgment);
                // Phase C: same verification labels as rank. A successful
                // --fetch is an open observation; pasted/stored text is not
                // live-checked this run, so verified stays false there.
                eval.verification = Some(verification_info(
                    if evidence_source == "fetched" { Some("open") } else { None },
                    evidence_source,
                    &item.description,
                    None,
                    30,
                ));
                if !eval.pass && !force {
                    let veto_notes: Vec<String> = eval
                        .gates
                        .iter()
                        .filter(|g| g.verdict == applyos_core::GateVerdict::FAIL)
                        .map(|g| format!("{}: {}", g.gate, g.note))
                        .collect();
                    if cli.format == "json" {
                        json_packs.push(serde_json::json!({
                            "ref": item.ref_url,
                            "company": comp,
                            "title": role_title,
                            "vetoed": true,
                            "reasons": veto_notes,
                            "evaluation": eval,
                        }));
                    } else {
                        println!("Vetoed (skipped, pass --force to override): {role_title} @ {comp} -> {}", veto_notes.join("; "));
                    }
                    continue;
                }
                let pack = build_application_pack(&prof, &comp, &role_title, &item.description, custom_tpl.as_deref(), discovery.moderncv_available);
                let slug = safe_slug(&comp, &role_title, &item.ref_url);
                let md_path = target_dir.join(format!("{slug}-resume.md"));
                let tex_path = target_dir.join(format!("{slug}-cv.tex"));
                let pitch_path = target_dir.join(format!("{slug}-pitch.txt"));
                let manifest_path = target_dir.join(format!("{slug}-manifest.json"));
                atomic_write(&md_path, pack.resume_markdown.as_bytes())?;
                atomic_write(&tex_path, pack.tex.as_bytes())?;
                let pitch_body = format!("Pitch:\n{}\n\nFollow-up:\n{}\n", pack.pitch, pack.follow_up);
                atomic_write(&pitch_path, pitch_body.as_bytes())?;

                // Phase B fallback: Markdown pack is written above regardless;
                // a failed/unavailable compile is recorded, never fatal.
                let (compiled, compile_note) = if compile {
                    match compile_with_existing_latex(&tex_path, &target_dir, latex_engine.map(Into::into)) {
                        Ok(Some(pdf)) => (Some(pdf), None),
                        Ok(None) => (
                            None,
                            Some("no LaTeX engine found — Markdown pack is the deliverable (install LaTeX to also get a PDF)".to_string()),
                        ),
                        Err(e) => (None, Some(format!("LaTeX compile failed: {e} — Markdown pack is the deliverable"))),
                    }
                } else {
                    (None, None)
                };
                let ats_status = compiled.as_ref().map(|(_, pdf)| verify_pdf_ats(pdf, &prof.name, &prof.email));

                let artifacts = PackArtifactPaths {
                    ref_url: &item.ref_url,
                    company: &comp,
                    title: &role_title,
                    md_path: &md_path,
                    tex_path: &tex_path,
                    pitch_path: &pitch_path,
                    manifest_path: &manifest_path,
                };
                let mut manifest_json = build_apply_json_entry(
                    &eval,
                    &pack,
                    &artifacts,
                    compiled.as_ref(),
                    ats_status.as_ref(),
                    compile_note.as_deref(),
                );
                // The manifest FILE is the TS-shaped DocumentManifest
                // (verify_pdf --manifest compatible); stdout carries it
                // under "manifest" alongside the apply summary.
                let document_manifest = build_document_manifest(
                    &pack,
                    &item.ref_url,
                    &role_title,
                    &comp,
                    "profile.json",
                );
                manifest_json["manifest"] = document_manifest.clone();
                // Phase D: manifest ATS facts must describe the compiled PDF
                // when one exists, not the Markdown source.
                if let Some(ats) = &ats_status {
                    if ats.checked {
                        manifest_json["manifest"]["ats"] = serde_json::json!({
                            "extractable": ats.ok,
                            "chars": ats.extracted_chars,
                        });
                    }
                }
                let manifest_str = serde_json::to_string_pretty(&document_manifest)?;
                atomic_write(&manifest_path, manifest_str.as_bytes())?;

                store.upsert_tracker(&TrackerEntry {
                    date: today_iso(),
                    company: comp.clone(),
                    role: role_title.clone(),
                    status: "drafted".into(),
                    fit_rating: format!("{:.0}", eval.score),
                    cv_file: compiled
                        .as_ref()
                        .map(|(_, p)| p.display().to_string())
                        .unwrap_or_else(|| tex_path.display().to_string()),
                    notes: format!("gaps: {}", pack.gaps.join(", ")),
                    url: item.ref_url.clone(),
                    ..Default::default()
                })?;

                if cli.format == "json" {
                    json_packs.push(manifest_json);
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
                    if let Some(note) = &compile_note {
                        println!("  compile: {note}");
                    }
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
        Commands::Detail { url } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let client = build_http_client()?;
            let det = fetch_posting_detail(&client, &url).await?;
            let key = compute_dedupe_key(&det.row.company, &det.row.title, det.row.location.as_deref(), &det.row.url);
            store.upsert_posting(&StoredPosting {
                id: det.row.id.clone(),
                dedupe_key: key,
                title: det.row.title.clone(),
                company: det.row.company.clone(),
                location: det.row.location.clone(),
                posted_date: det.row.date.clone(),
                url: det.row.url.clone(),
                portal: det.row.portal.clone(),
                description: det.description.clone(),
                rank_score: None,
                verdict: None,
            })?;
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&det)?);
            } else {
                println!("{} — {} ({})\n\n{}", det.row.title, det.row.company, det.row.url, det.description);
            }
        }
        Commands::Upskill { profile, limit } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let prof_skills = load_profile_or_default(profile, &paths.profile_dir)
                .map(|p| p.skills)?;
            let postings = store.list_postings(250)?;
            let gaps = compute_skill_gaps(&postings, &prof_skills, limit);
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "postingsAnalyzed": postings.len(),
                    "profileSkills": prof_skills,
                    "topGaps": gaps,
                }))?);
            } else if gaps.is_empty() {
                println!("No skill gaps found across {} stored posting(s).", postings.len());
            } else {
                println!("Top skill gaps across {} posting(s):", postings.len());
                for g in gaps {
                    println!("  {:<14} ({} posting(s)) -> {}", g.skill, g.demand_count, g.sample_roles.join(" | "));
                }
            }
        }
        Commands::Interview { company, role, url, description, profile, out, fetch } => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let prof = load_profile_or_default(profile, &paths.profile_dir)?;
            let mut desc = description;
            if desc.trim().is_empty() {
                if let Some(ref u) = url {
                    if let Ok(Some(cached)) = store.find_posting_by_url(u) {
                        desc = cached.description;
                    } else if fetch {
                        let client = build_http_client()?;
                        if let Ok(det) = fetch_posting_detail(&client, u).await {
                            desc = det.description;
                        }
                    }
                }
            }
            let prep = build_interview_prep(&prof, &company, &role, &desc);
            let slug = safe_slug(&company, &role, url.as_deref().unwrap_or(&role));
            std::fs::create_dir_all(&paths.output_dir)?;
            let dest = out.unwrap_or_else(|| paths.output_dir.join(format!("{slug}-interview-prep.md")));
            atomic_write(&dest, prep.markdown.as_bytes())?;
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "prepPath": dest,
                    "prep": prep,
                }))?);
            } else {
                println!("Wrote interview prep -> {}\n\n{}", dest.display(), prep.markdown);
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
                TrackerSubcommand::Export { out } => {
                    let dest = out.unwrap_or_else(|| paths.tracker_csv_path.clone());
                    let n = store.export_tracker_csv(&dest)?;
                    if cli.format == "json" {
                        println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "exported": n, "path": dest }))?);
                    } else {
                        println!("Exported {n} tracker row(s) safely to {}", dest.display());
                    }
                }
                TrackerSubcommand::Set { company, role, status, notes, date, url } => {
                    let chosen_date = date.unwrap_or_else(today_iso);
                    store.upsert_tracker(&TrackerEntry {
                        date: chosen_date,
                        company: company.clone(),
                        role: role.clone(),
                        status: status.clone(),
                        notes,
                        url,
                        ..Default::default()
                    })?;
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
                let postings = store.list_postings(50).unwrap_or_default();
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
            let html = skills::render_html_report_with_salary(
                if paths.is_global { "global" } else { "project" },
                &rows,
                stored_count,
                Some(cwd.join("salary_data.json").exists()),
            );
            let dest = out.unwrap_or_else(|| paths.output_dir.join("report.html"));
            atomic_write(&dest, html.as_bytes())?;
            println!("Wrote report: {}", dest.display());
        }
        Commands::Contract => {
            println!("{}", serde_json::to_string_pretty(&contract_json())?);
        }
        Commands::Doctor => {
            let runtimes = resolve_runtime_targets(paths.is_global, &cwd, &home);
            let latex = detect_latex_engines(None);
            let store = ApplyosStore::open(&paths.db_path)?;
            let ai_status = harness_status();
            let summary = serde_json::json!({
                "scope": if paths.is_global { "global" } else { "project" },
                "dbPath": paths.db_path,
                "storedPostings": store.count_postings().unwrap_or(0),
                "latex": latex.selected.map(|l| format!("{:?}", l.kind)),
                "moderncvAvailable": latex.moderncv_available,
                "pdftotextAvailable": latex.pdftotext_available,
                "salaryData": cwd.join("salary_data.json").exists(),
                "ai": ai_status,
                "today": today_iso(),
                "runtimeTargets": runtimes.iter().map(|t| t.skills_dir.clone()).collect::<Vec<_>>(),
            });
            println!("{}", serde_json::to_string_pretty(&summary)?);
        }
        Commands::Guard { file } => {
            let text = std::fs::read_to_string(&file)?;
            let findings = scan_posting_integrity(&text);
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&findings)?);
            } else if findings.is_empty() {
                println!("OK: no prompt-injection or hidden-text signals found in {}", file.display());
            } else {
                println!("ALERT: {} integrity signal(s) in {}:", findings.len(), file.display());
                for f in &findings {
                    println!("  - {} (x{}): {}", f.kind, f.count, f.snippet);
                }
            }
        }
        Commands::Provenance { file } => {
            let text = std::fs::read_to_string(&file)?;
            let report = audit_provenance_markdown(&text);
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "Provenance summary for {}: {} entries ({} source-backed, {} user-stated, {} derived-unverified, {} user-cannot-confirm)",
                    file.display(),
                    report.total_entries,
                    report.source_backed,
                    report.user_stated,
                    report.derived_unverified,
                    report.user_cannot_confirm
                );
                for e in &report.entries {
                    if !e.quantified_claims.is_empty() {
                        println!(
                            "  - [line {}] {} ({:?}): claims={}",
                            e.line_start,
                            e.heading,
                            e.status,
                            e.quantified_claims.join(", ")
                        );
                    }
                }
            }
        }
        Commands::Pii {
            action,
            file,
            out,
            map,
            tokens,
        } => {
            let text = std::fs::read_to_string(&file)?;
            if action == "scrub" {
                let res = scrub_pii(&text, &tokens);
                atomic_write(&map, serde_json::to_string_pretty(&res.map)?.as_bytes())?;
                if let Some(dest) = out {
                    atomic_write(&dest, res.scrubbed.as_bytes())?;
                    println!(
                        "Scrubbed {} replacement(s) -> {} (map: {})",
                        res.replacements,
                        dest.display(),
                        map.display()
                    );
                } else {
                    print!("{}", res.scrubbed);
                }
            } else {
                let raw_map = std::fs::read_to_string(&map)?;
                let parsed: PiiMap = serde_json::from_str(&raw_map)?;
                let restored = restore_pii(&text, &parsed);
                if let Some(dest) = out {
                    atomic_write(&dest, restored.as_bytes())?;
                    println!("Restored PII -> {}", dest.display());
                } else {
                    print!("{restored}");
                }
            }
        }
        Commands::Deadlines { days } => {
            let today = chrono::Utc::now().date_naive();
            let rows = collect_deadline_rows(&paths)?;
            let upcoming = filter_closing_soon(&rows, today, days);
            if cli.format == "json" {
                println!("{}", serde_json::to_string_pretty(&upcoming)?);
            } else if upcoming.is_empty() {
                println!("No postings closing within the next {days} day(s).");
            } else {
                println!("Postings closing within {days} day(s):");
                for d in &upcoming {
                    println!(
                        "  - [{}d] {} — {} (deadline {}) {}",
                        d.days_remaining, d.company, d.role, d.deadline, d.url
                    );
                }
            }
        }
        Commands::Ics {
            title,
            start,
            duration_minutes,
            location,
            description,
            out,
        } => {
            let uid = format!("applyos-{}@local", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0));
            let ics = render_ics_event(&CalendarEvent {
                uid,
                title,
                description,
                location,
                start,
                duration_minutes,
            })
            .map_err(|e| anyhow::anyhow!(e))?;
            if let Some(dest) = out {
                atomic_write(&dest, ics.as_bytes())?;
                println!("Wrote calendar event: {}", dest.display());
            } else {
                print!("{ics}");
            }
        }
        Commands::AiStatus => {
            let status = harness_status();
            println!("{}", serde_json::to_string_pretty(&status)?);
        }
        Commands::Mcp => {
            mcp::run_mcp_stdio(&paths, &cwd)?;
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
        // Full TS contract document (shapes/stages), not just tracker lists.
        assert_eq!(c["runtime"].as_str(), Some("rust"));
        assert_eq!(c["candidateStages"].as_array().unwrap().len(), 4);
        assert_eq!(c["shapes"]["providerResult"]["fields"].as_array().unwrap().len(), 6);
        assert_eq!(c["shapes"]["jobPosting"]["fields"].as_array().unwrap().len(), 8);
        assert_eq!(c["tracker"]["columns"].as_array().unwrap().len(), 14);
    }

    #[test]
    fn apply_json_entry_includes_ats_and_traces() {
        let prof = CandidateProfile {
            name: "Asha Rao".into(),
            email: "asha@example.com".into(),
            skills: vec!["Rust".into(), "SQLite".into()],
            ..Default::default()
        };
        let model = ScoringModel::from_embedded().expect("embedded scoring loads");
        let cand = Candidate {
            stage: "fresher".into(),
            skills: prof.skills.clone(),
            locations: vec!["Bengaluru".into()],
            ..Default::default()
        };
        let eval = evaluate_posting_with_judgment("Software Engineer", "Build Rust SQLite systems", Some("Bengaluru"), None, None, &cand, &model, None);
        let pack = build_application_pack(&prof, "Acme", "Software Engineer", "Rust SQLite backend", None, false);
        let ats = AtsCheckResult { checked: true, ok: true, extracted_chars: 180, reason: "ok".into() };
        let artifacts = PackArtifactPaths {
            ref_url: "https://boards.greenhouse.io/acme/jobs/1",
            company: "Acme",
            title: "Software Engineer",
            md_path: Path::new("/tmp/acme-resume.md"),
            tex_path: Path::new("/tmp/acme-cv.tex"),
            pitch_path: Path::new("/tmp/acme-pitch.txt"),
            manifest_path: Path::new("/tmp/acme-manifest.json"),
        };
        let val = build_apply_json_entry(
            &eval,
            &pack,
            &artifacts,
            Some(&(LatexEngineKind::XeLaTeX, PathBuf::from("/tmp/acme-cv.pdf"))),
            Some(&ats),
            None,
        );
        assert!(val.get("compileNote").is_none());
        let noted = build_apply_json_entry(
            &eval,
            &pack,
            &artifacts,
            None,
            None,
            Some("no LaTeX engine found — Markdown pack is the deliverable"),
        );
        assert_eq!(noted["compileNote"], "no LaTeX engine found — Markdown pack is the deliverable");
        assert!(noted["pdfPath"].is_null());
        assert_eq!(val["company"], "Acme");
        assert_eq!(val["pdfPath"], "/tmp/acme-cv.pdf");
        assert_eq!(val["compiled"]["engine"], "XeLaTeX");
        assert_eq!(val["ats"]["extracted_chars"], 180);
        assert_eq!(val["manifestPath"], "/tmp/acme-manifest.json");
    }

    #[test]
    fn compute_skill_gaps_ranks_missing_skills_above_zero() {
        let postings = vec![
            StoredPosting {
                id: "1".into(),
                dedupe_key: "k1".into(),
                title: "Systems Engineer".into(),
                company: "Acme".into(),
                location: None,
                posted_date: None,
                url: "https://acme.example/1".into(),
                portal: "greenhouse".into(),
                description: "Needs Rust, Docker, and Kubernetes experience".into(),
                rank_score: None,
                verdict: None,
            },
            StoredPosting {
                id: "2".into(),
                dedupe_key: "k2".into(),
                title: "Platform Dev".into(),
                company: "Beta".into(),
                location: None,
                posted_date: None,
                url: "https://beta.example/2".into(),
                portal: "lever".into(),
                description: "Kubernetes, Mongo, and Good JavaScript tuning (no Go here)".into(),
                rank_score: None,
                verdict: None,
            },
        ];
        // "java" should not match "JavaScript", and "go" should match standalone word "Go" only cleanly.
        let gaps = compute_skill_gaps(&postings, &["Rust".into(), "Go".into()], 10);
        assert_eq!(gaps[0].skill, "kubernetes");
        assert_eq!(gaps[0].demand_count, 2);
        assert!(!gaps.iter().any(|g| g.skill == "rust" || g.skill == "java" || g.skill == "go"));
        assert_ne!(
            safe_slug("Acme", "SDE", "https://acme.example/1"),
            safe_slug("Acme", "SDE", "https://acme.example/2")
        );
    }
}
