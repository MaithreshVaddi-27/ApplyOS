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

**Residual risks (documented, not hidden):**
1. **Redirect hops** are still string-validated only — the reqwest redirect
   policy closure is synchronous and cannot resolve. A public URL redirecting
   to `http://rebinding.example/` (private-resolving) is not DNS-gated.
2. **TOCTOU/rebinding**: a resolver could return public answers to the gate
   and private ones at connect time. Full closure needs connection pinning
   (`resolve_to_addrs` per request + redirect re-pinning) — larger change,
   deferred; the static-record class (demonstrated) is closed.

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

- **Windows TTY wizard verification**: no Windows runner in this environment;
  wizard code is platform-agnostic stdio, but the claim remains *untested* on
  Windows until CI has a Windows leg exercising the PTY path.
- Redirect-hop DNS gating + connect pinning (see G1 residuals).
