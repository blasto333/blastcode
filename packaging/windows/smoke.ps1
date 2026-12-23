# Run only on a fresh disposable Windows runner, elevated.
. "$PSScriptRoot/common.ps1"
$installDir = Join-Path $env:ProgramFiles 'Blasto'
$installed = Join-Path $installDir 'blasto.exe'

function Test-PathEntry {
    $entries = [Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';'
    return (($entries | ForEach-Object { $_.TrimEnd('\') }) -contains $installDir)
}

if ((Test-Path $installDir) -or (Test-PathEntry)) { throw 'Refusing to modify an existing install.' }
Invoke-Installer /i
try {
    if (-not (Test-Path (Join-Path $installDir 'LICENSE.txt'))) { throw 'License file missing.' }
    if (-not (Test-PathEntry)) { throw 'Installation did not add the compiler to PATH.' }
    if ((& $installed --version) -ne "blasto $version" -or $LASTEXITCODE) {
        throw 'Installed CLI version check failed.'
    }
    Invoke-Installer /fa
    $spec = & $installed spec check "$root/spec/room.blastospec" | ConvertFrom-Json
    if ($LASTEXITCODE -or $spec.state -ne 'valid' -or $spec.examples -ne 2) {
        throw 'Installed Blasto Spec check failed after repair.'
    }
    if ((& $installed run "$root/examples/hello.blasto") -ne 'Hello, Blasto!' -or $LASTEXITCODE) {
        throw 'Sample program failed after repair.'
    }
} finally {
    Invoke-Installer /x
}
if ((Test-Path $installed) -or (Test-PathEntry)) { throw 'Uninstall left files or a PATH entry.' }
