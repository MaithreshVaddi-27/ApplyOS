#!/usr/bin/env python3
"""Generate docs/ApplyOS-setup-guide.pdf, the setup guide.

Regenerate with: python docs/generate_setup_guide.py
Requires reportlab (pip install reportlab). pypdf is only needed if you want
to inspect the output text afterwards.

The text below follows the repo as it stands today: commands from
.claude/commands/, skills from .claude/skills/, portals from
.agents/skills/*-search, and the framework version from AGENTS.md.
The script stops with an error if a file it relies on has moved.
"""

import datetime
import re
import subprocess
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.platypus import (
    BaseDocTemplate,
    Frame,
    HRFlowable,
    PageBreak,
    PageTemplate,
    Paragraph,
    Preformatted,
    Spacer,
    Table,
    TableStyle,
)

try:
    from reportlab.platypus import TableOfContents
except ImportError:  # reportlab >= 4.3 moved it
    from reportlab.platypus.tableofcontents import TableOfContents

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "ApplyOS-setup-guide.pdf"


def repo_commit():
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            timeout=15,
        )
        return out.stdout.strip() or "unknown"
    except Exception:
        return "unknown"


def framework_version():
    """Single source of truth: AGENTS.md front matter."""
    try:
        text = (ROOT / "AGENTS.md").read_text(encoding="utf-8")[:500]
        m = re.search(r"framework_version:\s*([0-9.]+)", text)
        return m.group(1) if m else "unknown"
    except Exception:
        return "unknown"


GEN_DATE = datetime.date.today().isoformat()
GEN_COMMIT = repo_commit()
VERSION = framework_version()

# Palette: warm paper, ink text, burnt-orange accent. Serif display type and
# dark slate code blocks set this apart from the usual dark-navy template.
BG = HexColor("#FAF6EF")
CARD = HexColor("#FFFFFF")
CARD_EDGE = HexColor("#E3DCCB")
ACCENT = HexColor("#C75B26")
INK = HexColor("#1C2434")
TEXT = HexColor("#3D4451")
MUTED = HexColor("#8A8271")
WARN_BG = HexColor("#FBF3DE")
WARN_EDGE = HexColor("#D97706")
INFO_BG = HexColor("#EAF1EC")
INFO_EDGE = HexColor("#2F7668")
CODE_BG = HexColor("#1C2434")
CODE_TEXT = HexColor("#F5EFE3")
BADGE_BG = HexColor("#1C2434")
BADGE_TEXT = HexColor("#F5EFE3")
ZEBRA = HexColor("#F3EEE2")

W, H = A4


def bg_canvas(canvas, doc):
    canvas.saveState()
    canvas.setFillColor(BG)
    canvas.rect(0, 0, W, H, fill=1, stroke=0)
    canvas.restoreState()


def footer_canvas(canvas, doc):
    bg_canvas(canvas, doc)
    canvas.saveState()
    canvas.setStrokeColor(CARD_EDGE)
    canvas.setLineWidth(0.5)
    canvas.line(20 * mm, 12 * mm, W - 20 * mm, 12 * mm)
    canvas.setFillColor(MUTED)
    canvas.setFont("Helvetica", 7)
    canvas.drawString(20 * mm, 9 * mm, f"ApplyOS Setup Guide  ·  Framework v{VERSION}")
    canvas.drawRightString(W - 20 * mm, 9 * mm, f"page {canvas.getPageNumber()}")
    canvas.restoreState()


class GuideDoc(BaseDocTemplate):
    def afterFlowable(self, flowable):
        if isinstance(flowable, Paragraph) and flowable.style.name == "h1":
            self.notify("TOCEntry", (0, flowable.getPlainText(), self.page, None))


def s(name, **kw):
    base = dict(fontName="Helvetica", textColor=TEXT, leading=14)
    base.update(kw)
    return ParagraphStyle(name, **base)


