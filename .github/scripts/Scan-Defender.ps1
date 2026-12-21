# Windows hosted runners only. Do not execute or upload any target before success.
[CmdletBinding()]
param([Parameter(Mandatory)][string[]]$Files)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$targets = foreach ($file in $Files) {
    $item = Get-Item -LiteralPath $file
    if ($item.PSIsContainer -or !$item.Length -or $item.Extension -notin @('.exe', '.msix')) {
        throw "Expected a non-empty executable or MSIX: $file"
    }
    Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256
}
$scanner = Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'
if ((Get-Service WinDefend).Status -ne 'Running') { Start-Service WinDefend }
& $scanner -SignatureUpdate -MMPC
if ($LASTEXITCODE -ne 0) { throw "Defender update failed ($LASTEXITCODE)" }
$status = Get-MpComputerStatus
if (!$status.AMServiceEnabled -or !$status.AntivirusEnabled -or
    !$status.AntivirusSignatureVersion -or !$status.AntivirusSignatureLastUpdated -or
    $status.AntivirusSignatureLastUpdated -lt (Get-Date).AddHours(-48)) {
    throw 'Defender unavailable or security intelligence out of date'
}
Write-Host "Defender engine $($status.AMEngineVersion), definitions $($status.AntivirusSignatureVersion)"
foreach ($target in $targets) {
    Write-Host "Scanning $($target.Path) SHA256 $($target.Hash)"
    # Report-only custom scan includes archives and ignores exclusions. No global
    # preference changes. Require an explicit clean verdict, not just exit code 0.
    $result = & $scanner -Scan -ScanType 3 -File $target.Path -DisableRemediation 2>&1
    $code = $LASTEXITCODE
    $result | ForEach-Object { Write-Host "Defender: $_" }
    if ($code -ne 0 -or ($result -join " ") -notmatch '\bfound no threats\b') {
        throw "Defender did not confirm a clean scan for $($target.Path) (exit $code)"
    }
}
foreach ($target in $targets) {
    if ((Get-FileHash -LiteralPath $target.Path -Algorithm SHA256).Hash -ne $target.Hash) {
        throw "File changed during scan: $($target.Path)"
    }
    $line = "Defender $($status.AntivirusSignatureVersion) passed: $(Split-Path $target.Path -Leaf) SHA256 $($target.Hash)"
    Write-Host $line
    if ($env:GITHUB_STEP_SUMMARY) { Add-Content -LiteralPath $env:GITHUB_STEP_SUMMARY -Value "- $line" }
}
