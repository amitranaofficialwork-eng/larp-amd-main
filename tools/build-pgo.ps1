param(
    [ValidateSet("instrument", "optimize")]
    [string]$Mode = "instrument",
    [string]$Crate = "larp",
    [string]$ProfileDir = "target\pgo",
    [string]$ProfileData = "target\pgo\larp.profdata"
)

$ErrorActionPreference = "Stop"

if ($Mode -eq "instrument") {
    New-Item -ItemType Directory -Force -Path $ProfileDir | Out-Null
    $env:RUSTFLAGS = "-Cprofile-generate=$ProfileDir"
    cargo build --release -p $Crate
    exit $LASTEXITCODE
}

if (-not (Test-Path $ProfileData)) {
    throw "PGO profile not found: $ProfileData. Merge *.profraw into a .profdata file first."
}

$env:RUSTFLAGS = "-Cprofile-use=$ProfileData -Cllvm-args=-pgo-warn-missing-function"
cargo build --release -p $Crate
exit $LASTEXITCODE
