param(
    [Parameter(Mandatory=$true)][string]$SourceRoot,
    [Parameter(Mandatory=$true)][string]$PayloadDir,
    [string]$CompilerPath
)
$ErrorActionPreference = 'Stop'
$SourceRoot = (Resolve-Path $SourceRoot).Path
$PayloadDir = (Resolve-Path $PayloadDir).Path
$root = $PSScriptRoot
$stage = Join-Path $root 'stage'
if (!(Test-Path (Join-Path $PayloadDir 'E-mail.exe'))) { throw 'E-mail.exe missing' }
$version = [regex]::Match((Get-Content (Join-Path $SourceRoot 'Cargo.toml') -Raw), '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
if ($version -notmatch '^\d+\.\d+\.\d+([+-][A-Za-z0-9.-]+)?$') { throw 'Invalid version' }
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $stage 'payload') | Out-Null
Copy-Item (Join-Path $PayloadDir 'E-mail.exe') (Join-Path $stage 'payload')
Copy-Item (Join-Path $SourceRoot 'OFL-NunitoSans.txt') (Join-Path $stage 'payload')
foreach ($f in 'LICENSE','LICENSE-MIT','LICENSE-APACHE','ATTRIBUTION.md','README.md','commit.txt','E-mail.cer') {
    $from = Join-Path $PayloadDir $f
    if ($f -eq 'README.md') { $from = Join-Path $root 'docs/README.md' }
    if (!(Test-Path $from)) { $from = Join-Path $SourceRoot $f }
    if (Test-Path $from) { Copy-Item $from (Join-Path $stage 'payload') }
}
Add-Type -AssemblyName System.Drawing
$logo = [Drawing.Image]::FromFile((Join-Path $SourceRoot 'assets/app-icon/email.png'))
function New-WizardGraphic([int]$w,[int]$h,[int]$size,[string]$name,[bool]$stripe) {
    $bitmap = [Drawing.Bitmap]::new($w,$h)
    $g = [Drawing.Graphics]::FromImage($bitmap)
    $brush = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(197,67,76))
    try {
        $g.Clear([Drawing.Color]::FromArgb(242,242,242))
        $g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $fit = [Math]::Min($size, [Math]::Min($w - 24, $h - 24))
        $scale = [Math]::Min($fit / $logo.Width, $fit / $logo.Height)
        $lw = [int]($logo.Width * $scale); $lh = [int]($logo.Height * $scale)
        $g.DrawImage($logo,[int](($w-$lw)/2),[int](($h-$lh)/2),$lw,$lh)
        if ($stripe) { $g.FillRectangle($brush,[int](($w-48)/2),$h-38,48,4) }
        $bitmap.Save((Join-Path $stage $name),[Drawing.Imaging.ImageFormat]::Png)
    } finally { $brush.Dispose(); $g.Dispose(); $bitmap.Dispose() }
}
try {
    # Match the two Inno image areas: 164:314 and square. The gray backing
    # distinguishes the entire white rounded-square icon from the white wizard.
    New-WizardGraphic 656 1256 456 'wizard.png' $true
    New-WizardGraphic 232 232 184 'logo-small.png' $false
} finally { $logo.Dispose() }
if ($CompilerPath) {
    $compiler = (Resolve-Path -LiteralPath $CompilerPath).Path
} else {
    $candidates = @(
        (Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')
    )
    $compiler = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (!$compiler) { throw 'Inno Setup compiler not found; supply -CompilerPath.' }
Write-Host "Compiler: $compiler"
Write-Host "File version: $((Get-Item $compiler).VersionInfo.FileVersion)"
# The .iss file checks VER via the compiler itself, not Windows resource metadata.
& $compiler "/DAppVersion=$version" (Join-Path $root 'E-mail.iss')
if ($LASTEXITCODE -ne 0) { throw 'Inno compilation failed' }
$setup = Join-Path $root 'output/E-mail-Setup-x64.exe'
if (!(Test-Path $setup)) { throw 'Setup output missing' }
(Get-FileHash $setup -Algorithm SHA256).Hash + '  E-mail-Setup-x64.exe' | Set-Content (Join-Path $root 'output/SHA256.txt')
