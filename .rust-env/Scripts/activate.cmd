@echo off
set "SCRIPTS_DIR=%~dp0"
for %%I in ("%SCRIPTS_DIR%..") do set "RUST_VIRTUAL_ENV=%%~fI"
set "RUSTUP_HOME=%RUST_VIRTUAL_ENV%\rustup"
set "CARGO_HOME=%RUST_VIRTUAL_ENV%\cargo"
set "CARGO_TARGET_DIR=%RUST_VIRTUAL_ENV%\target"
set "PATH=%CARGO_HOME%\bin;%PATH%"
set "PROMPT=(.rust-env) %PROMPT%"
echo [.rust-env] Activated isolated Rust environment (%RUST_VIRTUAL_ENV%)
echo   CARGO_HOME       = %CARGO_HOME%
echo   RUSTUP_HOME      = %RUSTUP_HOME%
echo   CARGO_TARGET_DIR = %CARGO_TARGET_DIR%
