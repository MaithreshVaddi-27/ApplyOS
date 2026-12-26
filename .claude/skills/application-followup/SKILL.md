---
name: application-followup
description: >
  Plan calm, non-spammy follow-up cadences, deadline triage, and concise
  thank-you or status-check drafts — strictly draft-only, never auto-sent.
  Triggers on: follow up, application status, thank you note, deadline check, reminder
allowed-tools: Read, Glob, Grep
---

# Application Follow-Up & Deadline Hygiene

## Purpose

Keep applications moving calmly and professionally without nagging recruiters or missing closing dates.

## Workflow

1. **Load real local state first**:
   - Call **`applyos_deadlines`** (MCP) / `applyos-rs deadlines --days 14` for upcoming closing dates.
   - Call **`applyos_tracker_list`** (MCP) for active applications and last-touch dates.
   - Never guess deadlines or contact emails when omitted from the posting/tracker.
2. **Triage by stage**:
   - **Closing ≤ 7 days (not applied):** Highlight priority + check legitimacy (`ghost-job-vetter`) before rushing.
   - **Applied, 7–10 business days silent:** Draft 1 short, polite status check (60–100 words, referencing exact role + date applied).
   - **Post-interview (< 24–48 hrs):** Draft 1 concise thank-you note anchored in 1–2 real topics discussed (never invent quotes).
   - **Silent after 2 follow-ups:** Recommend marking `no_response` / closing loop cleanly and moving focus forward.
3. **Calendar reminders**:
   - Offer exact `applyos-rs ics --title ... --start ...` commands so the user adds follow-ups or interviews to their own calendar.

## Safety Rule

- **Draft-only invariant:** Output clean message drafts for the user to review, edit, and send manually. Never send emails or DMs autonomously.
