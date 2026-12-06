//! Grounded LaTeX resume/CV builder compiled via whichever existing LaTeX installation is found.

use anyhow::Result;
use applyos_core::{adapt_latex_source, detect_latex_engines, LatexEngineKind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateProfile {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub location: Option<String>,
    pub summary: Option<String>,
    pub skills: Vec<String>,
}

/// Escape user/posting text cleanly so special chars (`# $ % & _ { } ~ ^ \`) never break LaTeX.
pub fn escape_latex(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\textbackslash{}"),
            '#' | '$' | '%' | '&' | '_' | '{' | '}' => {
                out.push('\\');
                out.push(ch);
            }
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn render_standalone_cv(profile: &CandidateProfile, bullets: &[String]) -> String {
    let contact = std::iter::once(escape_latex(&profile.email))
        .chain(profile.phone.as_deref().map(escape_latex))
        .chain(profile.location.as_deref().map(escape_latex))
        .collect::<Vec<_>>()
        .join(" \\quad|\\quad ");

    let skills = profile.skills.iter().map(|s| escape_latex(s)).collect::<Vec<_>>().join(", ");
    let bullet_items = bullets
        .iter()
        .map(|b| format!("  \\item {}", escape_latex(b)))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "\\documentclass[11pt,a4paper]{{article}}\n\
\\usepackage[T1]{{fontenc}}\n\
\\usepackage[utf8]{{inputenc}}\n\
\\usepackage[margin=0.7in]{{geometry}}\n\
\\pagestyle{{empty}}\n\
\\begin{{document}}\n\
{{\\LARGE \\textbf{{{}}}}}\\\\[2pt]\n\
{contact}\n\n\
\\section*{{Core Skills}}\n\
{skills}\n\n\
\\section*{{Relevant Highlights}}\n\
\\begin{{itemize}}\n\
{bullet_items}\n\
\\end{{itemize}}\n\
\\end{{document}}\n",
        escape_latex(&profile.name)
    )
}

/// Compile a `.tex` file with `-no-shell-escape` across whichever TeX engine is installed,
/// returning `Ok(None)` cleanly if no TeX installation exists on the user's machine.
pub fn compile_with_existing_latex(
    tex_path: &Path,
    out_dir: &Path,
    preferred: Option<LatexEngineKind>,
) -> Result<Option<(LatexEngineKind, PathBuf)>> {
    let discovery = detect_latex_engines(preferred);
    if discovery.available.is_empty() {
        return Ok(None);
    }
    std::fs::create_dir_all(out_dir)?;
    let raw_tex = std::fs::read_to_string(tex_path)?;
    let stem = tex_path.file_stem().and_then(|s| s.to_str()).unwrap_or("cv");
    let pdf_path = out_dir.join(format!("{stem}.pdf"));

    for eng in discovery.available {
        let (adapted_tex, adapted) = adapt_latex_source(&raw_tex, eng.kind);
        let build_tex = if adapted {
            let p = out_dir.join(format!(".adapted-{stem}.tex"));
            std::fs::write(&p, adapted_tex)?;
            p
        } else {
            tex_path.to_path_buf()
        };

        let status = Command::new(&eng.command)
            .args([
                "-interaction=nonstopmode",
                "-halt-on-error",
                "-no-shell-escape",
                &format!("-output-directory={}", out_dir.display()),
            ])
            .arg(&build_tex)
            .status();

        if let Ok(s) = status {
            if s.success() && pdf_path.exists() {
                return Ok(Some((eng.kind, pdf_path)));
            }
        }
    }
    Ok(None)
}
