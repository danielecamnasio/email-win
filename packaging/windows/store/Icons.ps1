# Provide exact shell sizes and explicit DPI variants in a single resource index.
param([Parameter(Mandatory)][string]$Sdk,[Parameter(Mandatory)][string]$Package)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$icon = [Drawing.Icon]::new((Resolve-Path 'assets/app-icon/sammail.ico').Path,256,256)
Write-Host "Default Windows icon decoder selected $($icon.Width)x$($icon.Height)"
# In an ICO directory a zero width or height encodes 256. Select the PNG
# frame directly instead of letting GDI choose a smaller bitmap.
$bytes = [IO.File]::ReadAllBytes((Resolve-Path 'assets/app-icon/sammail.ico').Path)
$count = [BitConverter]::ToUInt16($bytes,4)
$frame = $null
for ($i=0; $i -lt $count; $i++) {
    $pos = 6 + 16 * $i
    if ($bytes[$pos] -eq 0 -and $bytes[$pos+1] -eq 0) {
        $length = [BitConverter]::ToInt32($bytes,$pos+8)
        $offset = [BitConverter]::ToInt32($bytes,$pos+12)
        $frame = [IO.MemoryStream]::new($bytes,$offset,$length,$false)
        break
    }
}
if (!$frame) { throw 'No full resolution ICO frame' }
$source = [Drawing.Bitmap]::new($frame)
if ($source.Width -ne 256 -or $source.Height -ne 256) { throw 'Expected 256px icon source' }
function Write-Logo([string]$Name,[int]$Size) {
    $bmp = [Drawing.Bitmap]::new($Size,$Size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [Drawing.Graphics]::FromImage($bmp)
    $attr = [Drawing.Imaging.ImageAttributes]::new()
    try {
        $g.CompositingMode = [Drawing.Drawing2D.CompositingMode]::SourceCopy
        $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::Half
        $attr.SetWrapMode([Drawing.Drawing2D.WrapMode]::TileFlipXY)
        $rect = [Drawing.Rectangle]::new(0,0,$Size,$Size)
        $g.DrawImage($source,$rect,0,0,256,256,[Drawing.GraphicsUnit]::Pixel,$attr)
        $bmp.Save((Join-Path $PWD "msix/Assets/$Name.png"),[Drawing.Imaging.ImageFormat]::Png)
    } finally { $g.Dispose(); $bmp.Dispose(); $attr.Dispose() }
}
try {
    foreach ($base in 44,50,150) {
        foreach ($scale in 100,125,150,200,250,300,400) {
            Write-Logo "Logo$base.scale-$scale" ([Math]::Ceiling($base*$scale/100))
        }
    }
    foreach ($size in 16,20,24,30,32,36,40,48,60,64,72,80,96,256) {
        foreach ($suffix in '', '_altform-unplated', '_altform-lightunplated') {
            Write-Logo "Logo44.targetsize-$size$suffix" $size
        }
    }
} finally { $source.Dispose(); $frame.Dispose(); $icon.Dispose() }
$pri = Join-Path $Sdk 'makepri.exe'
& $pri createconfig /cf pri-config.xml /dq it-IT /o
if ($LASTEXITCODE) { throw 'PRI configuration failed' }
[xml]$config = Get-Content -Raw pri-config.xml
foreach ($node in $config.SelectNodes('//packaging')) { $null = $node.ParentNode.RemoveChild($node) }
$config.Save((Join-Path $PWD 'pri-config.xml'))
& $pri new /pr msix /cf pri-config.xml /mn msix/AppxManifest.xml /in $Package /of msix/resources.pri /o
if ($LASTEXITCODE) { throw 'PRI creation failed' }
& $pri dump /if msix/resources.pri /of indexed.xml /dt detailed /o
if ($LASTEXITCODE) { throw 'PRI inspection failed' }
$dump = Get-Content -Raw indexed.xml
$assets = @(Get-ChildItem 'msix/Assets/*.png')
if ($assets.Count -ne 63) { throw 'Incomplete shell icon set' }
foreach ($asset in $assets) {
    if (!$dump.Contains($asset.Name)) { throw "Missing resource: $($asset.Name)" }
    $expected = if ($asset.Name -match 'targetsize-(\d+)') { [int]$Matches[1] }
        elseif ($asset.Name -match 'Logo(\d+)\.scale-(\d+)') { [Math]::Ceiling([int]$Matches[1]*[int]$Matches[2]/100) }
        else { throw 'Unexpected asset name' }
    $img = [Drawing.Bitmap]::new($asset.FullName)
    try {
        if ($img.Width -ne $expected -or $img.Height -ne $expected -or $img.GetPixel(0,0).A -gt 30) {
            throw "Check icon dimensions or alpha: $($asset.Name)"
        }
    } finally { $img.Dispose() }
}
Write-Host 'Verified 63 indexed shell assets with correct dimensions and transparent corners'
