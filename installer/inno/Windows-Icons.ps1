# Windows desktop icon resources. Read the actual 256px ICO frame: requesting
# that size through System.Drawing.Icon can silently select a 128px frame.
param([Parameter(Mandatory)][string]$SourceRoot,[Parameter(Mandatory)][string]$OutputDir)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName PresentationCore
New-Item -ItemType Directory -Force $OutputDir | Out-Null
function Get-LargestFrame([string]$Path) {
    $stream = [IO.File]::OpenRead($Path)
    try {
        $decoder = [Windows.Media.Imaging.IconBitmapDecoder]::new($stream,
            [Windows.Media.Imaging.BitmapCreateOptions]::PreservePixelFormat,
            [Windows.Media.Imaging.BitmapCacheOption]::OnLoad)
        $frame = $decoder.Frames | Sort-Object PixelWidth -Descending | Select-Object -First 1
        if ($frame.PixelWidth -ne 256 -or $frame.PixelHeight -ne 256) { throw "Missing 256px master: $Path" }
        $encoder = [Windows.Media.Imaging.PngBitmapEncoder]::new()
        $encoder.Frames.Add($frame)
        $mem = [IO.MemoryStream]::new()
        try {
            $encoder.Save($mem)
            $mem.Position = 0
            $image = [Drawing.Bitmap]::new($mem)
            try { return $image.Clone() } finally { $image.Dispose() }
        } finally { $mem.Dispose() }
    } finally { $stream.Dispose() }
}
function Write-IconSet([string]$InputPath,[string]$Stem) {
    $master = Get-LargestFrame $InputPath
    $sizes = @(16,20,24,28,30,32,36,40,44,48,56,60,64,72,80,96,128,160,192,256)
    $out = Join-Path $OutputDir "$Stem.ico"
    $writer = [IO.BinaryWriter]::new([IO.File]::Create($out))
    try {
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]$sizes.Count)
        $offset = 6 + 16 * $sizes.Count
        foreach ($size in $sizes) {
            $bitmap = [Drawing.Bitmap]::new($size,$size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
            $g = [Drawing.Graphics]::FromImage($bitmap)
            $attr = [Drawing.Imaging.ImageAttributes]::new()
            $mem = [IO.MemoryStream]::new()
            try {
                $g.CompositingMode = [Drawing.Drawing2D.CompositingMode]::SourceCopy
                $g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::Half
                $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $attr.SetWrapMode([Drawing.Drawing2D.WrapMode]::TileFlipXY)
                $g.DrawImage($master,[Drawing.Rectangle]::new(0,0,$size,$size),0,0,256,256,[Drawing.GraphicsUnit]::Pixel,$attr)
                $bitmap.Save($mem,[Drawing.Imaging.ImageFormat]::Png)
                $bytes = $mem.ToArray()
                if ($size -eq 256) { [IO.File]::WriteAllBytes((Join-Path $OutputDir "$Stem.png"),$bytes) }
                $writer.Write([byte]($size % 256))
                $writer.Write([byte]($size % 256))
                $writer.Write([uint16]0)
                $writer.Write([uint16]1)
                $writer.Write([uint16]32)
                $writer.Write([uint32]$bytes.Length)
                $writer.Write([uint32]$offset)
                $next = $writer.BaseStream.Position
                $writer.BaseStream.Position = $offset
                $writer.Write([byte[]]$bytes)
                $offset += $bytes.Length
                $writer.BaseStream.Position = $next
            } finally { $mem.Dispose(); $attr.Dispose(); $g.Dispose(); $bitmap.Dispose() }
        }
    } finally { $writer.Dispose(); $master.Dispose() }
    $stream = [IO.File]::OpenRead($out)
    try {
        $result = [Windows.Media.Imaging.IconBitmapDecoder]::new($stream,
            [Windows.Media.Imaging.BitmapCreateOptions]::PreservePixelFormat,
            [Windows.Media.Imaging.BitmapCacheOption]::OnLoad)
        $actual = @($result.Frames | ForEach-Object {
            if ($_.PixelWidth -ne $_.PixelHeight) { throw 'Non-square icon' }
            $_.PixelWidth
        } | Sort-Object)
        if (($actual -join ',') -ne ($sizes -join ',')) { throw "Invalid ICO: $out" }
        Write-Host "Verified $Stem ICO pixels: $actual"
    } finally { $stream.Dispose() }
}
Write-IconSet (Join-Path $SourceRoot 'assets/app-icon/sammail.ico') 'email'
Write-IconSet (Join-Path $SourceRoot 'installer/inno/setup.ico') 'setup'