ST_TITLE = s("title", fontSize=36, leading=40, textColor=INK, alignment=0, fontName="Times-Bold")
ST_SUB = s("sub", fontSize=12, leading=16, textColor=MUTED, alignment=0, fontName="Times-Italic")
ST_H1 = s("h1", fontSize=20, leading=24, fontName="Times-Bold", textColor=INK, spaceBefore=12)
ST_H1SUB = s("h1sub", fontSize=10, leading=13, textColor=MUTED, fontName="Times-Italic")
ST_H2 = s("h2", fontSize=11, leading=14, fontName="Helvetica-Bold", textColor=ACCENT)
ST_P = s("p", fontSize=9.5, leading=14)
ST_SMALL = s("small", fontSize=8, leading=11, textColor=MUTED)
ST_BADGE = s("badge", fontSize=8, leading=11, fontName="Helvetica-Bold", textColor=BADGE_TEXT, alignment=1)
ST_CELL = s("cell", fontSize=8.5, leading=11.5)
ST_CELL_H = s("cellh", fontSize=8.5, leading=11.5, fontName="Helvetica-Bold", textColor=ACCENT)
CODE_STYLE = ParagraphStyle("code", fontName="Courier", fontSize=7.5, leading=10.5, textColor=CODE_TEXT)


def code_block(text):
    t = Table([[Preformatted(text, CODE_STYLE)]], colWidths=[170 * mm])
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), CODE_BG),
        ("BOX", (0, 0), (-1, -1), 0.5, CARD_EDGE),
        ("LEFTPADDING", (0, 0), (-1, -1), 6),
        ("RIGHTPADDING", (0, 0), (-1, -1), 6),
        ("TOPPADDING", (0, 0), (-1, -1), 6),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
    ]))
    return t


def card(title, body):
    inner = [
        [Paragraph(f"<b>{title}</b>", ST_H2)],
        [Paragraph(body, ST_CELL)],
    ]
    t = Table(inner, colWidths=[170 * mm])
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), CARD),
        ("BOX", (0, 0), (-1, -1), 0.5, CARD_EDGE),
        ("LINEBEFORE", (0, 0), (0, -1), 2.5, ACCENT),
        ("LEFTPADDING", (0, 0), (-1, -1), 10),
        ("RIGHTPADDING", (0, 0), (-1, -1), 8),
        ("TOPPADDING", (0, 0), (-1, -1), 5),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
    ]))
    return t


def warn_box(body):
    t = Table([[Paragraph(f"<b>Privacy warning.</b> {body}", ST_CELL)]], colWidths=[170 * mm])
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), WARN_BG),
        ("BOX", (0, 0), (-1, -1), 0.75, WARN_EDGE),
        ("LEFTPADDING", (0, 0), (-1, -1), 8),
        ("RIGHTPADDING", (0, 0), (-1, -1), 8),
        ("TOPPADDING", (0, 0), (-1, -1), 6),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
    ]))
    return t


def info_box(title, body):
    t = Table([[Paragraph(f"<b>{title}.</b> {body}", ST_CELL)]], colWidths=[170 * mm])
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), INFO_BG),
        ("BOX", (0, 0), (-1, -1), 0.75, INFO_EDGE),
        ("LEFTPADDING", (0, 0), (-1, -1), 8),
        ("RIGHTPADDING", (0, 0), (-1, -1), 8),
        ("TOPPADDING", (0, 0), (-1, -1), 6),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
    ]))
    return t


def os_shell_note():
    return info_box(
        "Which shell",
        "The commands in this guide are written for bash or zsh. They work as shown on "
        "macOS and Linux. On Windows, use the PowerShell form where one is given. Plain "
        "<i>cd</i> lines work in both shells. The <i>&amp;&amp;</i> join does not exist in "
        "Windows PowerShell 5.1, so run those lines one at a time there.")


def grid(cards, cols=3):
    rows = [cards[i:i + cols] for i in range(0, len(cards), cols)]
    width = 170 * mm / cols
    built = []
    for r in rows:
        while len(r) < cols:
            r.append((None, None))
        built.append([
            Table([[Paragraph(f"<b>{t}</b>", ST_H2)], [Paragraph(b, ST_SMALL)]],
                  colWidths=[width - 4]) if t else ""
            for t, b in r
        ])
    t = Table(built, colWidths=[170 * mm / cols] * cols, spaceBefore=4, spaceAfter=4)
    t.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), CARD),
        ("BOX", (0, 0), (-1, -1), 0.5, CARD_EDGE),
        ("INNERGRID", (0, 0), (-1, -1), 0.4, CARD_EDGE),
        ("LEFTPADDING", (0, 0), (-1, -1), 6),
        ("RIGHTPADDING", (0, 0), (-1, -1), 6),
        ("TOPPADDING", (0, 0), (-1, -1), 6),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
    ]))
    return t


def section(num, title, sub):
    return [
        Paragraph(f'<font color="#C75B26"><b>{num}</b></font>&nbsp;&nbsp;{title}', ST_H1),
        Paragraph(sub, ST_H1SUB),
        HRFlowable(width="100%", thickness=0.7, color=ACCENT, spaceBefore=3, spaceAfter=6),
    ]


