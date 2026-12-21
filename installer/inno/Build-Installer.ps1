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
& (Join-Path $root 'Windows-Icons.ps1') -SourceRoot $SourceRoot -OutputDir $stage
$logo = [Drawing.Image]::FromFile((Join-Path $stage 'email.png'))
function New-WizardGraphic([int]$w,[int]$h,[int]$size,[string]$name,[bool]$stripe) {
    $bitmap = [Drawing.Bitmap]::new($w,$h)
    $g = [Drawing.Graphics]::FromImage($bitmap)
    $brush = [Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(197,67,76))
    try {
        $g.Clear([Drawing.Color]::FromArgb(242,242,242))
        $g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $fit = [Math]::Min($size, [Math]::Min($w, $h))
        $scale = [Math]::Min($fit / $logo.Width, $fit / $logo.Height)
        $lw = [int]($logo.Width * $scale); $lh = [int]($logo.Height * $scale)
        $rect = [Drawing.Rectangle]::new([int](($w-$lw)/2),[int](($h-$lh)/2),$lw,$lh)
        $g.DrawImage($logo,$rect,0,0,$logo.Width,$logo.Height,[Drawing.GraphicsUnit]::Pixel)
        if ($stripe) {
            $unit = $w / 164.0
            $g.FillRectangle($brush,[int](($w-12*$unit)/2),[int]($h-9.5*$unit),[int](12*$unit),[int]$unit)
        }
        $bitmap.Save((Join-Path $stage $name),[Drawing.Imaging.ImageFormat]::Png)
    } finally { $brush.Dispose(); $g.Dispose(); $bitmap.Dispose() }
}
try {
    foreach ($width in 164,202,240,269,315,336,380,430,480,534,656) {
        New-WizardGraphic $width ([int]($width*314/164)) ([int]($width*114/164)) "wizard-$width.png" $true
    }
    foreach ($width in 58,77,97,110,124,140,154,176,232) {
        New-WizardGraphic $width $width ([int]($width*46/58)) "logo-small-$width.png" $false
    }
    Write-Host "Wizard master $($logo.Width)px; generated 11 side panels and 9 header logos"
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
