. "$PSScriptRoot/common.ps1"

if ((& $compiler --version) -ne "blastc $version" -or $LASTEXITCODE) {
    throw 'Rebuild blastc for this version first.'
}
New-Item -ItemType Directory -Path $outDir -Force | Out-Null
& "$root/.wix/wix.exe" build "$PSScriptRoot/Blastcode.wxs" -arch x64 -o $msi `
    -d "Version=$version" -d "Compiler=$compiler"
if ($LASTEXITCODE) { throw 'WiX build failed.' }
Write-Output "Built $msi ($(Get-ProductCode))"