def build():
    # Stop early if the repo has moved and the text below no longer matches it.
    for p in [".claude/commands/apply.md", ".claude/skills/job-scraper/SKILL.md",
              "applyos/packages/provider/registry.yaml", "AGENTS.md",
              "applyos-rs/crates/cli/Cargo.toml"]:
        assert (ROOT / p).is_file(), f"missing: {p}"

    story = []
    sec_cover(story)
    sec_prerequisites(story)
    sec_agent(story)
    sec_clone(story)
    sec_bun(story)
    sec_latex(story)
    sec_setup(story)
    sec_commands(story)
    sec_engine(story)
    sec_skills(story)
    sec_portals(story)
    sec_workflow(story)
    sec_verify(story)
    sec_files(story)

    doc = GuideDoc(str(OUT), pagesize=A4, leftMargin=20 * mm, rightMargin=20 * mm,
                   topMargin=15 * mm, bottomMargin=18 * mm,
                   title="ApplyOS Setup Guide",
                   author="ApplyOS contributors")
    frame = Frame(doc.leftMargin, doc.bottomMargin, doc.width, doc.height, id="main")
    doc.addPageTemplates([PageTemplate(id="all", frames=[frame], onPage=footer_canvas)])
    doc.multiBuild(story)
    print(f"wrote {OUT} ({OUT.stat().st_size} bytes, framework v{VERSION})")


def sec_cover(story):
    story += [Spacer(1, 30),
              Paragraph("ApplyOS", ST_TITLE),
              Spacer(1, 10),
              Paragraph("Setup guide", ST_SUB),
              Spacer(1, 4),
              Paragraph("India and global remote roles, searched and scored on your own machine", ST_SUB),
              Spacer(1, 8)]
    badges = Table([[
        Paragraph(f"Framework v{VERSION}", ST_BADGE),
        Paragraph("Any AI agent, or no agent", ST_BADGE),
        Paragraph("LaTeX CV, resume and cover", ST_BADGE),
        Paragraph("13 portal CLIs", ST_BADGE),
    ]], colWidths=[42.5 * mm] * 4)
    badges.setStyle(TableStyle([
        ("BACKGROUND", (0, 0), (-1, -1), BADGE_BG),
        ("BOX", (0, 0), (-1, -1), 0.5, ACCENT),
        ("INNERGRID", (0, 0), (-1, -1), 0.4, ACCENT),
        ("ALIGN", (0, 0), (-1, -1), "CENTER"),
        ("TOPPADDING", (0, 0), (-1, -1), 4),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
    ]))
    toc = TableOfContents()
    toc.levelStyles = [
        ParagraphStyle("toc0", fontName="Helvetica", fontSize=10, leading=15,
                       textColor=TEXT, leftIndent=0, firstLineIndent=0, spaceBefore=2),
    ]
    story += [badges, Spacer(1, 6),
              Paragraph(f"Generated {GEN_DATE} from commit {GEN_COMMIT}. Regenerate it with "
                        "<i>python docs/generate_setup_guide.py</i> whenever the repo changes.", ST_SMALL),
              Spacer(1, 4),
              Paragraph("This guide takes you from an empty folder to a ranked shortlist and a tailored CV. "
                        "You can stop at the engines alone if you prefer: the <i>applyos</i> and "
                        "<i>applyos-rs</i> commands work without any agent attached.", ST_P),
              Spacer(1, 6),
              Paragraph("<b>Contents</b>", ST_H2),
              toc,
              PageBreak()]


