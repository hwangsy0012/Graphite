param(
    [switch]$Standalone,
    [switch]$Force
)

$ErrorActionPreference = "Stop"

$ScriptsDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$EnvRoot = Split-Path -Parent $ScriptsDir
$ProjectRoot = Split-Path -Parent $EnvRoot

$LocalCargoHome = Join-Path $EnvRoot "cargo"
$LocalCargoBin = Join-Path $LocalCargoHome "bin"
$LocalRustupHome = Join-Path $EnvRoot "rustup"
$LocalToolchainsDir = Join-Path $LocalRustupHome "toolchains"
$LocalTargetDir = Join-Path $EnvRoot "target"
$ToolchainName = "stable-x86_64-pc-windows-msvc"

Write-Host "[rust-env] Initializing project-local Rust environment at: $EnvRoot" -ForegroundColor Cyan

New-Item -ItemType Directory -Force -Path $LocalCargoBin | Out-Null
New-Item -ItemType Directory -Force -Path $LocalToolchainsDir | Out-Null
New-Item -ItemType Directory -Force -Path $LocalTargetDir | Out-Null

# Locate host rustup binary to bootstrap proxy shims
$HostRustupCmd = Get-Command rustup.exe -ErrorAction SilentlyContinue
$HostRustupExe = if ($HostRustupCmd) {
    $HostRustupCmd.Source
} elseif (Test-Path "$env:USERPROFILE\.cargo\bin\rustup.exe") {
    "$env:USERPROFILE\.cargo\bin\rustup.exe"
} else {
    throw "Host rustup.exe not found. Please install rustup (https://rustup.rs) first."
}

$HostRustupHome = if ($env:RUSTUP_HOME -and ($env:RUSTUP_HOME -ne $LocalRustupHome)) {
    $env:RUSTUP_HOME
} else {
    Join-Path $env:USERPROFILE ".rustup"
}

$ProxyNames = @(
    "rustup.exe",
    "cargo.exe",
    "rustc.exe",
    "rustdoc.exe",
    "rustfmt.exe",
    "cargo-fmt.exe",
    "clippy-driver.exe",
    "cargo-clippy.exe",
    "rust-analyzer.exe"
)

$LocalRustupExe = Join-Path $LocalCargoBin "rustup.exe"
if ($Force -or -not (Test-Path $LocalRustupExe)) {
    Copy-Item -Path $HostRustupExe -Destination $LocalRustupExe -Force
}

foreach ($Name in $ProxyNames) {
    if ($Name -eq "rustup.exe") { continue }
    $Dest = Join-Path $LocalCargoBin $Name
    if ($Force -or -not (Test-Path $Dest)) {
        if (Test-Path $Dest) { Remove-Item $Dest -Force }
        try {
            New-Item -ItemType HardLink -Path $Dest -Target $LocalRustupExe | Out-Null
        } catch {
            Copy-Item -Path $LocalRustupExe -Destination $Dest -Force
        }
    }
}

$HostToolchainPath = Join-Path (Join-Path $HostRustupHome "toolchains") $ToolchainName
$LocalToolchainPath = Join-Path $LocalToolchainsDir $ToolchainName

if ($Force -and (Test-Path $LocalToolchainPath)) {
    $Item = Get-Item $LocalToolchainPath -Force
    if ($Item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        cmd /c rmdir "$LocalToolchainPath" | Out-Null
    } else {
        Remove-Item -Recurse -Force $LocalToolchainPath
    }
}

$PrevRustupHome = $env:RUSTUP_HOME
$PrevCargoHome = $env:CARGO_HOME
$PrevPath = $env:PATH

try {
    $env:RUSTUP_HOME = $LocalRustupHome
    $env:CARGO_HOME = $LocalCargoHome
    $env:PATH = "$LocalCargoBin;$PrevPath"

    if (-not (Test-Path $LocalToolchainPath)) {
        if ((-not $Standalone) -and (Test-Path $HostToolchainPath)) {
            Write-Host "[rust-env] Linking toolchain '$ToolchainName' into project environment..." -ForegroundColor Cyan
            New-Item -ItemType Junction -Path $LocalToolchainPath -Target $HostToolchainPath | Out-Null
        } else {
            Write-Host "[rust-env] Installing standalone toolchain '$ToolchainName' into project environment..." -ForegroundColor Cyan
            & $LocalRustupExe toolchain install $ToolchainName --component rustfmt,clippy
            if ($LASTEXITCODE -ne 0) { throw "rustup toolchain install failed with exit code $LASTEXITCODE" }
        }
    }

    & $LocalRustupExe default $ToolchainName
    if ($LASTEXITCODE -ne 0) { throw "rustup default failed with exit code $LASTEXITCODE" }

    Write-Host "[rust-env] Verifying isolated toolchain..." -ForegroundColor Cyan
    & (Join-Path $LocalCargoBin "rustc.exe") --version
    & (Join-Path $LocalCargoBin "cargo.exe") --version
    Write-Host "[rust-env] Setup complete! Activate with: . .\activate-rust.ps1" -ForegroundColor Green
} finally {
    $env:RUSTUP_HOME = $PrevRustupHome
    $env:CARGO_HOME = $PrevCargoHome
    $env:PATH = $PrevPath
}
