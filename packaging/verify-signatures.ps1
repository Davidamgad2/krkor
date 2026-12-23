[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('azure', 'unsigned')][string]$Mode,
    [Parameter(Mandatory)][string]$Directory
)
$ErrorActionPreference = 'Stop'
$publisher = $null
foreach ($file in 'krkor.exe', 'krkor-portable.exe') {
    $signature = Get-AuthenticodeSignature -LiteralPath (Join-Path $Directory $file)
    if ($Mode -eq 'unsigned') {
        if ($signature.Status -ne 'NotSigned') { throw "Unexpected signature on $file." }
        continue
    }
    if ($signature.SignatureType -ne 'Authenticode' -or $signature.Status -ne 'Valid' -or
        !$signature.SignerCertificate -or !$signature.TimeStamperCertificate) {
        throw "$file requires a valid timestamped Authenticode signature. Status = $($signature.Status)."
    }
    $subject = $signature.SignerCertificate.Subject
    if ($publisher -and $publisher -ne $subject) { throw 'The two publishers differ.' }
    $publisher = $subject
}
if ($Mode -eq 'azure') {
    "Both executables have verified, timestamped Authenticode signatures from $publisher."
} else {
    'This build is unsigned. Windows SmartScreen may show **Windows protected your PC**.'
}
