. "$PSScriptRoot/common.ps1"

if ((& $compiler --version) -ne "blasto $version" -or $LASTEXITCODE) {
    throw 'Rebuild blasto for this version first.'
}
New-Item -ItemType Directory -Path $outDir -Force | Out-Null
& "$root/.wix/wix.exe" build "$PSScriptRoot/Blasto.wxs" -arch x64 -o $msi `
    -d "Version=$version" -d "Compiler=$compiler" -d "ProjectLicense=$root/LICENSE"
if ($LASTEXITCODE) { throw 'WiX build failed.' }
Write-Output "Built $msi ($(Get-ProductCode))"
