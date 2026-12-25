[CmdletBinding()]
param(
    [string] $MsiPath,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string] $ExpectedSha256,
    [Parameter(Mandatory)]
    [ValidatePattern('^[0-9a-fA-F]{40}$')][string] $SignerThumbprint,
    [ValidatePattern('^[0-9a-fA-F]{64}$')][string] $CompilerSha256,
    [switch] $GenerateOnly
)
. "$PSScriptRoot/common.ps1"

if ($MsiPath) { $msi = (Resolve-Path -LiteralPath $MsiPath).Path }
$sha = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash
if ($sha -ne $ExpectedSha256) { throw 'MSI does not match the approved release SHA-256.' }
function Assert-ReleaseSignature([string] $Path) {
    & "$PSScriptRoot/verify-publisher.ps1" -Path $Path
    $sig = Get-AuthenticodeSignature -LiteralPath $Path
    if ($sig.SignerCertificate.Thumbprint -ne $SignerThumbprint) {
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

# The Windows 2025 runner uses WinGet 1.11, which ships these 1.10 schemas.
$schemaVersion = '1.10.0'
$id = 'BlastoInc.Blasto'
$repo = 'https://github.com/blastoinc/blasto'
$productCode = [guid]::Parse((Get-ProductCode)).ToString('B').ToUpperInvariant()
$dir = "$outDir/winget/$version"
New-Item -Path $dir -ItemType Directory -Force | Out-Null
@"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.version.${schemaVersion}.schema.json
PackageIdentifier: $id
PackageVersion: $version
DefaultLocale: en-US
ManifestType: version
ManifestVersion: $schemaVersion
"@ | Set-Content "$dir/$id.yaml" -Encoding utf8NoBOM
@"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.defaultLocale.${schemaVersion}.schema.json
PackageIdentifier: $id
PackageVersion: $version
PackageLocale: en-US
Publisher: BlastoInc
PackageName: Blasto
PackageUrl: $repo
License: MIT
LicenseUrl: $repo/blob/v$version/LICENSE
ShortDescription: Compiler and command-line tools for Blasto.
Description: Blasto compiles .blasto programs using Rust. Native builds require a compatible Rust toolchain, MSVC build tools and the Windows SDK.
ManifestType: defaultLocale
ManifestVersion: $schemaVersion
"@ | Set-Content "$dir/$id.locale.en-US.yaml" -Encoding utf8NoBOM
@"
# yaml-language-server: `$schema=https://aka.ms/winget-manifest.installer.${schemaVersion}.schema.json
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
ManifestVersion: $schemaVersion
"@ | Set-Content "$dir/$id.installer.yaml" -Encoding utf8NoBOM
if ($GenerateOnly) {
    Write-Warning "Generated manifests in $dir without WinGet validation."
} else {
    winget --version
    winget validate --manifest $dir
    if ($LASTEXITCODE) { throw 'WinGet manifest validation failed.' }
}