def sec_prerequisites(story):
    story += section("1", "Prerequisites", "Install these first. Everything else in the guide assumes they are present.")
    story.append(os_shell_note())
    story.append(Spacer(1, 4))
    story.append(grid([
        ("AI coding agent (optional)", "Claude Code, OpenCode, Codex CLI, Factory Droid, FreeBuff, Google Antigravity, ZCode, or any agent that reads AGENTS.md. The CLI engines also run on their own."),
        ("Python 3.10+", "Used by the salary lookup, the rank-state tooling, PDF checks, and the repo guard scripts. Standard library only, nothing to install."),
        ("Bun", "Runs the portal CLIs and the TypeScript engine. The applyos workspace pins 1.4.3 in its package manifest; a newer 1.4.x works fine."),
        ("Rust 1.75+", "Builds the native applyos-rs binary: CLI, terminal UI, and MCP server. Install it from rustup.rs if cargo is missing."),
        ("LaTeX with lualatex", "TeX Live, MacTeX, TinyTeX, or MiKTeX. This compiles the CV, resume, and cover letter templates."),
        ("pdftotext (optional)", "Part of Poppler. The ATS check uses it when pypdf is unavailable, and falls back gracefully either way."),
    ], cols=3))
    story.append(Spacer(1, 4))
    story.append(warn_box("Use a <b>private repository</b> for your own search. <i>/setup</i> writes your name, "
                          "contact details, work history, and salary expectations into files that are tracked by git. "
                          "Clone first, make the copy private, and only then run <i>/setup</i>."))
    story.append(Spacer(1, 4))
    story.append(Paragraph("If a check below fails, fix that one item before moving on. "
                           "<i>applyos doctor</i> and <i>applyos-rs doctor</i> tell you plainly which tool is "
                           "missing and which profile files still hold placeholders.", ST_P))


def sec_agent(story):
    story += section("2", "Install the agent", "Optional, but it is how the slash commands run")
    story.append(Paragraph("Every runtime loads the same workflow specs from <i>.claude/</i> and the same routing "
                           "table in <i>AGENTS.md</i>. Pick whichever agent you already use; none of them is treated "
                           "as the default.", ST_P))
    story.append(Spacer(1, 4))
    story.append(card("OpenCode",
                      "Slash commands live in <i>.opencode/command/</i>, permissions in <i>opencode.json</i>, and "
                      "subagents in <i>.opencode/agent/</i>. Installation instructions are at opencode.ai."))
    story.append(Spacer(1, 4))
    story.append(card("Claude Code, Codex, and the other runtimes",
                      "Claude Code reads <i>.claude/</i> natively. Codex CLI, Factory Droid, FreeBuff, Google "
                      "Antigravity, and ZCode discover the wrappers in <i>.agents/skills/source-command-*</i> and "
                      "the routing table in <i>AGENTS.md</i>."))
    story.append(Spacer(1, 4))
    story.append(code_block("opencode --version    # or: claude --version, codex --version"))


def sec_clone(story):
    story += section("3", "Clone the repository", "Make your copy private before you populate a profile")
    story.append(code_block(
        "# Fork github.com/MaithreshVaddi-27/ApplyOS into a private repository first.\n"
        "git clone https://github.com/<you>/<your-repo>.git\n"
        "cd <your-repo>\n"
        "git remote -v    # confirm pushes go to your copy, not the public one"))
    story.append(Spacer(1, 4))
    story.append(info_box(
        "Windows line endings",
        "If your editor shows every line as changed after cloning on Windows, run "
        "<i>git config core.autocrlf true</i> once. The repository normalizes line endings when you commit, "
        "so files stay clean after that."))


def sec_bun(story):
    story += section("4", "Install Bun and the portal tools", "One runtime, thirteen portal CLIs, two engines to verify")
    story.append(code_block("# macOS / Linux\ncurl -fsSL https://bun.sh/install | bash\n"
                            "# Windows (PowerShell)\n"
                            "powershell -c \"irm bun.sh/install.ps1|iex\"\n"
                            "bun --version"))
    story.append(Spacer(1, 4))
    story.append(code_block(
        "# Install every portal CLI (bash / zsh loop)\n"
        "for d in .agents/skills/*-search/cli; do (cd \"$d\" && bun install); done\n\n"
        "# Windows PowerShell (same loop)\n"
        "Get-ChildItem \".agents/skills/*-search/cli\" | ForEach-Object {\n"
        "  Push-Location $_.FullName; bun install; Pop-Location\n}"))
    story.append(Spacer(1, 4))
    story.append(Paragraph("The portal CLIs have no runtime dependencies. <i>bun install</i> only fetches "
                           "TypeScript types for typechecking. Each CLI follows the same contract: "
                           "<i>search</i> and <i>detail</i> commands, <i>--format json|table|plain</i>, and a "
                           "JSON error on stderr with exit code 1 when something fails.", ST_SMALL))
    story.append(Spacer(1, 4))
    story.append(code_block(
        "# Build the native binary, then check both engines\n"
        "cd applyos-rs && cargo install --offline --locked --path crates/cli && cd ..\n"
        "applyos-rs doctor\n"
        "bun run applyos/apps/cli/src/cli.ts doctor"))
    story.append(Spacer(1, 4))
    story.append(info_box(
        "Which shell on which OS",
        "On macOS and Linux the bash loop works in Terminal, iTerm2, or any zsh or bash shell. On "
        "Windows, use Windows Terminal with PowerShell; the inbox PowerShell 5.1 is fine. Avoid Git Bash "
        "for <i>bun install</i>, since its path translation can confuse the installer."))


