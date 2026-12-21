$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$env:SAMMAIL_REQUIRE_WINRES = "1"
& ./installer/inno/Windows-Icons.ps1 -SourceRoot $PSScriptRoot -OutputDir (Join-Path $PSScriptRoot 'target/email-icons')
$env:EMAIL_DPI_ICONS = '1'
cargo build --release -p sammail --bin E-mail --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw "Build failed" }
Write-Host "target/x86_64-pc-windows-msvc/release/E-mail.exe"
