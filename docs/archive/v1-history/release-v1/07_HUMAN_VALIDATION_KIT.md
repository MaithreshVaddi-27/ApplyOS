# Human Validation Kit — Moderated Fresher/Student Session

Purpose: close limitation L2 (`06_REMAINING_LIMITATIONS.md`) with real
participants. An agent cannot fabricate this feedback; this kit is the
complete, ready-to-run protocol so one maintainer session (3–5 participants,
~45 min each) produces defensible evidence. Run it *before* promoting v1.0.0
beyond technical early adopters.

## Participants

- 3–5 Indian tech freshers/students (final-year or ≤1 year out), mixed
  self-rated technical confidence; at least 2 who do **not** use a coding
  agent daily.
- Exclude anyone who has seen ApplyOS before (fresh-eyes test).
- Consent: explain the session tests the software, not them; synthetic
  profile data only (first name + example email); no real resume, no
  applications submitted, screen recording only with permission.

## Setup (moderator, before each session)

- Clean directory + `applyos-rs` v1.0.0 binary from the GitHub release
  (verify `SHA256SUMS`). No repo checkout, no agent runtime open.
- Same machine class for all: the participant's own OS if possible
  (note it — Windows is the priority cell, see L3).
- Print the task sheet (below) — verbatim, no coaching during tasks.

## Tasks (binary only, no coding agent)

| # | Task | Success | Watch for |
|---|---|---|---|
| T1 | Build your profile with guided setup (`applyos-rs setup`) using a fake fresher persona card provided by moderator | `profile.json` valid; participant finishes unaided | degree→college sub-prompts; stage wording |
| T2 | Find postings: `scrape` for "python" on one board, then `rank` | ≥1 posting ranked; participant recalls count | empty-rank hint (was silent `[]`) |
| T3 | Explain the top-ranked result aloud: why this score? eligible? checked online? | Mentions incomplete dimensions unprompted or after one neutral probe ("what else does this line tell you?") | jargon residue; "Weak Fit" misread as rejection |
| T4 | Build an application pack for the top posting (`apply --batch` or single) and open the Markdown | Pack files found; participant can say what the Markdown is for | pack location discoverability |
| T5 | (If LaTeX installed) compile to PDF; else say what you would do next | PDF or correct fallback description | error-message clarity when tools missing |
| T6 | Mark one application in the tracker and generate the HTML report | Tracker entry + report opens | hidden-gem commands discoverability (`--help` use?) |

Recovery probes (moderator asks after T1/T2): "What would you do if it
errored here?" — then trip one real error (e.g. setup without email in a
second dir) and observe recovery.

## Comprehension questions (after T3)

1. "42 · Weak Fit · eligible · not checked online" — in your words, what does
   each part mean? (Target: score explanation, fit band, passes hard gates,
   not live-verified.)
2. Why might a good fresher job still score under 50 here? (Target: some
   dimensions not scored without an agent's judgment.)
3. A senior role shows "eligible" — should you apply? (Target: eligible ≠
   recommended; band + evidence matter.)

## Scoring sheet (per participant)

| Field | Value |
|---|---|
| OS / binary source | |
| T1–T6: unaided / hinted / failed + time | |
| Errors hit + recovered? | |
| Q1–Q3 correct? (Y/N + quote) | |
| Verbatim quotes (with permission) | |
| Moderator notes (no interpretation during session) | |

## Pass criteria (suggested, fix before running)

- ≥4/5 complete T1–T4 unaided; ≥3/5 answer Q2 correctly after T3 probe.
- Zero participants submit anything real or upload a real resume.
- Any task failed by ≥3 participants = release-notesknown-issue or a
  v1.0.1 fix candidate — record, don't explain away.

## Privacy

Synthetic personas only; recordings/quotes anonymised (first names only);
delete session artefacts after notes are taken. No telemetry exists in the
binary to confound results.
