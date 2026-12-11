# Hybrid packet H2-01 twin: isolated-cwd smoke for the Rust applyos-rs binary
# on Windows. Mirrors scripts/hybrid-smoke.sh step for step (same assertions,
# same order) so the two scripts cannot drift into different promises.
# Written 2026-12-11; NOT yet executed on a Windows host (no pwsh in the
# authoring environment) — first CI run on windows-latest is its test.
$ErrorActionPreference = "Stop"

$Tmp = ""
$RepoRoot = Split-Path -Parent $PSScriptRoot
$Bin = if ($env:APPLYOS_RS_BIN) { $env:APPLYOS_RS_BIN } else { Join-Path $RepoRoot "applyos-rs/target/release/applyos-rs.exe" }

function Step($Name) { Write-Host "== $Name" }
function Fail($Msg) { Write-Host "SMOKE FAIL: $Msg"; Write-Host "work dir kept at: $Tmp"; exit 1 }

Step "locate-binary"
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    # No --offline: CI runners have no crate cache (first CI failure 2026-12-11).
    # Mirrors scripts/hybrid-smoke.sh exactly.
    cargo build --release --manifest-path (Join-Path $RepoRoot "applyos-rs/Cargo.toml") || Fail "build-release"
} elseif (-not (Test-Path $Bin)) {
    Fail "binary not found at $Bin and cargo not available (set APPLYOS_RS_BIN)"
}
if (-not (Test-Path $Bin)) { Fail "binary not executable: $Bin" }

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("applyos-smoke-" + [guid]::NewGuid().ToString("N"))
$Work = Join-Path $Tmp "work"
New-Item -ItemType Directory -Force $Work | Out-Null
Set-Location $Work
$env:APPLYOS_HOME = Join-Path $Tmp "home"
$env:APPLYOS_SCOPE = "project"

function Run-Step($Name, $ArgsList, $OutFile) {
    Step $Name
    & $Bin @ArgsList > $OutFile 2>&1
    if ($LASTEXITCODE -ne 0) { Get-Content $OutFile; Fail $Name }
}

Run-Step "init" @("init", "--project", "--format", "json") "init.out"
if (-not (Select-String -Path init.out -Pattern "applyos.db" -Quiet)) { Get-Content init.out; Fail "init output missing db path" }

Run-Step "doctor" @("doctor", "--project", "--format", "json") "doctor.out"
if (-not (Select-String -Path doctor.out -Pattern '"today"' -Quiet)) { Get-Content doctor.out; Fail "doctor output missing today" }

Run-Step "setup" @("setup", "--project", "--name", "Smoke Test", "--email", "smoke@example.com", "--skills", "Rust,Python,SQLite", "--format", "json") "setup.out"
if (-not (Test-Path (Join-Path $Work ".applyos/profile/profile.json"))) { Fail "setup did not write profile.json" }

Run-Step "apply-batch" @("apply", "--project", "--batch", (Join-Path $RepoRoot "tests/fixtures/parity/smoke_postings.json"), "--format", "json") "apply.out"
if (-not (Select-String -Path apply.out -Pattern '"packs"' -Quiet)) { Get-Content apply.out; Fail "apply output missing packs" }

Run-Step "rank" @("rank", "--project", "--format", "json") "rank.out"

Run-Step "tracker" @("tracker", "set", "--project", "Acme", "Backend Intern", "--status", "applied", "--notes", "smoke") "tracker.out"
Run-Step "tracker-list" @("tracker", "list", "--project", "--format", "json") "tracker-list.out"
if (-not (Select-String -Path tracker-list.out -Pattern "Acme" -Quiet)) { Get-Content tracker-list.out; Fail "tracker list missing Acme" }

Run-Step "contract" @("contract", "--format", "json") "contract.out"
if (-not (Select-String -Path contract.out -Pattern '"providerResult"' -Quiet)) { Get-Content contract.out; Fail "contract missing providerResult shape" }

Step "invalid-profile-fails-loud"
@'
{"schemaVersion":1,"name":"Smoke Test","email":"smoke@example.com","stage":" senior ","skills":[],"experience":[],"education":[]}
'@ | Set-Content -Encoding utf8 bad-profile.json
& $Bin setup --project --from-profile bad-profile.json --format json > bad.out 2>&1
if ($LASTEXITCODE -eq 0) { Fail "invalid profile was accepted" }
if (-not (Select-String -Path bad.out -Pattern "stage must be one of" -Quiet)) { Get-Content bad.out; Fail "invalid profile error not field-named" }

Step "report"
& $Bin report --project --out report.html > report.out 2>&1
if ($LASTEXITCODE -ne 0) { Get-Content report.out; Fail "report" }
if (-not (Test-Path (Join-Path $Work "report.html"))) { Fail "report.html not written" }

Set-Location $RepoRoot
Remove-Item -Recurse -Force $Tmp
Write-Host "SMOKE PASS"