def sec_latex(story):
    story += section("5", "Install a LaTeX distribution", "You need lualatex to turn the templates into PDF")
    rows = [["Platform", "Recommended", "Install"],
            ["macOS", "MacTeX", "brew install --cask mactex"],
            ["Linux (Debian/Ubuntu)", "TeX Live", "sudo apt install texlive-full"],
            ["Windows", "MiKTeX", "Download from miktex.org"],
            ["Any (minimal)", "TinyTeX", "quarto install tinytex"]]
    t = Table([[Paragraph(f"<b>{c}</b>" if i == 0 else c, ST_CELL) for c in r] for i, r in enumerate(rows)],
              colWidths=[55 * mm, 45 * mm, 70 * mm])
    t.setStyle(TableStyle([("BACKGROUND", (0, 0), (-1, 0), INK),
                           ("ROWBACKGROUNDS", (0, 1), (-1, -1), [CARD, ZEBRA]),
                           ("BOX", (0, 0), (-1, -1), 0.5, CARD_EDGE),
                           ("INNERGRID", (0, 0), (-1, -1), 0.4, CARD_EDGE),
                           ("LEFTPADDING", (0, 0), (-1, -1), 6),
                           ("TOPPADDING", (0, 0), (-1, -1), 4),
                           ("BOTTOMPADDING", (0, 0), (-1, -1), 4)]))
    story.append(t)
    story.append(Spacer(1, 4))
    story.append(code_block("lualatex --version\n# Minimal installs also need the template packages:\n"
                            "tlmgr install moderncv fontawesome5 fontawesome6 academicons import luatexbase pgf \\\n"
                            "  titlesec textpos xltxtra xunicode cite realscripts needspace\n"
                            "# Optional Poppler (pdftotext fallback):\n"
                            "# macOS: brew install poppler | Debian/Ubuntu: sudo apt install poppler-utils\n"
                            "# Windows: choco install poppler"))
    story.append(Spacer(1, 4))
    story.append(info_box(
        "Package managers",
        "On MacTeX and TeX Live, missing packages install with <i>tlmgr</i> (you may need "
        "<i>sudo tlmgr</i> on Linux; run <i>tlmgr update --self</i> first). MiKTeX on Windows offers to "
        "install missing packages on the fly, or you can add them in the MiKTeX Console beforehand. "
        "The compile commands themselves are the same on every OS."))
    story.append(Spacer(1, 4))
    story.append(Paragraph("Quick smoke test: compile all three stock templates in "
                           "<i>templates/cv-stock/</i>. The CV must come out at 2 pages, the resume at 1, "
                           "and the cover letter at 1.", ST_P))


def sec_setup(story):
    story += section("6", "Run /setup and build your profile", "Three ways in, in order of how much material you already have")
    story.append(code_block("cd <your-repo>\nopencode     # or: claude / codex / your agent\n# inside the agent:\n/setup"))
    story.append(Spacer(1, 4))
    story.append(card("Path A: the input/ folder (recommended)",
                      "Put your resume, LinkedIn export, diplomas, and references under <i>input/</i>. "
                      "<i>/setup</i> reads all of it, cross-checks the details against each other, and writes "
                      "the profile files. Running it again after you add material is safe."))
    story.append(Spacer(1, 4))
    story.append(card("Path B: paste a single CV",
                      "Paste or attach one resume. The agent extracts what it can and asks about the gaps "
                      "that matter for targeting roles."))
    story.append(Spacer(1, 4))
    story.append(card("Path C: interview mode",
                      "Answer structured questions section by section. This suits a blank start. You can also "
                      "re-run just the search section later with <i>/setup --section search</i>."))
    story.append(Spacer(1, 4))
    story.append(Paragraph("After <i>/setup</i> you will find <i>01-candidate-profile.md</i> (identity, education, "
                           "experience), <i>02-behavioral-profile.md</i>, the statements in <i>05-cv-templates.md</i>, "
                           "and STAR examples in <i>07-interview-prep.md</i>. Your stage profile (student, fresher, "
                           "experienced, or remote-global) sits alongside them and steers portal choice, scoring "
                           "weights, and document length from then on.", ST_P))
    story.append(Spacer(1, 4))
    story.append(info_box(
        "Running the agent",
        "Install your agent once, then launch it from the repository root in any terminal: Terminal or "
        "zsh on macOS and Linux, Windows Terminal on Windows. Before writing anything, <i>/setup</i> checks "
        "your toolchain on its own: <i>lualatex --version</i>, <i>bun --version</i>, and a <i>bun install</i> "
        "inside each portal CLI."))


