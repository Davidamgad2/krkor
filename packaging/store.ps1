# Build an unsigned submission for Partner Center. Microsoft signs accepted MSIX packages.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9.-]{3,50}$')][string]$IdentityName,
    [Parameter(Mandatory)][ValidatePattern('^CN=.+')][string]$Publisher,
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$PublisherDisplayName,
    [Parameter(Mandatory)][ValidatePattern('^[1-9]\d*\.\d+\.\d+\.0$')][version]$Version,
    [string]$DisplayName = 'krkor',
    [string]$Bin = "$PSScriptRoot\..\target\tv",
    [string]$Destination = "$PSScriptRoot\..\dist",
    [string]$MakeAppx
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (!$MakeAppx) {
    $sdk = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
    $MakeAppx = Get-ChildItem "$sdk\*\x64\makeappx.exe" -File |
        Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (!$MakeAppx) { throw 'Install the Windows SDK or pass -MakeAppx.' }
if ([math]::Max($Version.Major, [math]::Max($Version.Minor, $Version.Build)) -gt 65535) {
    throw 'MSIX version components must fit in 16 bits.'
}

# Stage only distribution files. Never include portable profiles or personal media.
$stage = Join-Path $root "target\msix-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path "$stage\Assets" -Force | Out-Null
New-Item -ItemType Directory -Path $Destination -Force | Out-Null
Copy-Item -LiteralPath "$Bin\krkor.exe","$root\WebView2Loader.dll","$root\LICENSE" -Destination $stage
Copy-Item -LiteralPath "$root\filters\LICENSE" -Destination "$stage\filter-GPLv3.txt"
Copy-Item -LiteralPath "$root\receiver-source\LICENSE" -Destination "$stage\receiver-LICENSE.txt"

[xml]$manifest = Get-Content -LiteralPath "$PSScriptRoot\AppxManifest.xml" -Raw
$manifest.Package.Identity.Name = $IdentityName
$manifest.Package.Identity.Publisher = $Publisher
$manifest.Package.Identity.Version = $Version.ToString()
$manifest.Package.Properties.PublisherDisplayName = $PublisherDisplayName
$manifest.Package.Properties.DisplayName = $DisplayName
$manifest.Package.Applications.Application.VisualElements.DisplayName = $DisplayName
$manifest.Save("$stage\AppxManifest.xml")

Add-Type -AssemblyName System.Drawing
$source = [Drawing.Image]::FromFile("$root\icons\krkor.png")
try {
    foreach ($size in 44, 50, 150) {
        $name = if ($size -eq 50) { 'StoreLogo' } else { "Square${size}x${size}Logo" }
        $icon = [Drawing.Bitmap]::new($source, $size, $size)
        try { $icon.Save("$stage\Assets\$name.png", [Drawing.Imaging.ImageFormat]::Png) }
        finally { $icon.Dispose() }
    }
} finally { $source.Dispose() }

& $MakeAppx pack /o /d $stage /p "$Destination\krkor-$Version-x64.msix"
if ($LASTEXITCODE) { throw 'MakeAppx rejected the package.' }
