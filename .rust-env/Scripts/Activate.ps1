# Activate project-local Rust virtual environment in PowerShell
# Usage: . .\.rust-env\Scripts\Activate.ps1  (or: . .\activate-rust.ps1)

$ScriptsDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$EnvRoot = Split-Path -Parent $ScriptsDir
$ProjectRoot = Split-Path -Parent $EnvRoot

if ($env:RUST_VIRTUAL_ENV) {
    if (Get-Command deactivate-rust -ErrorAction SilentlyContinue) {
        deactivate-rust
    }
}

$global:_OLD_RUST_PATH = $env:PATH
$global:_OLD_RUSTUP_HOME = $env:RUSTUP_HOME
$global:_OLD_CARGO_HOME = $env:CARGO_HOME
$global:_OLD_CARGO_TARGET_DIR = $env:CARGO_TARGET_DIR
$global:_OLD_RUST_PROMPT_EXISTS = $false

if (Test-Path Function:\prompt) {
    $global:_OLD_RUST_PROMPT = $function:prompt
    $global:_OLD_RUST_PROMPT_EXISTS = $true
}

$env:RUST_VIRTUAL_ENV = $EnvRoot
$env:RUSTUP_HOME = Join-Path $EnvRoot "rustup"
$env:CARGO_HOME = Join-Path $EnvRoot "cargo"
$env:CARGO_TARGET_DIR = Join-Path $EnvRoot "target"
$env:PATH = "$(Join-Path $env:CARGO_HOME 'bin');$env:PATH"

if (-not $env:RUST_ENV_DISABLE_PROMPT) {
    function global:prompt {
        Write-Host -NoNewline "(.rust-env) " -ForegroundColor Green
        if ($global:_OLD_RUST_PROMPT_EXISTS -and $global:_OLD_RUST_PROMPT) {
            & $global:_OLD_RUST_PROMPT
        } else {
            "PS $($executionContext.SessionState.Path.CurrentLocation)$('>' * ($nestedPromptLevel + 1)) "
        }
    }
}

function global:deactivate-rust {
    if ($global:_OLD_RUST_PATH) {
        $env:PATH = $global:_OLD_RUST_PATH
        Remove-Variable -Scope Global -Name _OLD_RUST_PATH -ErrorAction SilentlyContinue
    }
    $env:RUSTUP_HOME = $global:_OLD_RUSTUP_HOME
    $env:CARGO_HOME = $global:_OLD_CARGO_HOME
    $env:CARGO_TARGET_DIR = $global:_OLD_CARGO_TARGET_DIR
    Remove-Item Env:\RUST_VIRTUAL_ENV -ErrorAction SilentlyContinue

    if ($global:_OLD_RUST_PROMPT_EXISTS -and $global:_OLD_RUST_PROMPT) {
        $function:global:prompt = $global:_OLD_RUST_PROMPT
    }
    Remove-Variable -Scope Global -Name _OLD_RUSTUP_HOME, _OLD_CARGO_HOME, _OLD_CARGO_TARGET_DIR, _OLD_RUST_PROMPT, _OLD_RUST_PROMPT_EXISTS -ErrorAction SilentlyContinue
    Remove-Item Function:\deactivate-rust -ErrorAction SilentlyContinue
}

Write-Host "[.rust-env] Activated isolated Rust environment ($EnvRoot)" -ForegroundColor Green
Write-Host "  CARGO_HOME       = $env:CARGO_HOME"
Write-Host "  RUSTUP_HOME      = $env:RUSTUP_HOME"
Write-Host "  CARGO_TARGET_DIR = $env:CARGO_TARGET_DIR"
