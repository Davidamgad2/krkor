param([string]$Bin = "$PSScriptRoot\target\tv", [string]$Destination = "$PSScriptRoot")
$ErrorActionPreference = 'Stop'
$launcher = Join-Path $Bin 'krkor-portable.exe'
$gui = Join-Path $Bin 'krkor.exe'
$packaged = Join-Path $Destination 'krkor-portable.exe'
if ([System.IO.Path]::GetFullPath($packaged) -eq [System.IO.Path]::GetFullPath($launcher)) {throw 'Use a different output directory.'}
$stream = [System.IO.File]::Create($packaged)
try {
    foreach ($file in @($launcher,$gui)) {
        $inputStream = [System.IO.File]::OpenRead($file)
        try { $inputStream.CopyTo($stream) } finally { $inputStream.Dispose() }
    }
    $stream.Write([BitConverter]::GetBytes([long](Get-Item -LiteralPath $gui).Length))
    $stream.Write([System.Text.Encoding]::ASCII.GetBytes('KRKORTV1'))
} finally { $stream.Dispose() }
Copy-Item -LiteralPath $gui -Destination (Join-Path $Destination 'krkor.exe') -Force
