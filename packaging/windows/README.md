# Windows x64 installer

[Download the signed 0.3.0 MSI](https://github.com/blasto333/blasto/releases/download/v0.3.0/Blasto-0.3.0-x64.msi) or [the ZIP with the signed compiler](https://github.com/blasto333/blasto/releases/download/v0.3.0/blasto-0.3.0-win32-x64.zip). Compare the download with [SHA256SUMS](https://github.com/blasto333/blasto/releases/download/v0.3.0/SHA256SUMS).

[Track WinGet review for `Blasto333.Blasto`](https://github.com/microsoft/winget-pkgs/pull/511276). Until Microsoft lists it, use the MSI above. To check availability, open PowerShell and run `winget show --id Blasto333.Blasto --exact --source winget`.

The WiX package installs `blasto.exe` under Program Files for all users and adds its directory to the machine PATH. Open a fresh terminal after installing. The compiler currently needs a compatible Rust toolchain, MSVC build tools and the Windows SDK to build native applications. The MSI leaves those dependencies alone.

For Windows-only publication use the [`windows` channel](../release/README.md) on reviewed `main`. Selecting **Publish** as the owner authorizes the public signed MSI, signed compiler ZIP, checksums and version tag. Check the publisher's certificate details before starting. WinGet submission is a separate step.

## Test locally

Use 64-bit PowerShell 7 on Windows x64 with a .NET SDK, Rust 1.88 and the MSVC linker. Run from the repository root.

```powershell
cargo build --release --locked
dotnet tool install wix --version 5.0.2 --tool-path .wix
./packaging/windows/build.ps1
```

The version comes from Cargo. Version 0.3.0 produces `target/windows/Blasto-0.3.0-x64.msi`. Run `./packaging/windows/smoke.ps1` **only on a disposable, elevated Windows runner**. It installs this MSI, checks the machine PATH and version, repairs the installation, runs the hello example and uninstalls it. CI stages unsigned test installers separately from release downloads.

## Release and WinGet

The [WinGet community repository](https://github.com/microsoft/winget-pkgs/blob/master/doc/Policies.md) accepts unattended MSI installers. Microsoft checks installer integrity, URL reputation, security scans and installation behavior. Use [individual Azure signing](SIGNING.md) for the public Windows release. Blasto requires a signed MSI and a signed compiler for WinGet. Unsigned installations are for testing only. Publication and submission are separate manual steps.

Use an isolated Windows x64 machine with elevation, PowerShell 7, Cargo, and a WinGet client supporting schema 1.10.0. Use the exact MSI approved for the GitHub release. Rebuilding changes its hash and product code. Obtain the expected SHA-256 independently from the approved release record. Computing the expected hash from the candidate file itself provides no integrity check.

### Generate the three manifests

For a signed release, sign and timestamp the executable before building the MSI. Sign and timestamp the MSI with the same trusted certificate. Set `$path` to the final MSI path, `$sha` to the approved SHA-256 and `$thumbprint` to the release certificate thumbprint.

```powershell
./packaging/windows/winget.ps1 -MsiPath $path -ExpectedSha256 $sha -SignerThumbprint $thumbprint
```

The script verifies the pinned digest before administrative extraction, checks the embedded compiler's version, reads the MSI product code and generates manifests under `target/windows/winget/<version>/`. Omit `-MsiPath` to use the MSI from the local build directory. On CI hosts without WinGet, `-GenerateOnly` skips only the final WinGet validation. Validate the output on Windows before submission.

### Test and submit

1. Confirm that the tag's MIT license and the exact MSI at `https://github.com/blasto333/blasto/releases/download/v0.2.0/Blasto-0.2.0-x64.msi` are publicly accessible and the downloaded SHA-256 matches the manifest.
2. In a disposable Windows environment, follow the [first-time contributor checklist](https://github.com/microsoft/winget-pkgs/blob/master/doc/FirstContribution.md). Enable local manifests in an elevated shell if needed.

   ```powershell
   winget settings --enable LocalManifestFiles
   $dir = './target/windows/winget/0.2.0'
   winget validate --manifest $dir
   winget install --manifest $dir
   ```

3. Check `blasto run examples/hello.blasto` from a new shell in the repository root, then test repair and uninstall. Verify that unrelated PATH entries and project files stay intact. Keep the WiX upgrade code stable and test upgrades once a prior version exists.
4. Check for existing submissions, then submit just the three manifest files under `manifests/b/Blasto333/Blasto/0.2.0/` in one pull request to `microsoft/winget-pkgs`. Monitor validation and follow any contributor agreement instructions personally. The proposed ID `Blasto333.Blasto` remains subject to registry review.
