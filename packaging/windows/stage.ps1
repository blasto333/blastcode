# Run on a disposable Windows runner after the final MSI has been built.
param([switch] $Rehearse)
. "$PSScriptRoot/common.ps1"

$sha = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash
$exeSha = (Get-FileHash -LiteralPath $compiler -Algorithm SHA256).Hash
$manifest = @{
    MsiPath = $msi
    ExpectedSha256 = $sha
    CompilerSha256 = $exeSha
    GenerateOnly = $true
}
if ($Rehearse) {
    if ($version -eq '0.1.0') {
        & "$PSScriptRoot/winget.ps1" @manifest -AllowUnsignedPreview
    }
} else {
    & "$PSScriptRoot/verify-publisher.ps1" -Path $compiler
    & "$PSScriptRoot/verify-publisher.ps1" -Path $msi
    $thumbprint = (Get-AuthenticodeSignature -LiteralPath $compiler).SignerCertificate.Thumbprint
    & "$PSScriptRoot/winget.ps1" @manifest -SignerThumbprint $thumbprint
}
& "$PSScriptRoot/smoke.ps1"

python packaging/release/package.py stage win32-x64 $compiler dist
if ($LASTEXITCODE) { throw 'Could not stage the Windows compiler.' }
python packaging/release/package.py bundle dist
if ($LASTEXITCODE) { throw 'Could not package the Windows compiler.' }
Copy-Item -LiteralPath $msi -Destination dist/downloads/
$filename = Split-Path -Leaf $msi
"$($sha.ToLowerInvariant())  $filename" | Add-Content dist/downloads/SHA256SUMS -Encoding utf8NoBOM
Get-Content dist/downloads/SHA256SUMS
