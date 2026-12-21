$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($env:EMAIL_STORE_BUILD -ne '1') { throw 'Use the dedicated Store build workflow' }
$identity = @($env:STORE_NAME, $env:STORE_PUBLISHER, $env:STORE_PUBLISHER_DISPLAY, $env:STORE_DISPLAY)
$count = @($identity | Where-Object { ![string]::IsNullOrWhiteSpace($_) }).Count
if ($count -eq 0) {
    $identity = @('Email.Desktop.Preview','CN=Email Desktop Preview','E-mail Preview','E-mail')
    $channel = 'PREVIEW'
    Write-Warning 'Provisional identity. Do not submit to Partner Center.'
} elseif ($count -eq 4) {
    $channel = 'Store'
} else { throw 'Provide all four Store identity variables together' }
$name,$publisher,$owner,$display = $identity | ForEach-Object { [Security.SecurityElement]::Escape($_) }
$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
if (!$version) { throw 'Expected a stable three-part workspace version' }
$tool = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\makeappx.exe' |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$tool) { throw 'Windows SDK MakeAppx missing' }
New-Item -ItemType Directory -Path 'msix/Assets','out' | Out-Null
Copy-Item 'target/x86_64-pc-windows-msvc/release/E-mail.exe','LICENSE-MIT','LICENSE-APACHE','ATTRIBUTION.md','OFL-NunitoSans.txt' -Destination msix/
Add-Type -AssemblyName System.Drawing
$icon = [Drawing.Icon]::new((Resolve-Path 'assets/app-icon/sammail.ico').Path,256,256)
$source = $icon.ToBitmap()
foreach ($size in 44,50,150) {
    $bitmap = [Drawing.Bitmap]::new($size,$size)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $graphics.DrawImage($source,0,0,$size,$size)
    $graphics.Dispose()
    $bitmap.Save((Join-Path $PWD "msix/Assets/Logo$size.png"),[Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
}
$source.Dispose()
$icon.Dispose()
@"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name="$name" Publisher="$publisher" Version="$version.0" ProcessorArchitecture="x64"/>
 <Properties>
  <DisplayName>$display</DisplayName>
  <PublisherDisplayName>$owner</PublisherDisplayName>
  <Logo>Assets\Logo50.png</Logo>
 </Properties>
 <Dependencies>
  <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0"/>
 </Dependencies>
 <Resources><Resource Language="it-IT"/><Resource Language="en-US"/></Resources>
 <Applications>
  <Application Id="Email" Executable="E-mail.exe" EntryPoint="Windows.FullTrustApplication">
   <uap:VisualElements DisplayName="$display" Description="E-mail" BackgroundColor="transparent"
    Square150x150Logo="Assets\Logo150.png" Square44x44Logo="Assets\Logo44.png"/>
  </Application>
 </Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@ | Set-Content -Encoding utf8 'msix/AppxManifest.xml'
$package = "out/E-mail-$version-x64-$channel.msix"
& $tool.FullName pack /d msix /p $package /o
if ($LASTEXITCODE -ne 0) { throw 'MSIX validation failed' }
& $tool.FullName unpack /p $package /d checked /o
if ($LASTEXITCODE -ne 0) { throw 'MSIX extraction failed' }
foreach ($file in Get-ChildItem msix -Recurse -File) {
    $relative = [IO.Path]::GetRelativePath((Resolve-Path 'msix').Path,$file.FullName)
    if ((Get-FileHash $file.FullName).Hash -ne (Get-FileHash (Join-Path 'checked' $relative)).Hash) {
        throw "Mismatch after packaging: $relative"
    }
}
Write-Host "Validated $package ($channel)"