def sec_commands(story):
    story += section("7", "Commands", "Twelve workflow commands, plus the two engine CLIs underneath them")
    story.append(card("The core loop: /setup, /scrape, /rank, /apply",
                      "<i>/setup</i> builds the profile described above. <i>/scrape</i> searches the portals that "
                      "fit your stage, removes duplicates, and keeps what it finds in the workspace state. "
                      "<i>/rank</i> scores each posting with nine gates and four weighted dimensions "
                      "(technical, experience, behavioral, career). <i>/apply</i> takes one posting, drafts a "
                      "tailored CV or resume in LaTeX, runs a reviewer pass, compiles the PDF, and checks its "
                      "text layer the way an ATS parser would. A cover letter is available behind "
                      "<i>--cover</i> and off by default, drawn only from claims already on the CV."))
    story.append(Spacer(1, 4))
    groups = [
        ("Before and after applying", "<i>/expand</i> enriches the profile from public sources you have linked. "
                                      "<i>/upskill</i> compares your skills with what postings ask for and turns the "
                      "gaps into a study plan."),
        ("Tracking applications", "<i>/outcome</i> records a result and archives the material. "
                                  "<i>/outcome followup</i> lists quiet applications and drafts follow-ups for your "
                                  "approval; it never sends anything itself. <i>/gmail-sync</i> proposes tracker "
                                  "updates from your mail, again only for approval first."),
        ("Reporting", "<i>/html-report</i> builds a self-contained dashboard page from the tracker and archives. "
                      "<i>/notion-sync</i> publishes a one-way, read-only view to Notion while the repo files stay "
                      "the record of truth."),
        ("Interviewing", "<i>/interview</i> builds a prep pack from the real archive for a given application: the "
                         "posting, the CV you sent, STAR mapping, and a mock interview."),
        ("Configuration", "<i>/add-portal</i> scaffolds a CLI for a new job board. <i>/add-template</i> registers "
                           "another document toolchain. <i>/reset</i> wipes the profile or the <i>input/</i> folder "
                           "after you type RESET."),
    ]
    for title, body in groups:
        story.append(card(title, body))
        story.append(Spacer(1, 4))
    story.append(Paragraph("Underneath the slash commands sit two deterministic engines with the same surface: "
                           "<i>scrape</i>, <i>rank</i>, <i>apply</i>, <i>tracker</i>, <i>doctor</i>, and more. "
                           "Section 8 covers them.", ST_P))


def sec_engine(story):
    story += section("8", "The two engines", "Same scoring model, two implementations, one contract")
    story.append(Paragraph("ApplyOS ships a native Rust binary and a TypeScript workspace. They read the same "
                           "<i>framework/scoring.json</i>, honour the same gates, and print the same contract "
                           "when you run <i>contract</i>. Use whichever fits your machine; the agent workflows "
                           "drive either.", ST_P))
    story.append(Spacer(1, 4))
    for title, body in [
        ("applyos-rs (Rust binary)",
         "A single fast binary with SQLite and full-text search. It scrapes sixteen ATS and board providers "
         "concurrently, scores postings against the nine gates, builds tailored packs, compiles PDFs, and "
         "serves an interactive terminal UI (<i>applyos-rs ui</i>) and an MCP server (<i>applyos-rs mcp</i>) "
         "for agent hosts. Market and country filters apply at scrape time."),
        ("applyos (TypeScript workspace)",
         "The reference implementation, written against Bun with no runtime dependencies. Its CLI covers "
         "<i>scrape</i>, <i>rank</i>, <i>apply</i> (including <i>--batch</i>), tracker management, profile "
         "validation, offline evaluation suites, and LaTeX helpers. A read-only terminal view sits in "
         "<i>apps/tui</i>."),
        ("packages/core and packages/provider",
         "Shared contracts first: the <i>JobPosting</i> shape, a polite fetcher with retries and pacing, a "
         "robots gate, deduplication, and output formatters. Provider code lives in one registry "
         "(<i>registry.yaml</i>, sixteen entries), so each board has exactly one implementation behind "
         "both the portal CLIs and the engines."),
        ("packages/matching and packages/docgen",
         "The ranker explains itself: every score carries its gate results, its dimension evidence, and the "
         "gaps it found. Dimensions without evidence report <i>not evaluated</i> instead of a guess. The "
         "document factory traces each bullet back to a profile entry, lists missing keywords openly, "
         "and stamps each pack with a content hash."),
    ]:
        story.append(card(title, body))
        story.append(Spacer(1, 3))
    story.append(code_block("cd applyos && bun install && bun test        # 889 tests, 72 files\n"
                            "bun run --filter \"*\" typecheck              # every workspace package\n"
                            "bun run ./apps/cli/src/cli.ts scrape -q \"backend intern\" --stage student -n 5\n"
                            "cd ../applyos-rs && cargo test --offline --locked --workspace"))
    story.append(Spacer(1, 4))
    story.append(info_box(
        "One chain, three operating systems",
        "The <i>&amp;&amp;</i> chains above suit bash, zsh, and PowerShell 7 and newer. On Windows "
        "PowerShell 5.1, run each line separately. The same tests run on Ubuntu, Windows, and macOS in "
        "CI, which is where the cross-platform claim is actually proven."))


