param(
    [Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9.+-]*$')][string] $License,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{40}$')][string] $SignerThumbprint
)
. "$PSScriptRoot/common.ps1"

function Assert-ReleaseSignature([string] $Path) {
    $sig = Get-AuthenticodeSignature -LiteralPath $Path
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Thumbprint -ne $SignerThumbprint) {
        throw "Expected the trusted release signature on $Path."
    }
}

# Verify the embedded compiler itself, even if the outer installer is signed.
Assert-ReleaseSignature $msi
$extract = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
try {
    Invoke-Installer /a "TARGETDIR=`"$($extract.FullName)`""
    $payload = @(Get-ChildItem -Path $extract.FullName -Recurse -Filter blastc.exe -File)
    if ($payload.Count -ne 1) { throw 'Expected one compiler in the installer.' }
    Assert-ReleaseSignature $payload[0].FullName
    if ((& $payload[0].FullName --version) -ne "blastc $version" -or $LASTEXITCODE) {
        throw 'Packaged compiler version mismatch.'
    }
} finally {
    Remove-Item -LiteralPath $extract.FullName -Recurse -Force
}

$id = 'Blasto333.Blastcode'
$repo = 'https://github.com/blasto333/blastcode'
$sha = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash
$productCode = Get-ProductCode
$dir = "$outDir/winget/$version"
New-Item -Path $dir -ItemType Directory -Force | Out-Null
@"
PackageIdentifier: $id
PackageVersion: $version
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.9.0
"@ | Set-Content "$dir/$id.yaml" -Encoding utf8NoBOM
@"
PackageIdentifier: $id
PackageVersion: $version
PackageLocale: en-US
Publisher: Blasto333
PackageName: Blastcode
PackageUrl: $repo
License: '$License'
ShortDescription: Compiler and command-line tools for Blastcode.
ManifestType: defaultLocale
ManifestVersion: 1.9.0
"@ | Set-Content "$dir/$id.locale.en-US.yaml" -Encoding utf8NoBOM
@"
PackageIdentifier: $id
PackageVersion: $version
InstallerType: wix
Scope: machine
Installers:
  - Architecture: x64
    InstallerUrl: $repo/releases/download/v$version/Blastcode-$version-x64.msi
    InstallerSha256: $sha
    ProductCode: '$productCode'
ManifestType: installer
ManifestVersion: 1.9.0
"@ | Set-Content "$dir/$id.installer.yaml" -Encoding utf8NoBOM
winget validate --manifest $dir
if ($LASTEXITCODE) { throw 'WinGet manifest validation failed.' }
