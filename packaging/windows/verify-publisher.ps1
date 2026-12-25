param([Parameter(Mandatory)][string] $Path)
$ErrorActionPreference = 'Stop'
$signature = Get-AuthenticodeSignature -LiteralPath $Path
if ($signature.Status -ne 'Valid' -or !$signature.TimeStamperCertificate) {
    throw 'Expected a trusted, timestamped Authenticode signature.'
}
$name = $signature.SignerCertificate.GetNameInfo(
    [System.Security.Cryptography.X509Certificates.X509NameType]::SimpleName, $false)
if ([string]::IsNullOrWhiteSpace($name)) {
    throw 'The signed file has an empty publisher name.'
}
if (![string]::IsNullOrWhiteSpace($env:PUBLISHER) -and $name -cne $env:PUBLISHER) {
    throw 'The certificate name differs from the approved individual publisher.'
}