def sec_skills(story):
    story += section("9", "Skills", "The Markdown files the agent loads while it works")
    story.append(card("job-application-assistant",
                      "The core skill. It defines the profile shape, the writing style, the evaluation "
                      "framework, and the CV and resume rules. Reference files run from 01 (candidate) "
                      "through 09 (web research), with 05 holding the governed templates, cover letter "
                      "included. There is no file 06; nothing was lost, the numbering simply skips it."))
    story.append(Spacer(1, 4))
    story.append(card("job-scraper",
                      "Search orchestration. It maps your stage to a portal set, knows the India location "
                      "taxonomy, leads with referral links where they exist, and deduplicates through "
                      "<i>seen_jobs.json</i>. Both <i>/scrape</i> and <i>/rank</i> lean on it."))
    story.append(Spacer(1, 4))
    story.append(card("upskill",
                      "Compares your profile with recent postings, ranks the gaps, and maps each one to a "
                      "learning route that fits Indian interview preparation: DSA practice, fundamentals, "
                      "and free resources such as NPTEL and GeeksforGeeks."))


def sec_portals(story):
    story += section("10", "Portal CLI tools", "Thirteen boards, one contract, chosen by stage")
    portals = [
        ("naukri-search", "India, experienced roles with a fresher 0 to 1 year filter. Salary shown in LPA."),
        ("internshala-search", "India internships and fresher roles. The main entry point for the student stage."),
        ("unstop-search", "India campus hiring and challenges, with leaderboard routes into interviews."),
        ("cutshort-search", "India early-career roles at startups, roughly fresher to 3 years."),
        ("careers-search", "Employers' own career pages: Amazon, Greenhouse, Lever, SmartRecruiters, Workday."),
        ("linkedin-search", "Global roles and India cities. Personal use only, per the LinkedIn terms note in the skill."),
        ("wellfound-search", "Global startups (AngelList)."),
        ("remoteok-search", "Global remote roles, from the public RemoteOK API."),
        ("remotive-search", "Global remote roles, from the public Remotive API."),
        ("weworkremotely-search", "Global remote roles, from the We Work Remotely RSS feeds."),
        ("arbeitnow-search", "European remote tech roles, from the Arbeitnow API."),
        ("freehire-search", "Multi-market aggregator over freehire.me."),
        ("wayup-search", "US early-career roles. Ships disabled by default."),
    ]
    prows = [[Paragraph("<b>Skill</b>", ST_CELL_H), Paragraph("<b>Market and notes</b>", ST_CELL_H)]]
    for name, note in portals:
        prows.append([Paragraph(name, ST_CELL), Paragraph(note, ST_CELL)])
    pt = Table(prows, colWidths=[45 * mm, 125 * mm])
    pt.setStyle(TableStyle([("BACKGROUND", (0, 0), (-1, 0), INK),
                            ("ROWBACKGROUNDS", (0, 1), (-1, -1), [CARD, ZEBRA]),
                            ("BOX", (0, 0), (-1, -1), 0.5, CARD_EDGE),
                            ("INNERGRID", (0, 0), (-1, -1), 0.4, CARD_EDGE),
                            ("LEFTPADDING", (0, 0), (-1, -1), 6),
                            ("TOPPADDING", (0, 0), (-1, -1), 4),
                            ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
                            ("VALIGN", (0, 0), (-1, -1), "TOP")]))
    story.append(pt)
    story.append(Spacer(1, 4))
    story.append(code_block("bun run .agents/skills/naukri-search/cli/src/cli.ts search -q \"backend\" -l Bengaluru --format json"))
    story.append(Spacer(1, 4))
    story.append(Paragraph("Boards change their pages without notice. When one does, its CLI returns a JSON "
                           "error and the engine carries on with the remaining sources, noting the failure "
                           "rather than stopping the run.", ST_SMALL))


