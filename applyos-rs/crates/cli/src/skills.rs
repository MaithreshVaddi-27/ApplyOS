use anyhow::Result;
use applyos_core::{atomic_write, resolve_runtime_targets, SupportedRuntime, TrackerEntry};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const MANIFEST_NAME: &str = ".applyos-manifest.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SkillManifest {
    schema_version: u32,
    skills: Vec<String>,
    agents: Vec<String>,
}

fn find_repo_root(start: &Path) -> Option<PathBuf> {
    let mut cur = Some(start);
    while let Some(d) = cur {
        if d.join("AGENTS.md").is_file() && d.join(".claude").is_dir() {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "node_modules" {
            continue;
        }
        let target = dest.join(&name);
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Discover bundled skills from `.claude/skills/`, `applyos/skills/`, and `.agents/skills/` (`*-search` & `source-command-*`).
pub fn discover_bundled_skills(repo_root: &Path) -> Vec<(String, PathBuf)> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for base in [
        repo_root.join(".claude").join("skills"),
        repo_root.join("applyos").join("skills"),
    ] {
        if let Ok(entries) = std::fs::read_dir(&base) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() && p.join("SKILL.md").is_file() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if seen.insert(name.clone()) {
                        out.push((name, p));
                    }
                }
            }
        }
    }
    let portal_base = repo_root.join(".agents").join("skills");
    if let Ok(entries) = std::fs::read_dir(&portal_base) {
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir()
                && (name.ends_with("-search") || name.starts_with("source-command-"))
                && p.join("SKILL.md").is_file()
                && seen.insert(name.clone())
            {
                out.push((name, p));
            }
        }
    }
    out
}

fn is_safe_manifest_entry(entry: &str) -> bool {
    let trimmed = entry.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.starts_with('.')
        || trimmed.contains(['/', '\\'])
    {
        return false;
    }
    let mut comps = Path::new(trimmed).components();
    matches!(comps.next(), Some(std::path::Component::Normal(_))) && comps.next().is_none()
}

