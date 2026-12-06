use anyhow::Result;
use applyos_core::{
    detect_latex_engines, resolve_paths, resolve_runtime_targets, ApplyosStore, InstallScope,
    LatexEngineKind,
};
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

#[derive(Debug, Subcommand)]
enum Commands {
    /// Initialize global or per-project ApplyOS SQLite DB & directories.
    Init,
    /// Query archived postings via embedded SQLite FTS5.
    Search {
        query: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Launch or summarize interactive TUI pipeline view.
    Ui,
    /// Inspect installed LaTeX engines across MacTeX / TeX Live / TinyTeX / MiKTeX.
    LatexDetect {
        #[arg(long)]
        engine: Option<LatexChoice>,
    },
    /// Show resolved paths and runtime skill/agent directories.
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

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let cwd = std::env::current_dir()?;
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let paths = resolve_paths(scope_from_flags(cli.global, cli.project), &cwd, &home);

    match cli.command {
        Commands::Init => {
            std::fs::create_dir_all(&paths.workspace_dir)?;
            let _store = ApplyosStore::open(&paths.db_path)?;
            println!(
                "Initialized native Rust ApplyOS ({}): {}",
                if paths.is_global { "global" } else { "project" },
                paths.db_path.display()
            );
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
        Commands::Ui => {
            let store = ApplyosStore::open(&paths.db_path)?;
            let tracker = store.list_tracker(None)?;
            let state = applyos_tui::TuiState {
                scope_label: if paths.is_global { "global".into() } else { "project".into() },
                tracker,
                selected: 0,
            };
            println!("{}", state.sanity_summary()?);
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
        Commands::Doctor => {
            let runtimes = resolve_runtime_targets(paths.is_global, &cwd, &home);
            let latex = detect_latex_engines(None);
            let summary = serde_json::json!({
                "scope": if paths.is_global { "global" } else { "project" },
                "dbPath": paths.db_path,
                "latex": latex.selected.map(|l| format!("{:?}", l.kind)),
                "runtimeTargets": runtimes.iter().map(|t| t.skills_dir.clone()).collect::<Vec<_>>(),
            });
            println!("{}", serde_json::to_string_pretty(&summary)?);
        }
    }

    Ok(())
}