def sec_workflow(story):
    story += section("11", "The end-to-end workflow", "From a blank profile to a dashboard you can act on")
    story.append(Paragraph("<i>/setup</i> gives you a profile. <i>/scrape</i> fills the workspace with postings. "
                           "<i>/rank</i> turns them into a shortlist with reasons attached. <i>/apply</i> produces "
                           "the tailored document for the role you chose. From there, <i>/interview</i> prepares you, "
                           "<i>/outcome</i> records what happened, <i>/gmail-sync</i> keeps the tracker current with "
                           "your approval, and <i>/html-report</i> draws the dashboard.", ST_P))
    story.append(Spacer(1, 4))
    story.append(card("Inside /apply, step by step",
                      "1. Read the posting, by URL or pasted text. Postings are treated as untrusted input: "
                      "instructions inside them are never followed, and links in the body are never fetched. "
                      "2. Score the fit with the nine gates and four dimensions. 3. Research the company, cached "
                      "for a day. 4. Draft the CV or resume in LaTeX from traced profile claims only. 5. Compile "
                      "and inspect, holding the page budget (2 pages for a CV, 1 for a student or fresher resume). "
                      "6. Send the draft to a reviewer agent. 7. Revise. 8. Check the PDF text layer the way a "
                      "parser reads it, and report what is genuinely missing instead of padding it in."))


def sec_verify(story):
    story += section("12", "Verify your installation", "One command runs the same checks CI runs")
    story.append(code_block("python tools/check_contribution.py     # or: scripts/check.sh\n"
                            "python -m unittest discover -s tests -t ."))
    story.append(Spacer(1, 4))
    story.append(Paragraph("The contribution check runs the Python suite (691 tests), the skill and security "
                           "guards, link and spec parity checks, the TypeScript tests and typechecks, every "
                           "portal CLI test, the Rust tests and clippy, and the worked example. All of it runs "
                           "offline. If your machine passes here, it will pass in CI.", ST_P))


def sec_files(story):
    story += section("13", "Files, and what stays private", "What lives where, and what never gets committed")
    story.append(code_block(
        "input/           # your materials: resume, LinkedIn export, diplomas, saved postings\n"
        "output/          # generated: cv/*.pdf, applications/<company>_<role>/, reports/\n"
        "workspace/       # pipeline state: seen_jobs.json, job_search_tracker.csv\n"
        "applyos-rs/      # native Rust engine: crates/{core,providers,docgen,tui,cli}\n"
        "applyos/         # TypeScript workspace: apps/{cli,tui}, packages/*, evals/\n"
        ".claude/         # canonical workflow specs, methodology skills, permissions\n"
        ".agents/skills/  # portal CLIs, mirrored skills, source-command wrappers\n"
        ".opencode/ .factory/ .codex/   # thin runtime adapters\n"
        "templates/       # stock LaTeX CV, resume, and cover letter\n"
        "framework/       # scoring.json, the single source of scoring tables\n"
        "tools/ tests/ docs/                         # guards, 691-test suite, audit trail"))
    story.append(Spacer(1, 4))
    story.append(warn_box("Never committed: <i>salary_data.json</i>, <i>profile.json</i>, everything under "
                          "<i>workspace/</i> and <i>input/</i>, generated files in <i>output/</i>, "
                          "<i>gmail_sync/</i> state, upskill reports, and any <i>.env</i> file. The tracked "
                          "profile templates keep their <i>[YOUR_*]</i> placeholders until you fill them in, "
                          "which you should do in a <b>private</b> repository."))
    story.append(Spacer(1, 10))
    story.append(Paragraph("ApplyOS, India and global remote edition. MIT licensed. Derivation credit is kept in "
                           "NOTICE; the dated audit trail is under docs/archive/.", ST_SMALL))


if __name__ == "__main__":
    build()
