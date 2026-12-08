use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallScope {
    Auto,
    Global,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportedRuntime {
    Claude,
    OpenCode,
    Factory,
    Codex,
    Agents,
    Antigravity,
}

impl SupportedRuntime {
    pub const ALL: &'static [Self] = &[
        Self::Claude,
        Self::OpenCode,
        Self::Factory,
        Self::Codex,
        Self::Agents,
        Self::Antigravity,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPaths {
    pub is_global: bool,
    pub root: PathBuf,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub workspace_dir: PathBuf,
    pub input_dir: PathBuf,
    pub output_dir: PathBuf,
    pub profile_dir: PathBuf,
    pub db_path: PathBuf,
    pub tracker_csv_path: PathBuf,
    pub seen_json_path: PathBuf,
    pub config_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeTarget {
    pub runtime: SupportedRuntime,
    pub skills_dir: PathBuf,
    pub agents_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatexEngineKind {
    LuaLaTeX,
    XeLaTeX,
    PdfLaTeX,
}

impl LatexEngineKind {
    pub fn binary_name(self) -> &'static str {
        match self {
            Self::LuaLaTeX => "lualatex",
            Self::XeLaTeX => "xelatex",
            Self::PdfLaTeX => "pdflatex",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatexDistribution {
    MacTeX,
    TeXLive,
    TinyTeX,
    MiKTeX,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatexEngineInfo {
    pub kind: LatexEngineKind,
    pub command: PathBuf,
    pub version: String,
    pub distribution: LatexDistribution,
}

#[derive(Debug, Clone, Default)]
pub struct LatexDiscovery {
    pub selected: Option<LatexEngineInfo>,
    pub available: Vec<LatexEngineInfo>,
    pub moderncv_available: bool,
    pub pdftotext_available: bool,
}

fn find_project_marker(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(dir) = cur {
        let marker = dir.join(".applyos");
        if marker.exists() {
            return Some(marker);
        }
        cur = dir.parent();
    }
    None
}

fn env_non_empty(key: &str) -> Option<PathBuf> {
    env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn global_os_dirs(home: &Path) -> (PathBuf, PathBuf, PathBuf) {
    if let Some(root) = env_non_empty("APPLYOS_HOME") {
        return (root.clone(), root.clone(), root.join("cache"));
    }
    let cfg = env_non_empty("XDG_CONFIG_HOME")
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| home.join(".config"))
        .join("ApplyOS");
    let data = env_non_empty("XDG_DATA_HOME")
        .or_else(dirs::data_dir)
        .unwrap_or_else(|| home.join(".local").join("share"))
        .join("ApplyOS");
    let cache = env_non_empty("XDG_CACHE_HOME")
        .or_else(dirs::cache_dir)
        .unwrap_or_else(|| home.join(".cache"))
        .join("ApplyOS");
    (cfg, data, cache)
}

/// Resolve OS-standard directories for either `--global` or `--project` (`.applyos/`).
pub fn resolve_paths(scope: InstallScope, cwd: &Path, home: &Path) -> ResolvedPaths {
    let marker = find_project_marker(cwd);
    let (cfg_global, data_global, cache_global) = global_os_dirs(home);

    let use_global = match scope {
        InstallScope::Global => true,
        InstallScope::Project => false,
        InstallScope::Auto => match env::var("APPLYOS_SCOPE").ok().as_deref().map(str::trim) {
            Some("global") => true,
            Some("project") => false,
            _ => marker.is_none() && cfg_global.join("config.json").exists(),
        },
    };

    if use_global {
        let workspace = data_global.join("workspace");
        return ResolvedPaths {
            is_global: true,
            root: data_global.clone(),
            config_dir: cfg_global.clone(),
            data_dir: data_global.clone(),
            cache_dir: cache_global,
            workspace_dir: workspace.clone(),
            input_dir: data_global.join("input"),
            output_dir: data_global.join("output"),
            profile_dir: data_global.join("profile"),
            db_path: workspace.join("applyos.db"),
            tracker_csv_path: workspace.join("job_search_tracker.csv"),
            seen_json_path: workspace.join("seen_jobs.json"),
            config_path: cfg_global.join("config.json"),
        };
    }

    let root = marker.unwrap_or_else(|| cwd.join(".applyos"));
    let workspace = root.join("workspace");
    ResolvedPaths {
        is_global: false,
        root: root.clone(),
        config_dir: root.clone(),
        data_dir: root.clone(),
        cache_dir: root.join("cache"),
        workspace_dir: workspace.clone(),
        input_dir: root.join("input"),
        output_dir: root.join("output"),
        profile_dir: root.join("profile"),
        db_path: workspace.join("applyos.db"),
        tracker_csv_path: workspace.join("job_search_tracker.csv"),
        seen_json_path: workspace.join("seen_jobs.json"),
        config_path: root.join("config.json"),
    }
}

/// Map skill & agent directories across Claude Code, OpenCode, Factory Droid, FreeBuff, Codex CLI, ZCode, and Antigravity.
pub fn resolve_runtime_targets(global: bool, cwd: &Path, home: &Path) -> Vec<RuntimeTarget> {
    SupportedRuntime::ALL
        .iter()
        .map(|&rt| {
            if !global {
                return match rt {
                    SupportedRuntime::Claude => RuntimeTarget {
                        runtime: rt,
                        skills_dir: cwd.join(".claude").join("skills"),
                        agents_dir: Some(cwd.join(".claude").join("agents")),
                    },
                    SupportedRuntime::OpenCode => RuntimeTarget {
                        runtime: rt,
                        skills_dir: cwd.join(".opencode").join("skills"),
                        agents_dir: Some(cwd.join(".opencode").join("agent")),
                    },
                    SupportedRuntime::Factory => RuntimeTarget {
                        runtime: rt,
                        skills_dir: cwd.join(".factory").join("skills"),
                        agents_dir: Some(cwd.join(".factory").join("droids")),
                    },
                    SupportedRuntime::Codex => RuntimeTarget {
                        runtime: rt,
                        skills_dir: cwd.join(".codex").join("skills"),
                        agents_dir: Some(cwd.join(".codex").join("agents")),
                    },
                    SupportedRuntime::Agents | SupportedRuntime::Antigravity => RuntimeTarget {
                        runtime: rt,
                        skills_dir: cwd.join(".agents").join("skills"),
                        agents_dir: None,
                    },
                };
            }

            match rt {
                SupportedRuntime::Claude => RuntimeTarget {
                    runtime: rt,
                    skills_dir: home.join(".claude").join("skills"),
                    agents_dir: Some(home.join(".claude").join("agents")),
                },
                SupportedRuntime::OpenCode => {
                    let cfg = dirs::config_dir().unwrap_or_else(|| home.join(".config"));
                    RuntimeTarget {
                        runtime: rt,
                        skills_dir: cfg.join("opencode").join("skills"),
                        agents_dir: Some(cfg.join("opencode").join("agent")),
                    }
                }
                SupportedRuntime::Factory => RuntimeTarget {
                    runtime: rt,
                    skills_dir: home.join(".factory").join("skills"),
                    agents_dir: Some(home.join(".factory").join("droids")),
                },
                SupportedRuntime::Codex => RuntimeTarget {
                    runtime: rt,
                    skills_dir: home.join(".codex").join("skills"),
                    agents_dir: Some(home.join(".codex").join("agents")),
                },
                SupportedRuntime::Antigravity => RuntimeTarget {
                    runtime: rt,
                    skills_dir: home.join(".gemini").join("antigravity-cli").join("skills"),
                    agents_dir: None,
                },
                SupportedRuntime::Agents => RuntimeTarget {
                    runtime: rt,
                    skills_dir: home.join(".agents").join("skills"),
                    agents_dir: None,
                },
            }
        })
        .collect()
}

fn classify_distribution(cmd: &Path, version_banner: &str) -> LatexDistribution {
    let hay = format!("{}\n{}", cmd.display(), version_banner).to_lowercase();
    if hay.contains("miktex") {
        LatexDistribution::MiKTeX
    } else if hay.contains("tinytex") {
        LatexDistribution::TinyTeX
    } else if hay.contains("mactex") || hay.contains("/library/tex/") {
        LatexDistribution::MacTeX
    } else if hay.contains("texlive") || hay.contains("tex live") {
        LatexDistribution::TeXLive
    } else {
        LatexDistribution::Unknown
    }
}

fn extra_tex_bin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(p) = env_non_empty("APPLYOS_TEX_BIN") {
        dirs.push(p);
    }
    dirs.push(PathBuf::from("/Library/TeX/texbin"));
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".TinyTeX").join("bin").join("universal-darwin"));
        dirs.push(home.join(".TinyTeX").join("bin").join("x86_64-linux"));
        dirs.push(home.join("Library").join("TinyTeX").join("bin").join("universal-darwin"));
    }
    if let Ok(entries) = std::fs::read_dir("/usr/local/texlive") {
        for yr in entries.flatten() {
            let bin = yr.path().join("bin");
            if let Ok(arches) = std::fs::read_dir(&bin) {
                for a in arches.flatten() {
                    if a.path().is_dir() {
                        dirs.push(a.path());
                    }
                }
            }
        }
    }
    dirs
}

fn find_tex_binary(bin: &str) -> Option<PathBuf> {
    let direct = PathBuf::from(bin);
    if Command::new(&direct).arg("--version").output().is_ok_and(|o| o.status.success()) {
        return Some(direct);
    }
    for dir in extra_tex_bin_dirs() {
        let candidate = dir.join(bin);
        if candidate.is_file() && Command::new(&candidate).arg("--version").output().is_ok_and(|o| o.status.success()) {
            return Some(candidate);
        }
    }
    None
}

/// Auto-detect whichever existing LaTeX installation exists across PATH, MacTeX, TeX Live, TinyTeX, MiKTeX, and `APPLYOS_LATEX_CMD`.
pub fn detect_latex_engines(preferred: Option<LatexEngineKind>) -> LatexDiscovery {
    let mut order = vec![
        LatexEngineKind::LuaLaTeX,
        LatexEngineKind::XeLaTeX,
        LatexEngineKind::PdfLaTeX,
    ];
    if let Some(pref) = preferred {
        order.sort_by_key(|k| if *k == pref { 0 } else { 1 });
    }

    let mut available = Vec::new();
    if let Some(custom) = env_non_empty("APPLYOS_LATEX_CMD") {
        if let Ok(out) = Command::new(&custom).arg("--version").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let first_line = text.lines().next().unwrap_or("").trim().to_string();
                let lower = custom.to_string_lossy().to_lowercase();
                let kind = if lower.contains("xelatex") {
                    LatexEngineKind::XeLaTeX
                } else if lower.contains("pdflatex") {
                    LatexEngineKind::PdfLaTeX
                } else {
                    LatexEngineKind::LuaLaTeX
                };
                available.push(LatexEngineInfo {
                    kind,
                    distribution: classify_distribution(&custom, &text),
                    command: custom,
                    version: first_line,
                });
            }
        }
    }

    for kind in order {
        if available.iter().any(|e| e.kind == kind) {
            continue;
        }
        if let Some(path) = find_tex_binary(kind.binary_name()) {
            if let Ok(out) = Command::new(&path).arg("--version").output() {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout);
                    let first_line = text.lines().next().unwrap_or("").trim().to_string();
                    available.push(LatexEngineInfo {
                        kind,
                        distribution: classify_distribution(&path, &text),
                        command: path,
                        version: first_line,
                    });
                }
            }
        }
    }

    let kpse_cmd = find_tex_binary("kpsewhich").unwrap_or_else(|| PathBuf::from("kpsewhich"));
    let moderncv_available = Command::new(kpse_cmd)
        .arg("moderncv.cls")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let pdftotext_available = Command::new("pdftotext")
        .arg("-v")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    LatexDiscovery {
        selected: available.first().cloned(),
        available,
        moderncv_available,
        pdftotext_available,
    }
}