fn read_manifest(dir: &Path) -> SkillManifest {
    let p = dir.join(MANIFEST_NAME);
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn install_skills_for_scope(global: bool, cwd: &Path, home: &Path, dry_run: bool) -> Result<(usize, usize)> {
    let compile_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .map(Path::to_path_buf);
    let repo_root = std::env::var_os("APPLYOS_REPO")
        .map(PathBuf::from)
        .filter(|p| p.join("AGENTS.md").is_file() && p.join(".claude").is_dir())
        .or_else(|| find_repo_root(cwd))
        .or_else(|| std::env::current_exe().ok().and_then(|e| find_repo_root(&e)))
        .or_else(|| compile_root.filter(|p| p.join("AGENTS.md").is_file() && p.join(".claude").is_dir()))
        .ok_or_else(|| anyhow::anyhow!("cannot locate ApplyOS skills root (AGENTS.md); set APPLYOS_REPO"))?;

    let skills = discover_bundled_skills(&repo_root);
    let targets = resolve_runtime_targets(global, cwd, home);
    let mut installed_ops = 0usize;
    let mut visited_skill_dirs = BTreeSet::new();

    for target in &targets {
        if !visited_skill_dirs.insert(target.skills_dir.clone()) {
            continue;
        }
        let prev = read_manifest(&target.skills_dir);
        let owned: BTreeSet<String> = prev.skills.into_iter().collect();
        if !dry_run {
            std::fs::create_dir_all(&target.skills_dir)?;
        }
        let mut final_owned: BTreeSet<String> = owned
            .iter()
            .filter(|s| target.skills_dir.join(s).exists())
            .cloned()
            .collect();

        for (name, src) in &skills {
            let dest = target.skills_dir.join(name);
            if dest == *src {
                continue;
            }
            if dest.exists() && !owned.contains(name) {
                // Preserve user-owned pre-existing skills.
                continue;
            }
            if !dry_run {
                copy_dir_recursive(src, &dest)?;
            }
            final_owned.insert(name.clone());
            installed_ops += 1;
        }

        if !dry_run && !final_owned.is_empty() {
            let manifest = SkillManifest {
                schema_version: 1,
                skills: final_owned.into_iter().collect(),
                agents: Vec::new(),
            };
            let json = serde_json::to_string_pretty(&manifest)?;
            atomic_write(&target.skills_dir.join(MANIFEST_NAME), json.as_bytes())?;
        }

        // Also sync read-only agent files where supported (Claude, OpenCode, Factory Droid, Codex).
        if let Some(agents_dir) = &target.agents_dir {
            let (src_dir, ext) = match target.runtime {
                SupportedRuntime::Claude => (repo_root.join(".claude").join("agents"), ".md"),
                SupportedRuntime::OpenCode => (repo_root.join(".opencode").join("agent"), ".md"),
                SupportedRuntime::Factory => (repo_root.join(".factory").join("droids"), ".md"),
                SupportedRuntime::Codex => (repo_root.join(".codex").join("agents"), ".toml"),
                _ => continue,
            };
            if let Ok(entries) = std::fs::read_dir(&src_dir) {
                let prev_a = read_manifest(agents_dir);
                let owned_a: BTreeSet<String> = prev_a.agents.into_iter().collect();
                if !dry_run {
                    std::fs::create_dir_all(agents_dir)?;
                }
                let mut final_a: BTreeSet<String> = owned_a
                    .iter()
                    .filter(|a| agents_dir.join(a).exists())
                    .cloned()
                    .collect();
                for e in entries.flatten() {
                    let p = e.path();
                    let name = e.file_name().to_string_lossy().to_string();
                    if p.is_file() && name.ends_with(ext) {
                        let dest = agents_dir.join(&name);
                        if dest != p && (!dest.exists() || owned_a.contains(&name)) {
                            if !dry_run {
                                std::fs::copy(&p, &dest)?;
                            }
                            final_a.insert(name);
                            installed_ops += 1;
                        }
                    }
                }
                if !dry_run && !final_a.is_empty() {
                    let m = SkillManifest {
                        schema_version: 1,
                        skills: Vec::new(),
                        agents: final_a.into_iter().collect(),
                    };
                    let json = serde_json::to_string_pretty(&m)?;
                    atomic_write(&agents_dir.join(MANIFEST_NAME), json.as_bytes())?;
                }
            }
        }
    }

    Ok((skills.len(), installed_ops))
}

pub fn uninstall_skills_for_scope(global: bool, cwd: &Path, home: &Path) -> usize {
    let targets = resolve_runtime_targets(global, cwd, home);
    let mut removed = 0usize;
    let mut seen = BTreeSet::new();
    for target in targets {
        for dir in std::iter::once(target.skills_dir).chain(target.agents_dir) {
            if !seen.insert(dir.clone()) {
                continue;
            }
            let manifest_path = dir.join(MANIFEST_NAME);
            if !manifest_path.is_file() {
                continue;
            }
            let m = read_manifest(&dir);
            for s in m.skills {
                if !is_safe_manifest_entry(&s) {
                    continue;
                }
                let p = dir.join(s);
                if p.exists() && std::fs::remove_dir_all(&p).is_ok() {
                    removed += 1;
                }
            }
            for a in m.agents {
                if !is_safe_manifest_entry(&a) {
                    continue;
                }
                let p = dir.join(a);
                if p.exists() && std::fs::remove_file(&p).is_ok() {
                    removed += 1;
                }
            }
            let _ = std::fs::remove_file(manifest_path);
        }
    }
    removed
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn render_html_report(scope_label: &str, rows: &[TrackerEntry], stored_count: usize) -> String {
    let trs = if rows.is_empty() {
        "<tr><td colspan=\"5\">No applications tracked yet.</td></tr>".to_string()
    } else {
        rows.iter()
            .map(|r| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    escape_html(&r.date),
                    escape_html(&r.company),
                    escape_html(&r.role),
                    escape_html(&r.status),
                    escape_html(&r.notes)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n\
<meta charset=\"utf-8\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline';\">\n\
<title>ApplyOS Pipeline Report</title>\n\
<style>body{{font-family:system-ui,sans-serif;max-width:960px;margin:2rem auto;padding:0 1rem}}table{{width:100%;border-collapse:collapse}}th,td{{border-bottom:1px solid #e5e7eb;text-align:left;padding:.5rem}}</style>\n\
</head>\n<body>\n\
<h1>ApplyOS Pipeline Report</h1>\n\
<p>Scope: {} · Tracked: {} · Stored SQLite postings: {}</p>\n\
<table><thead><tr><th>Date</th><th>Company</th><th>Role</th><th>Status</th><th>Notes</th></tr></thead>\n\
<tbody>{trs}</tbody></table>\n</body>\n</html>\n",
        escape_html(scope_label),
        rows.len(),
        stored_count
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_report_escapes_script_injection() {
        let html = render_html_report(
            "project",
            &[TrackerEntry {
                date: "2026-12-06".into(),
                company: "<script>alert(1)</script>".into(),
                role: "Dev".into(),
                status: "applied".into(),
                notes: "ok".into(),
                url: "".into(),
                ..Default::default()
            }],
            3,
        );
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!html.contains("<script>alert(1)"));
        assert!(is_safe_manifest_entry("job-scraper"));
        assert!(!is_safe_manifest_entry("../outside"));
        assert!(!is_safe_manifest_entry("/etc/passwd"));
    }
}
