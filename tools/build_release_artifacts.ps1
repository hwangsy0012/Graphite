# Build and verify Graphite v1.0.0 Portable & Windows 11 Setup Installer
$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent $ScriptDir
$CargoLocal = Join-Path $ProjectRoot "cargo-local.ps1"
$DistDir = Join-Path $ProjectRoot "dist"
$PayloadDir = Join-Path $ProjectRoot ".rust-env\target\installer_payload"
$PayloadGz = Join-Path $PayloadDir "graphite.exe.gz"
$ReleaseDir = Join-Path $ProjectRoot ".rust-env\target\x86_64-pc-windows-msvc\release"
$MainExe = Join-Path $ReleaseDir "graphite.exe"
$SetupExe = Join-Path $ReleaseDir "graphite_setup.exe"
$PortableOut = Join-Path $DistDir "Graphite_v1.0.0.exe"
$SetupOut = Join-Path $DistDir "Graphite_Setup_v1.0.0.exe"
$SampleMd = Join-Path $ProjectRoot "samples\01_graphite_guide.md"

New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
New-Item -ItemType Directory -Force -Path $PayloadDir | Out-Null

Write-Host "[pack] Building graphite release binary..." -ForegroundColor Cyan
powershell -ExecutionPolicy Bypass -File $CargoLocal build --release -p graphite
if ($LASTEXITCODE -ne 0) { throw "graphite release build failed" }

Copy-Item -Path $MainExe -Destination $PortableOut -Force
Write-Host "[pack] Created portable: $PortableOut" -ForegroundColor Green

Write-Host "[pack] Compressing payload to graphite.exe.gz (level 9)..." -ForegroundColor Cyan
python -c "import gzip, pathlib; src=pathlib.Path(r'$PortableOut').read_bytes(); pathlib.Path(r'$PayloadGz').write_bytes(gzip.compress(src, compresslevel=9)); print('  payload bytes:', len(pathlib.Path(r'$PayloadGz').read_bytes()))"
if ($LASTEXITCODE -ne 0) { throw "gzip payload compression failed" }

Write-Host "[pack] Building graphite-setup release binary..." -ForegroundColor Cyan
powershell -ExecutionPolicy Bypass -File $CargoLocal build --release -p graphite-setup
if ($LASTEXITCODE -ne 0) { throw "graphite-setup release build failed" }

Copy-Item -Path $SetupExe -Destination $SetupOut -Force
Write-Host "[pack] Created setup: $SetupOut" -ForegroundColor Green

Write-Host "`n--- Artifact Sizes & PE VersionInfo ---" -ForegroundColor Cyan
foreach ($f in @($PortableOut, $SetupOut)) {
    $item = Get-Item $f
    Write-Host ("{0} : {1:N2} MB ({2:N0} bytes)" -f $item.Name, ($item.Length / 1MB), $item.Length)
    $item.VersionInfo | Select-Object ProductName, FileDescription, FileVersion, OriginalFilename | Format-List
}

Write-Host "--- E2E Installer Roundtrip Test ---" -ForegroundColor Cyan
$TestInstallDir = Join-Path $env:TEMP "graphite_e2e_install_test"
if (Test-Path $TestInstallDir) { Remove-Item -Recurse -Force $TestInstallDir }

$instProc = Start-Process -FilePath $SetupOut -ArgumentList "--silent-install `"$TestInstallDir`" --no-shortcuts --no-registry" -Wait -PassThru
if ($instProc.ExitCode -ne 0) { throw "Silent install failed with code $($instProc.ExitCode)" }

$ExtractedExe = Join-Path $TestInstallDir "graphite.exe"
$ExtractedIco = Join-Path $TestInstallDir "graphite.ico"
$ExtractedUninst = Join-Path $TestInstallDir "uninstall.exe"

if (-not (Test-Path $ExtractedExe)) { throw "Extracted graphite.exe missing" }
if (-not (Test-Path $ExtractedIco)) { throw "Extracted graphite.ico missing" }
if (-not (Test-Path $ExtractedUninst)) { throw "Extracted uninstall.exe missing" }

$SrcHash = (Get-FileHash -Algorithm SHA256 $PortableOut).Hash
$ExtHash = (Get-FileHash -Algorithm SHA256 $ExtractedExe).Hash
if ($SrcHash -ne $ExtHash) { throw "SHA-256 mismatch! src=$SrcHash ext=$ExtHash" }
Write-Host "  SHA-256 match verified: $ExtHash" -ForegroundColor Green

$p1 = Start-Process -FilePath $ExtractedExe -ArgumentList "`"$SampleMd`"" -PassThru
Start-Sleep -Seconds 3
if ($p1.HasExited) { throw "Installed graphite.exe exited prematurely" }
Stop-Process -Id $p1.Id -Force
Write-Host "  Installed graphite.exe launch smoke test: OK" -ForegroundColor Green

$unProc = Start-Process -FilePath $ExtractedUninst -ArgumentList "--silent-uninstall `"$TestInstallDir`" --no-shortcuts --no-registry" -Wait -PassThru
if ($unProc.ExitCode -ne 0) { throw "Silent uninstall failed with code $($unProc.ExitCode)" }
Write-Host "  Silent uninstall completed cleanly" -ForegroundColor Green

Write-Host "--- Portable Launch Smoke Test ---" -ForegroundColor Cyan
$p2 = Start-Process -FilePath $PortableOut -ArgumentList "`"$SampleMd`"" -PassThru
Start-Sleep -Seconds 3
if ($p2.HasExited) { throw "Portable Graphite_v1.0.0.exe exited prematurely" }
Stop-Process -Id $p2.Id -Force
Write-Host "  Portable Graphite_v1.0.0.exe launch smoke test: OK" -ForegroundColor Green

Write-Host "[pack] ALL RELEASE ARTIFACTS BUILT & VERIFIED!" -ForegroundColor Green
