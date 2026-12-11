# Phase G — Reliability, Security, Performance

## G1 SSRF DNS gap — fixed (demonstrated class)

`validate_public_url` only inspected hostname strings and literal IPs, so a
public hostname *resolving* to loopback/private/metadata space (e.g.
`127.0.0.1.nip.io`, an attacker domain with a private A record) passed
validation and reqwest connected.

Fix: `dns_gate()` in `crates/providers/src/lib.rs`, called at both fetch choke
points *before* any request (including the robots.txt fetch):

- `send_public_with_retry` — gates every provider fetch (scrape/detail/ATS).
- `check_liveness` — gates `--liveness` and `--verify` probes.

Semantics: literal-IP hosts skip resolution (already string-validated);
otherwise the host is resolved (5s timeout) and **any** disallowed resolved
address (`any_disallowed_ip`, reusing the existing literal classifier incl.
CGNAT/metadata/v6-mapped cases) blocks the fetch. Resolution failure is
fail-closed. Liveness surfaces the gate as `could-not-tell` with a
`fetch failed: blocked SSRF dns-gate: …` reason — never a silent pass.

**Update (post-audit closure, same day):** both residuals above are now
closed. Redirects are followed manually (`gated_send` in providers): every
hop — including the first — is string-validated, DNS-gated, and dialed via a
per-hop IP-pinned client (`resolve_to_addrs`), so a redirect to a
private-resolving host is blocked and check/connect rebinding has no window.
307/308 preserve method+body; 301/302/303 downgrade to GET. The robots.txt
fetch uses the same machinery (`gated_get`). Pure hop-decision tests pin
target classification, hop cap (5), and method semantics
(`redirect_decisions_gate_targets_and_cap_hops`); a live redirect integration
test needs a public origin and remains the one untested-in-unit-test path —
the loop glue is exercised by every provider test build, and CI's
network-free suites cover the decision logic.

Evidence: `resolved_ip_gate_catches_private_targets` (core, synthetic IPs incl
v6-mapped) + `dns_gate_fails_closed_and_skips_literal_ips` (providers:
literal-public OK, literal-private Err, `.invalid` Err, `127.0.0.1.nip.io`
Err in any DNS environment, liveness reason contains `dns-gate`).

Note: the Phase C bench host (`127.0.0.1.nip.io`) is now correctly blocked —
that methodology no longer works and must not be “fixed” by weakening the gate.

## G2 Reliability sweep

Non-test `unwrap()` scan across all crates: exactly two hits, both
`robots.rs` cache mutex locks. Poisoned-mutex recovery applied
(`unwrap_or_else(|e| e.into_inner())`) so one panicking thread cannot cascade
into every subsequent fetch. Hardening only — no panic inside those sections
was demonstrated. Non-test `expect()` sites are compile-time-checked embedded
resources (contract JSON) or guarded invariants; left as-is.

## G3 Performance (offline, same machine class)

| Metric | Phase C baseline | Phase G (20 runs) |
|---|---|---|
| rank p50 | 11.8ms | **8.7ms** |
| rank p95 | 13.8ms | **10.2ms** |

One 743ms outlier in 20 runs (cold start) — p50/p95 unaffected. The DNS gate
adds one cached-resolver lookup per network fetch only; offline rank path is
untouched. No public-board live timings were taken (network-dependent,
non-reproducible); Phase C’s local delayed-server concurrency numbers
(3.71s→1.29s) stand as the network-path evidence, with the SSRF caveat above
for its bench host.

## Not done / owed

- **Interactive Windows TTY prompting**: CI's `rust-checks` (3-OS) runs the
  wizard unit tests on `windows-latest` and `binary-smoke` exercises non-TTY
  `setup` there; a live PTY session cannot run under CI, so prompt *interaction*
  on Windows remains the one unexercised path (logic is platform-agnostic stdio).
- ~~Redirect-hop DNS gating + connect pinning~~ **Closed post-audit** (see G1 update).
