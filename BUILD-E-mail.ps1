$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$env:MAILCRAFT_REQUIRE_WINRES = "1"
cargo build --release -p mailcraft --bin E-mail --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw "Build failed" }
Write-Host "target/x86_64-pc-windows-msvc/release/E-mail.exe"
