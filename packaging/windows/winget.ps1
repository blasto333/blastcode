[CmdletBinding(DefaultParameterSetName = 'Signed')]
param(
    [string] $MsiPath,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string] $ExpectedSha256,
    [Parameter(Mandatory, ParameterSetName = 'Signed')]
    [ValidatePattern('^[0-9a-fA-F]{40}$')][string] $SignerThumbprint,
    [Parameter(Mandatory, ParameterSetName = 'Preview')][switch] $AllowUnsignedPreview,
    [ValidatePattern('^[0-9a-fA-F]{64}$')][string] $CompilerSha256,
    [switch] $GenerateOnly
)
. "$PSScriptRoot/common.ps1"

if ($MsiPath) { $msi = (Resolve-Path -LiteralPath $MsiPath).Path }
$sha = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash
if ($sha -ne $ExpectedSha256) { throw 'MSI does not match the approved release SHA-256.' }
if ($AllowUnsignedPreview) {
    if ($version -ne '0.1.0') { throw 'Unsigned preview is only supported for Blasto 0.1.0.' }
    Write-Warning 'Verifying the pinned unsigned 0.1.0 preview. Authenticode identity is unavailable.'
}

function Assert-ReleaseSignature([string] $Path) {
    $sig = Get-AuthenticodeSignature -LiteralPath $Path
    if ($AllowUnsignedPreview -and $sig.Status -eq 'NotSigned') { return }
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Thumbprint -ne $SignerThumbprint) {
        throw "Expected the trusted release signature on $Path."
    }
}

# Verify the embedded compiler itself, even if the outer installer is signed.
Assert-ReleaseSignature $msi
$extract = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
try {
    Invoke-Installer /a "TARGETDIR=`"$($extract.FullName)`""
    $payload = @(Get-ChildItem -Path $extract.FullName -Recurse -Filter blasto.exe -File)
    if ($payload.Count -ne 1) { throw 'Expected one compiler in the installer.' }
    if ($CompilerSha256 -and (Get-FileHash -LiteralPath $payload[0].FullName -Algorithm SHA256).Hash -ne $CompilerSha256) {
        throw 'Packaged compiler differs from the release executable.'
    }
    Assert-ReleaseSignature $payload[0].FullName
    $reported = & $payload[0].FullName --version
    if ($LASTEXITCODE -or "$reported" -ne "blasto $version") {
        throw 'Packaged compiler version mismatch.'
    }
} finally {
    Remove-Item -LiteralPath $extract.FullName -Recurse -Force
}

$id = 'Blasto333.Blasto'
$repo = 'https://github.com/blasto333/blasto'
$productCode = [guid]::Parse((Get-ProductCode)).ToString('B').ToUpperInvariant()
$dir = "$outDir/winget/$version"
New-Item -Path $dir -ItemType Directory -Force | Out-Null
@"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.version.1.28.0.schema.json
PackageIdentifier: $id
PackageVersion: $version
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.28.0
"@ | Set-Content "$dir/$id.yaml" -Encoding utf8NoBOM
@"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.defaultlocale.1.28.0.schema.json
PackageIdentifier: $id
PackageVersion: $version
PackageLocale: en-US
Publisher: Blasto333
PackageName: Blasto
PackageUrl: $repo
License: MIT
LicenseUrl: $repo/blob/v$version/LICENSE
ShortDescription: Compiler and command-line tools for Blasto.
Description: Blasto compiles .blast programs using Rust. Native builds require a compatible Rust toolchain, MSVC build tools and the Windows SDK.
ManifestType: defaultLocale
ManifestVersion: 1.28.0
"@ | Set-Content "$dir/$id.locale.en-US.yaml" -Encoding utf8NoBOM
@"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.installer.1.28.0.schema.json
PackageIdentifier: $id
PackageVersion: $version
InstallerType: wix
Scope: machine
ElevationRequirement: elevationRequired
Commands:
  - blasto
Installers:
  - Architecture: x64
    InstallerUrl: $repo/releases/download/v$version/Blasto-$version-x64.msi
    InstallerSha256: $sha
    ProductCode: '$productCode'
ManifestType: installer
ManifestVersion: 1.28.0
"@ | Set-Content "$dir/$id.installer.yaml" -Encoding utf8NoBOM
if ($GenerateOnly) {
    Write-Warning "Generated manifests in $dir without WinGet validation."
} else {
    winget validate --manifest $dir
    if ($LASTEXITCODE) { throw 'WinGet manifest validation failed.' }
}