/// Adapt LuaLaTeX/XeLaTeX-oriented font preambles safely when compiling with `pdflatex`.
pub fn adapt_latex_source(tex: &str, engine: LatexEngineKind) -> (String, bool) {
    if engine != LatexEngineKind::PdfLaTeX {
        return (tex.to_string(), false);
    }
    let mut adapted = false;
    let mut out: Vec<String> = Vec::new();
    for line in tex.lines() {
        let trimmed = line.trim_start();
        if trimmed.contains("\\usepackage{fontspec}")
            || (trimmed.contains("\\usepackage[") && trimmed.contains("{fontspec}"))
        {
            out.push("% applyos-adapted for pdflatex:".to_string());
            out.push("\\usepackage[T1]{fontenc}".to_string());
            out.push("\\usepackage[utf8]{inputenc}".to_string());
            adapted = true;
        } else if trimmed.starts_with("\\setmainfont")
            || trimmed.starts_with("\\setsansfont")
            || trimmed.starts_with("\\setmonofont")
            || trimmed.starts_with("\\defaultfontfeatures")
        {
            out.push(format!("% applyos-skipped: {line}"));
            adapted = true;
        } else {
            out.push(line.to_string());
        }
    }
    (out.join("\n") + "\n", adapted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_project_and_global_paths() {
        let tmp = std::env::temp_dir().join("applyos-rs-path-test");
        let p = resolve_paths(InstallScope::Project, &tmp, &tmp);
        assert!(!p.is_global);
        assert_eq!(p.root, tmp.join(".applyos"));
        assert_eq!(p.db_path, tmp.join(".applyos").join("workspace").join("applyos.db"));
    }

    #[test]
    fn adapts_fontspec_for_pdflatex() {
        let src = "\\documentclass{article}\n\\usepackage{fontspec}\n\\begin{document}\nHi\n\\end{document}";
        let (out, adapted) = adapt_latex_source(src, LatexEngineKind::PdfLaTeX);
        assert!(adapted);
        assert!(out.contains("\\usepackage[T1]{fontenc}"));
        assert!(out.contains("\\usepackage[utf8]{inputenc}"));
    }
}
