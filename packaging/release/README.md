# Release Blasto

Open [Actions → Release Blasto](https://github.com/blastoinc/blasto/actions/workflows/release.yml) and choose **Run workflow** on `main`. Enter the exact numeric version in [Cargo.toml](../../Cargo.toml), select a channel or `all`, and leave **Publish** unchecked to rehearse. Review the job summaries and the commit SHA. To publish, run it again on that same revision with **Publish** checked.

The workflow is manual. Pushing code to GitHub does not publish to package registries. A rehearsal checks builds and registry state without publishing any versions, tags or pull requests. It cannot prove that external credentials will work. The owner’s WinGet run validates the existing public MSI on a disposable runner. The owner’s decision to sign or publish Windows files happens when starting the workflow.

## Sign all three platforms

Select **sign** with `all`, `github` or `npm` to sign the Mac compiler with Developer ID, the Linux archive and compiler with GPG and the Windows files with Azure. With `windows`, it signs Windows alone. Release builds for `all`, `github`, `npm` and `windows` require **sign**, including a rehearsal. If a credential is missing, the run fails and names it. Follow the [setup and distribution guide](../../docs/CODE_SIGNING.md) first.

Pull request and CI builds never need signing secrets. A version tag fails closed and does not create an unsigned draft.

## Check Spec in the next release

The preview after 0.5.0 includes `blasto spec check` in the standard CLI. Test each package from the repository root with `blasto spec check spec/room.blastospec`. Expect `valid` and two examples. Use a mounted file for Docker. The npm launcher requires Node.js. The native checker works with an empty PATH. Verify each installed build before changing its version or availability on the website.

## Release checklist for 0.8.0

Blasto 0.8.0 uses TypeScript-style syntax. Before publishing, check the [Cargo](../crates/README.md) and [npm](../npm/README.md) guides in the release archives. Run their examples with the packaged compiler and Rust 1.88 or newer. The 0.4.0 compiler cannot run these examples.

1. Use a fresh version for each release. Check that `Cargo.toml` and `Cargo.lock` both match the requested version. Rehearse `all` from the reviewed commit on `main`.
2. For a staged release, publish `github` first to include Linux, macOS and signed Windows downloads. Verify the four downloads against `SHA256SUMS`. Choosing `windows` alone uses the same tag and leaves out Linux and macOS.
3. Publish `crates`, `npm`, `docker` and `homebrew` from the same commit. Check each registry independently. The Homebrew change reaches users after the tap PR merges. If GitHub denies the workflow permission to open a PR, check the branch in the job summary. Confirm the reviewed source commit, version and digest, then open the PR manually with only `Formula/blasto.rb` changed.
4. Run `winget` against the public signed installer. The first WinGet submission was closed without a merge on December 22. Confirm which version the catalog lists before announcing availability. Until then, keep the signed MSI as the Windows download.
5. Update installation instructions for verified channels after publication. The website repository handles deployment separately.

## Check the Windows installation

After the GitHub release, verify the signed `Blasto-0.8.0-x64.msi` against the published `SHA256SUMS`. Check the catalog with `winget show --id BlastoInc.Blasto --exact --source winget`.

**Only after the catalog lists 0.8.0**, test installation in PowerShell on a clean Windows x64 machine.

```powershell
winget install --id BlastoInc.Blasto --exact --source winget --version 0.8.0
```

Open a new terminal and compare `blasto --version` with the catalog version.

## One-time setup and release behavior

| Channel | Setup | What a publish run does |
| --- | --- | --- |
| `crates` | Prefer [crates.io trusted publishing](https://crates.io/docs/trusted-publishing) for `blastoinc/blasto` and `release.yml` with no environment. A configured `CARGO_REGISTRY_TOKEN` takes precedence. | Runs tests, checks the Cargo package and dry run, publishes an unused version and tests a clean install. |
| `docker` | Store a write-enabled `DOCKERHUB_TOKEN` for `blasto333` and keep the repository public. | Tests both Linux architectures, publishes versioned images and an index tagged with the version and `latest`, then verifies anonymous access. Existing versions leave tags unchanged. |
| `npm` | Configure [npm trusted publishing](../npm/README.md#configure-trusted-publishing) for `release.yml`. | Validates the standalone archive, tests the launcher and publishes a new version with provenance. Its bundled compilers come from the native build. Publishing requires **sign**, so the Mac and Windows compilers are the signed ones. |
| `homebrew` | Uses the built-in Actions token. | Pins and checks the source archive, tests the formula on macOS and opens or reuses a PR. [The project tap](../homebrew/) updates only after review and merge. Homebrew Core has its own review process. |
| `windows` | Requires the same signing environment as `github`. | Test, sign and publish only the x64 MSI, Windows ZIP and checksums on GitHub. This uses the version tag. A release build requires **sign**. Submit separately to WinGet. Other channels stay unchanged. |
| `github` | Configure [Mac, Linux and Windows signing](../../docs/CODE_SIGNING.md) and the protected environments. | Builds native archives, signs and tests the Windows EXE and MSI, substitutes the signed Windows ZIP, verifies checksums and creates a public versioned GitHub release. A release build requires **sign**, which adds the notarized Mac compiler and the GPG signatures. |
| `winget` | Configure the [WinGet fork and submission token](../windows/WINGET.md). | Tests the signed public MSI, checks for existing submissions and opens one PR for Microsoft to review. It cannot approve the submission or accept a contributor agreement. |

Store credentials in [GitHub Actions secrets](https://github.com/blastoinc/blasto/settings/secrets/actions). The protected signing environment owns its Azure settings. Revoke temporary tokens when no longer needed. Use the caller filename `release.yml` for trusted publishing through the combined workflow. Running the standalone Cargo workflow via its own dispatch requires separate trust for `crates.yml` or a Cargo token.

## Recovering from a partial release

Channels run independently. A failed channel does not roll back a version published elsewhere. Inspect the summary for successful uploads, existing versions, skipped jobs and any account setup still needed. Fix the failed prerequisite and rerun that channel. Check public versions and hashes before retrying interrupted uploads. Treat published versions as immutable. Use a new version for changes to released code.

For Homebrew, follow the PR link in the job summary. If GitHub blocks automatic PR creation, the job fails and provides a comparison link. Use it to open a PR if none exists. Verify the formula change, approve any pending PR workflow runs and wait for checks and approvals before merging into `main`. Until then, the new tap version remains unpublished.

Choose `windows` only when this version's GitHub release should contain Windows downloads alone. The workflow preserves existing releases, so `github` or `all` will not add Mac or Linux downloads to a Windows-only release later.

With `all`, WinGet follows the GitHub release. With `winget` alone, the signed download and checksum must already be public. An existing public GitHub release is preserved. A conflicting tag or draft needs review before publication. The combined GitHub job builds the selected commit directly, so no tag needs to be created in advance. The standalone signing workflow continues to require an existing tag.

## Native packages

Use a clean checkout, Python 3.11+, Rust 1.88 and a C11 compiler for the PHP parser. Fetch the locked dependencies once per fresh Cargo cache, without release credentials. The compiler then builds offline. The parser ships inside the CLI so users can import PHP without installing PHP or downloading crates.

Run these commands from the repository root on an x64 Linux host with glibc. Use a fresh output directory.

```sh
cargo fetch --locked
cargo build --release --locked --offline
python3 packaging/release/package.py stage linux-x64 target/release/blasto dist
python3 packaging/release/package.py bundle dist
(cd dist/downloads && sha256sum -c SHA256SUMS)
tar xzf dist/downloads/*-linux-x64.tar.gz -C dist
dist/blasto doctor
dist/blasto run examples/hello.blasto
```

The host label identifies the machine **running the compiler**. Use the matching native build for each host. Existing archives in the output directory block a new bundle. The archive includes the compiler CLI. To compile applications, users also need a compatible Rust toolchain and linker.

| CI runner | Staging path | Archive |
| --- | --- | --- |
| Ubuntu 22.04 x64 | `dist/linux-x64/blasto` | `blasto-<version>-linux-x64.tar.gz` |
| macOS 15 Apple Silicon | `dist/darwin-arm64/blasto` | `blasto-<version>-darwin-arm64.tar.gz` |
| Windows Server 2022 x64 | `dist/win32-x64/blasto.exe` | `blasto-<version>-win32-x64.zip` |

## Release review

The [build workflow](../../.github/workflows/build.yml) checks the CLI and a local npm installation on each host. It merges the three staging directories and runs `bundle --complete`. The `downloads` artifact holds native archives and SHA-256 checksums. The `package-candidates` artifact holds the [Homebrew formula](../homebrew/) and [npm tarballs](../npm/). The unscoped standalone npm package under `standalone/` bundles all three compilers. The alternative split packages are in `npm/`. Choose one format for a release. The unsigned [Windows installer](../windows/) is a separate test artifact.

Only a push of a tag matching `v<version>` from Cargo.toml can create a draft GitHub Release. Manual runs, branches and pull requests only produce CI artifacts. Use Release Blasto for publication. The build workflow never submits WinGet manifests or makes a release public.

Review platform test results and provenance before publishing. The basic build produces unsigned archives. A build with **sign** selected produces `signed-downloads` instead of `downloads`. Publishing GitHub files requires **sign**, which replaces the Windows ZIP with a signed build and adds the Mac and Linux signatures. If adding signatures or otherwise changing files, stage the final files again and regenerate every archive, checksum, package and formula before release. Verify installers and the final asset URLs before distributing the package-manager metadata.

## Publish to crates.io

The crate includes the compiler, language guide, CLI tests, examples, lockfile, README and MIT license. Confirm the Cargo version is unused on crates.io. Run these checks from a clean release checkout.

```sh
cargo fetch --locked
cargo test --locked --offline
cargo package --locked --offline
cargo publish --locked --dry-run
```

For the first release, sign in to crates.io and verify an email address. Use a short-lived token with permission to publish new crates. Store it as the GitHub Actions repository secret `CARGO_REGISTRY_TOKEN`. For an existing crate, restrict the token to publishing updates to `blasto`. Select `crates` and check **Publish** in the release workflow. The publishing job receives the credential only after verification. Remove the temporary secret and revoke the token after the release.

The release workflow builds the crate and performs a publish dry run before authentication. The publishing job checks the package checksum against that verified archive before obtaining a token. Cargo skips the duplicate build only for the matching upload. The public install check runs in a later step without the registry token.

Alternatively, use `cargo login` on your own machine and run `cargo publish --locked` from the tested source checkout. Choose one route per release. After crates.io accepts 0.8.0, verify the exact version in a clean environment using `cargo install --locked blasto --version '=0.8.0'`, then run `blasto doctor`. Prefer crates.io trusted publishing for later releases.
