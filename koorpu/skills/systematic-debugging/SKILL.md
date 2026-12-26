---
name: systematic-debugging
description: >
  Trace bugs backward to their root cause before editing code, apply minimal
  surgical fixes, and verify with real command output before claiming completion.
  Triggers on: debug, root cause, investigate failure, fix bug
---

# Systematic Debugging

## Four-Phase Loop

1. **Reproduce & isolate**: Run the exact failing test or command and capture the concrete error/stack trace. Do not guess.
2. **Trace backward**: Follow the failing value or state upstream to the originating boundary or mismatch. Check recent git diffs if behavior regressed.
3. **Minimal surgical fix**: Fix the root cause once at the shared source rather than layering workarounds at every caller.
4. **Verify after final edit**: Re-run the full relevant test suite, typechecker, and linter after the last change before reporting completion.
