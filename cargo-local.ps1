# Run cargo strictly inside the project-local .rust-env virtual environment.
# Usage:
#   .\cargo-local.ps1 check
#   .\cargo-local.ps1 build --release
#   .\cargo-local.ps1 test
#   .\cargo-local.ps1 clippy -- -D warnings

$ErrorActionPreference = "Stop"
$ProjectRoot = $PSScriptRoot
$EnvRoot = Join-Path $ProjectRoot ".rust-env"
$CargoExe = Join-Path $EnvRoot "cargo\bin\cargo.exe"

if (-not (Test-Path $CargoExe)) {
    Write-Host "[cargo-local] .rust-env not initialized yet. Running setup..." -ForegroundColor Yellow
    & (Join-Path $EnvRoot "Scripts\setup-rust-env.ps1")
}

$env:RUST_VIRTUAL_ENV = $EnvRoot
$env:RUSTUP_HOME = Join-Path $EnvRoot "rustup"
$env:CARGO_HOME = Join-Path $EnvRoot "cargo"
$env:CARGO_TARGET_DIR = Join-Path $EnvRoot "target"
$env:PATH = "$(Join-Path $env:CARGO_HOME 'bin');$env:PATH"

Push-Location $ProjectRoot
try {
    & $CargoExe @args
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
