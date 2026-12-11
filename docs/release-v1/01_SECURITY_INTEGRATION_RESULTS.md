# Security Integration Results — Redirect-Hop SSRF / DNS Rebinding

Code under test: `applyos-rs/crates/providers/src/lib.rs`
(`validate_public_url`, `dns_gate`, `gated_send`, `pinned_client`,
`redirect_decision`), `crates/core/src/security.rs` (`any_disallowed_ip`),
`crates/providers/src/robots.rs` (`gated_get`).

## 1. Method (and its honest limits)

- **Local controlled servers:** throwaway tokio HTTP servers on loopback
  plus a separate "admin" listener whose hit counter proves blocked targets
  are *never contacted* (not merely errored after connecting).
- **`cfg(test)` DNS seam:** fake origins (`*.ssrf-test.invalid`) resolve via
  a test-only branch in `dns_gate` (compiled out of release builds) —
  `priv.*` simulates a public hostname resolving to private space (stays
  blocked); `v6.*` simulates IPv6. Seam IPs for simulated-public hosts are
  loopback because the server is local; the IP classifier itself is pinned
  by pre-existing core unit tests and real-resolver cases
  (`127.0.0.1.nip.io`, `.invalid` fail-closed).
- **Pinning proof:** `.invalid` origins cannot resolve publicly. The
  unpinned client fails DNS on them while `fetch_public_json_text`
  succeeds — success is only possible via `resolve_to_addrs` dialing the
  gated IPs.
- **Live corroboration:** one `#[ignore]`d test against a public redirector
  (postman-echo → example.com; → `169.254.169.254`) exercising real DNS
  gate + pinning + TLS. httpbin.org/httpbingo.org returned 403 to this
  client (their bot filtering); postman-echo passed. Run manually:
  `cargo test -p applyos-providers live_public_redirect_corroboration -- --ignored`.
- **Not testable here:** a true flipping resolver (different answers between
  check and connect) needs resolver control (root/`resolv.conf`), unavailable
  in this environment. Rebinding resistance is therefore argued by
  construction (single resolution feeds the pin; no second lookup exists on
  the gated path) + demonstrated pinning, not by a flipping-resolver attack.

## 2. Results (all in `crates/providers/src/lib.rs` tests, network-free except noted)

| # | Case | Expected | Actual |
|---|---|---|---|
| 1 | Public origin via pinning (`.invalid` host) | gated fetch OK; unpinned fetch DNS-fails | **PASS** |
| 2 | Public→public cross-host 302 | followed, per-hop pinned (hit log shows second host) | **PASS** |
| 3 | Relative 302 | followed | **PASS** |
| 4 | Public→private-resolving hostname | blocked at hop-2 DNS gate | **PASS** (`dns-gate` error) |
| 5 | Public→`127.0.0.1` literal (real admin listener) | blocked at string stage; admin hits = 0 | **PASS** |
| 6 | Public→`169.254.169.254` metadata | blocked at string stage, fast | **PASS** |
| 7 | Redirect loop | 1 + 5 follows then blocked (6 server hits) | **PASS** |
| 8 | 301/302/303 on POST | downgrade to GET, body dropped | **PASS** |
| 9 | 307/308 on POST | method + body preserved | **PASS** |
| 10 | FTP scheme / malformed `Location` | blocked / error, never followed | **PASS** |
| 11 | Robots.txt redirect→private | fetch refused (`robots-unreachable`), admin hits = 0 | **PASS** |
| 12 | Liveness: public OK / redirect-to-private / slow | `open` / `could-not-tell` blocked / `could-not-tell` after ~10 s timeout | **PASS** |
| 13 | IPv6 loopback origin (seam `v6.*`) | pinned fetch OK | **PASS** |
| 14 | Connection refused (closed port) | transport error after bounded retries | **PASS** |
| 15 | **Trailing-dot FQDN** `host.invalid.` | must pin like undotted | **FAILED → FIXED** (§3) |
| 16 | Unusual representations (21 URLs) | all fail closed at gate | **PASS** (below) |
| 17 | Live public→public / →metadata (ignored test) | open / blocked pre-connect | **PASS** (manual run) |

