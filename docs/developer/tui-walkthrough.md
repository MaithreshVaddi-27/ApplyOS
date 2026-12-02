# A screenshot-free walkthrough

The TUI and the HTML dashboard are both local and read-only. This page transcribes their output
instead of embedding images: images rot, and the repository has no image dependency.

## The terminal view

Two sources, because they answer two different questions. `pipeline` reads the Phase 10 tracker
snapshot through the shared core reader — what has been applied to. `shortlist` and `detail` read
`/rank`'s own output, `workspace/seen_jobs.json` — what the ranker actually scored. The tracker
carries no scores and the seen store carries no application history, so neither can stand in for
the other. Nothing is re-derived: the CLI reads the store, and a caller may inject its own
`scoreSource` instead. The TUI has no framework and no write path.

```bash
bun run applyos/apps/tui/src/index.ts pipeline
```

```
PIPELINE
========

  applied            3
  drafted            1
  interview          2

6 row(s) · tracker v1
```

The shortlist carries scores, bands and the **gaps** — the honest part of the fit decision.

```bash
bun run applyos/apps/tui/src/index.ts shortlist --band "Strong Fit"
```

```
SHORTLIST
=========

  SCORE  BAND           TITLE / COMPANY                       GAPS
  -------------------------------------------------------------------
  82     Strong Fit     Backend Engineer — Acme               kubernetes
  78     Strong Fit     Data Engineer — Beta                  sql

2 of 6 shown
```

Posting detail is addressed by the posting's id — its URL — and shows the explanation `/rank`
persisted: the dimension rows, the gates, the quoted evidence, and the model that produced it.

```bash
bun run applyos/apps/tui/src/index.ts detail --id "https://example.com/jobs/1"
```

```
Backend Engineer
Acme
82 · Strong Fit

stage experienced

DIMENSIONS
    technical    raw 0.90  weight 0.30  contrib 0.27
      "python"
    behavioral   raw 0.80  weight 0.15  contrib 0.12
      (no quoted evidence recorded for this dimension)
  - career       raw 0.00  weight 0.00  contrib 0.00
      not evaluated: no quoted evidence from the posting

GATES (9)
  PASS  eligibility
  FLAG  compensation — CTC ~8.0 LPA < floor 12 LPA

model 1.0.0

GAPS
  - kubernetes
```

A dimension that was never evaluated is shown with a `-` marker, not scored as zero. A dimension
that was scored without a quote reads `(no quoted evidence recorded for this dimension)`: the
score counted, and the view says plainly that the reason for it is absent rather than inventing
one. An entry with no stored explanation says so and points at `applyos rank` instead of
rendering a blank panel.

Everything printed here comes from a scraped posting or a hand-editable store, so it is
untrusted: `safeText` strips ANSI and control sequences and collapses whitespace first, which
means a job title cannot move the cursor, clear the screen, or forge a second row of output. With
no tracker the `pipeline` view prints a setup hint instead of crashing:

```
No tracker found.

Run /setup to create your profile, then /scrape and /rank to build a shortlist.
This view is read-only: writes go through `applyos tracker set` or the specs.
```

A workspace with nothing ranked gets its own message — `No ranked postings in
workspace/seen_jobs.json` plus the command that fills it — because an empty shortlist and a
missing store need different fixes.

## The dashboard

`/html-report` reads through `applyos tracker list` (or `applyos snapshot`) rather than parsing the
CSV again. It writes one self-contained HTML file under `output/reports/`: inline CSS, inline JS,
inline SVG charts, no CDN, no server, no telemetry. Re-running overwrites the same path.

What it answers, from the same tracker the TUI reads:

- how many applications are sent, active, interviewing, offered, hired, closed;
- which portal actually yields interviews (the **portal yield** table);
- the funnel — computed from current status **plus** the merged `outcome.md` stage checkboxes, so
  a candidate who interviewed and was later rejected still counts in the Interview bar;
- `drafted` rows excluded from every statistic, reported on their own.

The dashboard is data-only: it never writes to the tracker or the archive.

## Why the interface is deliberately small

Phase 9 measured ranking stability (Spearman ρ 1, score σ 0 under input reordering). The interface
therefore does not pretend the shortlist is more precise than it is: it shows bands, gaps and
quoted evidence rather than a single number with false confidence. A web UI is an explicit
non-goal; see the target architecture's non-goals.
