---
name: tdd
description: >
  Enforce test-driven development (Red -> Green -> Refactor) before writing
  production code. Triggers on: tdd, write test first, unit test, test driven
---

# Test-Driven Development (TDD)

## Core Discipline

1. **Red**: Write the smallest failing test demonstrating the required behavior or bug reproduction. Run it and observe it fail for the right reason.
2. **Green**: Implement the minimal clean change needed to make the test pass without breaking existing suites.
3. **Refactor**: Remove duplication and sharpen naming while keeping every test green.

## Rules

- Never delete or weaken assertions to make a failing test pass.
- Prefer offline, deterministic unit tests using injected clocks, fixtures, or temp directories rather than network calls.
- Keep one behavior assertion group per focused test case.
