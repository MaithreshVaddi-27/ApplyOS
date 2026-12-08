---
name: karpathy-guidelines
description: >
  Keep code changes surgical, simple, goal-driven, and strictly aligned with
  existing repository conventions without speculative abstractions. Triggers on:
  code quality, simplify code, surgical edit, review diff
---

# Surgical Engineering Guidelines

1. **Think before editing**: Read the relevant functions and callers first; state assumptions explicitly instead of silently guessing.
2. **Simplicity first**: Write the minimum clear code that solves the exact requirement — no speculative flags, unused abstractions, or unrequested rewrites.
3. **Surgical diffs**: Touch only lines strictly needed for the task; leave unrelated comments, formatting, and working code untouched.
4. **Goal-driven verification**: Convert vague goals into concrete runnable checks (`bun test`, `tsc --noEmit`, `unittest`, linters) and report only observed results.
