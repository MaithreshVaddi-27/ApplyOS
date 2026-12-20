# Phase C — Verification Design

## `verification` block (additive JSON on every rank/apply evaluation)

```json
"verification": {
  "liveness": "open | closed | could-not-tell | not-checked",
  "evidence_source": "fetched | stored | provided | none",
  "freshness": "fresh | stale | unknown",
  "verified": true|false
}
```

- `verified=true` **only** when liveness was observed `open` this run (probe or
  successful detail fetch) **and** gates ran on non-empty text. Stored-only and
  not-checked rows are `verified=false` — unverifiable is never presented as verified.
  `verified` describes the *evidence check*, `pass` describes eligibility — a fetched
  posting can be verified=true with pass=false (see batch flip below).
- `freshness` from the existing `stale_gate` (posted date vs `--max-age`, injected
  clock in evals; real clock in CLI): fresh / stale / unknown (no/unparseable date).
- Apply: evidence is `fetched` only when `--fetch` retrieved the text this run;
  pasted text is `provided`, cache hits `stored` — none imply live-checked.

## `rank --verify N`

1. Score all stored rows (existing gates on stored descriptions; concurrent
   `--liveness` pre-check when requested — closed rows excluded, could-not-tell noted).
2. Top-N **passing** rows by score fetch full detail via existing SSRF/robots-guarded
   `fetch_posting_detail`, in concurrent chunks of 4 (order-preserving via indexed results).
3. Fetched text replaces stored only when non-empty and longer; gates re-run.
   Flip to FAIL ⇒ row stays with `pass=false` + note `verification fetch changed
   evaluation: now FAIL (batch)` + quoted gate note. Fetch error ⇒ note, stored
   evidence kept, `verified` unchanged. No fuller text ⇒ note, evidence unchanged.
4. Updated rows (description/score/verdict) persist via the existing upsert.

Bounded by construction: ≤N detail GETs + robots per origin (cached per client),
≤4 concurrent, 10s client timeouts inherited. No retries added (existing fetch
policy in `providers` unchanged).
