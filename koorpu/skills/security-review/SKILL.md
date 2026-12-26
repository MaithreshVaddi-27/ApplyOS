---
name: security-review
description: >
  Audit code, configs, workflows, and external integrations for trust-boundary
  safety, injection risks, atomic persistence, and secret hygiene. Triggers on:
  security review, audit permissions, check injection, secrets audit
---

# Security Review

## Checklist

1. **Untrusted input isolation**: Treat web scrapes, job postings, emails, and CLI arguments as untrusted; escape HTML/LaTeX outputs and never invoke shells with raw interpolated strings.
2. **Command allowlists**: Never approve wildcard shell permissions; scope CLI permissions to explicit subcommands and reject shell metacharacters in configurable commands.
3. **Atomic persistence**: Write sensitive user state (`seen_jobs.json`, tracker CSVs, profiles) via temporary file + `fsync` + atomic rename rather than truncating in place.
4. **Zero secret leakage**: Keep API tokens in environment variables, verify `.gitignore` coverage for personal data and credentials, and avoid logging secrets or PII.
5. **Minimal dependencies**: Reject speculative third-party runtime packages in security-sensitive adapters and CLIs.
