#!/usr/bin/env bash
# Hybrid packet H2-01: isolated-cwd smoke for the Rust applyos-rs binary.
#
# Proves the standalone binary completes init -> doctor -> setup ->
# apply --batch -> rank -> tracker -> contract -> invalid-profile ->
# report from an empty directory with no repo
# checkout around it. The binary embeds framework/scoring.json and the
# provider registry (H1-02), so no Bun/Python/repo files are needed at
# runtime; lualatex/pdftotext absence degrades to warnings, never failures.
#
# Windows: a PowerShell twin (scripts/hybrid-smoke.ps1) is a follow-up
# packet; this script targets macOS/Linux shells.
set -u

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${APPLYOS_RS_BIN:-$REPO_ROOT/applyos-rs/target/release/applyos-rs}"

step() { echo "== $1"; }
fail() { echo "SMOKE FAIL: $1"; echo "work dir kept at: ${TMP:-<none>}"; exit 1; }

step "locate-binary"
if command -v cargo >/dev/null 2>&1; then
  # Always incremental-build when cargo is present: a stale release binary
  # from before the last source change must never pass this smoke silently
  # (manual-probe finding, 2026-12-08). No-op builds cost only seconds.
  cargo build --release --manifest-path "$REPO_ROOT/applyos-rs/Cargo.toml" || fail "build-release"
elif [ ! -x "$BIN" ]; then
  fail "binary not found at $BIN and cargo not available (set APPLYOS_RS_BIN)"
fi
[ -x "$BIN" ] || fail "binary not executable: $BIN"

TMP="$(mktemp -d)"
WORK="$TMP/work"
mkdir -p "$WORK" || fail "mkdir work"
cd "$WORK" || fail "cd work"

# Deterministic, repo-free environment: project scope inside this temp dir.
export APPLYOS_HOME="$TMP/home"
export APPLYOS_SCOPE=project
# Bun/Python deliberately off PATH for the run: runtime must not need them.
# (Core utilities used below live in /usr/bin or /bin on macOS/Linux.)
export PATH="/usr/bin:/bin"

step "init"
"$BIN" init --project --format json >init.out 2>&1 || { cat init.out; fail "init"; }
grep -q "applyos.db" init.out || { cat init.out; fail "init output missing db path"; }

step "doctor"
"$BIN" doctor --project --format json >doctor.out 2>&1 || { cat doctor.out; fail "doctor"; }
grep -q '"today"' doctor.out || { cat doctor.out; fail "doctor output missing today"; }

step "setup"
"$BIN" setup --project --name "Smoke Test" --email smoke@example.com \
  --skills "Rust,Python,SQLite" --format json >setup.out 2>&1 || { cat setup.out; fail "setup"; }
[ -f "$WORK/.applyos/profile/profile.json" ] || fail "setup did not write profile.json"

step "apply-batch"
"$BIN" apply --project --batch "$REPO_ROOT/tests/fixtures/parity/smoke_postings.json" \
  --format json >apply.out 2>&1 || { cat apply.out; fail "apply --batch"; }
grep -q '"packs"' apply.out || { cat apply.out; fail "apply output missing packs"; }

step "rank"
# rank scores postings already in the store; apply --batch builds packs but
# does not insert postings (no postings-import command exists), so an empty
# result with exit 0 is the correct isolated-smoke expectation today.
"$BIN" rank --project --format json >rank.out 2>&1 || { cat rank.out; fail "rank"; }

step "tracker"
"$BIN" tracker set --project Acme "Backend Intern" --status applied --notes smoke >tracker.out 2>&1 || { cat tracker.out; fail "tracker set"; }
"$BIN" tracker list --project --format json >tracker-list.out 2>&1 || { cat tracker-list.out; fail "tracker list"; }
grep -q "Acme" tracker-list.out || { cat tracker-list.out; fail "tracker list missing Acme"; }

step "contract"
"$BIN" contract --format json >contract.out 2>&1 || { cat contract.out; fail "contract"; }
grep -q '"providerResult"' contract.out || { cat contract.out; fail "contract missing providerResult shape"; }

step "invalid-profile-fails-loud"
cat > bad-profile.json <<'EOF'
{"schemaVersion":1,"name":"Smoke Test","email":"smoke@example.com","stage":" senior ","skills":[],"experience":[],"education":[]}
EOF
if "$BIN" setup --project --from-profile bad-profile.json --format json >bad.out 2>&1; then
  fail "invalid profile was accepted"
fi
grep -q "stage must be one of" bad.out || { cat bad.out; fail "invalid profile error not field-named"; }

step "report"
"$BIN" report --project --out report.html >report.out 2>&1 || { cat report.out; fail "report"; }
[ -f "$WORK/report.html" ] || fail "report.html not written"

# Success: clean up the temp workspace.
cd /
rm -rf "$TMP"
echo "SMOKE PASS"
