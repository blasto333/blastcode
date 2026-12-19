# Windows x64 installer

The WiX package installs `blastc.exe` under Program Files for all users and adds its directory to the machine PATH. Open a fresh terminal after installing. The compiler currently needs a compatible Rust toolchain, MSVC build tools and the Windows SDK to build native applications. The MSI leaves those dependencies alone.

## Test locally

Use 64-bit PowerShell 7 on Windows x64 with a .NET SDK, Rust 1.88 and the MSVC linker. Run from the repository root.

```powershell
cargo build --release --locked
dotnet tool install wix --version 5.0.2 --tool-path .wix
./packaging/windows/build.ps1
```

The version comes from Cargo. Version 0.1.0 produces `target/windows/Blastcode-0.1.0-x64.msi`. Run `./packaging/windows/smoke.ps1` **only on a disposable, elevated Windows runner**. It installs this MSI, checks the machine PATH and version, repairs the installation, runs the hello example and uninstalls it. CI stages unsigned test installers separately from release downloads.

## Release and WinGet

1. Sign and timestamp the release executable using the project's trusted Authenticode identity. Rebuild the MSI with the signed executable. Sign and timestamp the resulting MSI with the same certificate.
2. On an isolated Windows release machine with WinGet and elevation, run the following with the actual release certificate thumbprint and approved license identifier.

   ```powershell
   ./packaging/windows/winget.ps1 -SignerThumbprint $thumbprint -License $license
   ```

   This checks both signatures, performs an administrative extraction, checks the installed payload version, reads the MSI product code, hashes the final MSI and runs `winget validate` against three manifest files in `target/windows/winget/<version>/`. Only continue after validation succeeds.
3. Test a clean install, upgrade from the prior version, repair and uninstall on Windows. Keep the WiX upgrade code stable. Verify that unrelated PATH entries survive and that project files stay intact.
4. After release approval, attach the exact signed MSI to the GitHub release tagged `v<version>`. Check the public URL and SHA-256 before submitting the manifests to `microsoft/winget-pkgs` under `manifests/b/Blasto333/Blastcode/<version>/`. The proposed package ID is subject to registry review.

These scripts do not issue certificates, publish releases or submit WinGet packages. Installing through WinGet depends on a signed public release and a successful submission.
