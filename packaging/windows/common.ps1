$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows -or -not [Environment]::Is64BitProcess) {
    throw 'Use 64-bit PowerShell 7 on Windows x64.'
}

$root = (Resolve-Path "$PSScriptRoot/../..").Path
$metadata = cargo metadata --manifest-path "$root/Cargo.toml" --no-deps --locked --format-version 1
if ($LASTEXITCODE) { throw 'Cannot read the locked Cargo project.' }
$version = ($metadata | ConvertFrom-Json).packages[0].version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "Expected a numeric MSI version, got $version." }
$compiler = Join-Path $root "target/release/blasto.exe"
$outDir = Join-Path $root "target/windows"
$msi = Join-Path $outDir "Blasto-$version-x64.msi"

function Invoke-Installer([string] $Operation, [string] $Options = '') {
    $arguments = "$Operation `"$msi`" /qn /norestart $Options"
    $proc = Start-Process msiexec.exe -ArgumentList $arguments -Wait -PassThru
    if ($proc.ExitCode -ne 0) { throw "msiexec $Operation failed with $($proc.ExitCode)." }
}

function Get-ProductCode {
    $api = New-Object -ComObject WindowsInstaller.Installer
    $db = $api.OpenDatabase($msi, 0)
    $view = $db.OpenView('SELECT `Value` FROM `Property` WHERE `Property` = ''ProductCode''')
    [void]$view.Execute()
    $code = $view.Fetch().StringData(1)
    [void]$view.Close()
    return [guid]::Parse($code).ToString('B').ToUpperInvariant()
}
