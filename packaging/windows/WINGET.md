# Submit a Blasto release to WinGet

The first WinGet submission was closed without a merge on December 22. Check `winget show --id BlastoInc.Blasto --exact --source winget` before submitting another version. The TypeScript-style examples require Blasto 0.8.0. See the [Windows guide](README.md) for signed downloads, Rust and build tools.

**Use this installation command only after 0.8.0 appears in the catalog.**

```powershell
winget install --id BlastoInc.Blasto --exact --source winget --version 0.8.0
```

## Submit a release

Run the [WinGet workflow](../../.github/workflows/winget.yml) from `main` or select WinGet in the [release workflow](../../.github/workflows/release.yml). Enter the version from `Cargo.toml` without a leading `v`. A public GitHub release must already contain the signed `Blasto-<version>-x64.msi` and its entry in `SHA256SUMS`.

## Prepare the account

1. Complete [individual signing setup](SIGNING.md). The Windows verification job checks `Get-AuthenticodeSignature` on the MSI and the installed compiler. If `AZURE_SIGNER_NAME` is set in `blasto-windows-signing`, the publisher must match that name. If it is unset, the publisher must be non-empty. Only the owner can run validation or submission on `main`. Validation verifies the existing signatures without an Azure login or a new signature. Keep `defaultLocale` capitalized in both the schema URL and manifest type. The hosted WinGet 1.11 client includes [schema 1.10.0](https://github.com/microsoft/winget-cli/tree/v1.11.510/schemas/JSON/manifests/v1.10.0). Use that version for all three files. A newer schema can produce warnings that block submission.
2. Create the [WinGet fork](https://github.com/microsoft/winget-pkgs/fork) as `blasto333/winget-pkgs` once. Source files, scripts and workflow configuration stay in this project.
3. For a real submission, add a short-lived GitHub token owned by `blasto333` as the repository Actions secret `WINGET_TOKEN`. It must allow writing Git objects and branches to the fork and opening pull requests against `microsoft/winget-pkgs`. Where supported, a classic token scoped to `public_repo` covers these operations across public repositories. Revoke it after use. Only the final Linux submission step receives it.

## Run and review

With **Publish** unchecked, a missing release is reported as pending. When public assets exist, a disposable Windows Server 2025 runner checks the MSI digest, trusted publisher, timestamp and embedded compiler signature, generates three manifests, runs `winget validate`, and installs via `winget install --manifest`. It checks the installed executable and removes the installation. The runner must have a WinGet client supporting the manifest schema. If an agreement or interactive prompt blocks unattended testing, review it personally.

The workflow checks for duplicates before Windows validation and again before writing to the fork. If the version is already in WinGet or an open pull request, it skips submission. While the first Blasto PR is open and there is no accepted version, it also defers other versions. The warning and job summary link to that PR. After Microsoft resolves it, review the outcome and rerun only the `winget` channel for the deferred version.

With **Publish** checked, a missing signed release or missing submission credentials fails the workflow. An existing fork branch named `blasto-<version>` without a detected pull request requires manual review. The workflow never overwrites that branch.

A successful submission opens a pull request containing only the three manifests under `manifests/b/BlastoInc/Blasto/<version>/`. Follow the link in the run summary to review Microsoft's checks. Complete any requested [contributor agreement](https://cla.opensource.microsoft.com/) personally. Registry availability depends on Microsoft's review and merge.

See the [manual submission checklist](README.md#test-and-submit) for local verification.