Case 16 battery (all `dns_gate` Err): decimal `2130706433`, hex `0x7f000001`,
octal `0177.0.0.1`, short `127.1`, `0x7f.1`, decimal metadata `2852039166`,
trailing-dot metadata, `[::ffff:7f00:1]`, `[0:0:0:0:0:ffff:127.0.0.1]`,
userinfo tricks (`user:pass@127.0.0.1`, `example.com@127.0.0.1`,
`example.com%09@127.0.0.1`), `0.0.0.0`, `[::]`, `[fe80::1]`, `ftp://`,
`256.256.256.256`, empty/garbage/space-in-host/unclosed-bracket.
Positive control: `http://127.0.0.1%09@example.com/` passes the *string*
stage (host really is `example.com`) — userinfo parsing is not fooled.

## 3. Defect found and fixed (minimal diff, before/after)

**Trailing-dot hosts escaped pinning.** `host_clean()` trimmed the trailing
dot before `resolve_to_addrs`, but reqwest keys pins by the verbatim URL
host — the pin missed and reqwest silently fell back to a fresh system DNS
resolution at connect time (reopening the rebinding window the gate exists
to close; for `.invalid` it surfaced as a transport failure, for real names
it would have *succeeded unpinned*).

- Before: `trailing-dot pinned fetch failed: Err(robots-unreachable:error sending request …)`
- Fix: `host_clean` no longer trims `.` (pin key == URL host verbatim, minus brackets).
- After: `gated_fetch_ipv6_and_trailing_dot … ok` (regression test kept).

Diff outside tests is exactly this one function (plus the `cfg(test)` seam).

## 4. Residuals (documented, not hidden)

1. **TS portal CLIs** (`.agents/skills/*/cli/src/helpers.ts`): Bun `fetch`
   with `redirect: "follow"` (20 hops), no DNS gate/pinning. First-hop
   origins are hardcoded first-party portal hosts, so exploitation needs a
   portal-side open redirect/compromise; posting URLs returned still pass
   through Rust validation for liveness/verification. Follow-up: manual
   redirect loop + `validate_public_url`-equivalent in `cli-shared`.
   **Accepted limitation L1 for V1** (see `00_…` §3).
2. **https→http downgrade redirects are allowed** (public-validated) for
   301/302/303/307/308. SSRF-safe (re-gated per hop) but a future hardening
   candidate; not changed here (behaviour parity with browsers).
3. **Robots policy is checked for the original origin only.** A cross-host
   redirect target's robots.txt is not consulted. Compliance gap, not SSRF.
4. **`build_http_client`/`build_liveness_client` still export a string-only
   redirect policy** — currently dead transport (the only `.send()` in the
   workspace is inside `gated_send`; all ATS/board/enterprise/robots/liveness
   fetches funnel through `fetch_public_json_text`/`post_public_json_text`/
   `gated_get`, verified by grep). Footgun for future code; recommend
   `Policy::none()` there in a follow-up cleanup.
5. **True flipping-resolver rebinding** untestable without resolver control
   (§1); construction argument + pinning proof stand in.

## 5. Regression after fixes

`cargo test --workspace` all green; `clippy --all-targets -D warnings` clean;
Python guards OK. New tests: 7 integration tests + 1 ignored live test in
`applyos-providers` (22 passed / 1 ignored).

## Addendum — residuals closed in follow-up

- **L1 (TS portal fetchers): FIXED.** `gatedFetch` (manual per-hop validated
  redirects, https→http downgrade blocked, cross-host auth/cookie stripped)
  landed in `cli-shared/src/fetch.ts` and is wired into all 7 direct-fetch
  portal helpers (careers ×2, cutshort, internshala, linkedin, naukri, wayup,
  wellfound); mirrored into `applyos/packages/provider/src/fetch.ts`
  (`providerFetch`) and `applyos/packages/core/src/fetch.ts` (`request`).
  Tests: provider + core fetch suites and linkedin `fetch-gate.test.ts`
  (mock-fetch, offline). Remaining by-design gap: fetch() cannot pin DNS —
  string-stage validation only.
- **L6 https→http downgrade: FIXED** in Rust (`redirect_decision`) and all
  TS copies; unit + integration tests.
- **L7 robots per-hop: FIXED** in Rust `gated_send` (`robots_hop_check` for
  provider fetches; liveness deliberately exempt). Integration test
  `gated_robots_rechecked_at_each_redirect_hop` green.
- **L8 dead-client policy: FIXED** — `build_http_client`/`build_liveness_client`
  now `Policy::none()` (transport is always `gated_send`).
- **L9 flipping resolver:** evidenced by construction + the `.invalid`
  counterfactual (gate answer ≠ system answer, connect uses gate answer);
  a live flipping-resolver attack still needs resolver control (root) —
  accepted, documented in §1.
