# Homebrew

The [source formula](../../Formula/blasto.rb) installs the `blasto` command from a pinned source archive. Homebrew checks its SHA-256, supplies Rust and builds the CLI with the project's lockfile. The installed compiler also uses Rust when building applications.

## Install from this repository

Register this repository as the tap. The explicit URL is needed because the repository is named `blasto`.

```sh
brew tap blasto333/tap https://github.com/blasto333/blasto.git
brew install blasto333/tap/blasto
brew test blasto333/tap/blasto
blasto --version
blasto doctor
```

Check the installed version against the [formula on main](https://github.com/blasto333/blasto/blob/main/Formula/blasto.rb). For subsequent updates, run `brew update` and `brew upgrade blasto333/tap/blasto`. To remove the CLI, run `brew uninstall blasto333/tap/blasto`.

## Using Windows x64?

[Download the signed 0.4.0 MSI](https://github.com/blasto333/blasto/releases/download/v0.4.0/Blasto-0.4.0-x64.msi) and follow the [Windows guide](../windows/README.md). [WinGet review is pending](https://github.com/microsoft/winget-pkgs/pull/511276). **After Blasto appears in the catalog**, you can use PowerShell instead.

```powershell
winget install --id Blasto333.Blasto --exact --source winget
```

## Publish the tap

For a new release with Rust dependencies, the formula generator adds `cargo fetch --locked` before the offline install. The build uses the system C compiler for the PHP parser. Users can import PHP offline once Blasto is installed.

Choose Homebrew in the [release workflow](../../.github/workflows/release.yml) on `main`. A dry run pins the selected commit's GitHub source archive, checks its commit ID, computes SHA-256, then installs and tests the candidate on macOS. An existing version is skipped only if its compiler sources and archive checksum still match. Changed sources require a new version.

With **Publish** checked, the workflow reproduces the tested formula and verifies its digest. The built-in Actions token pushes only `Formula/blasto.rb` to `homebrew/v<version>-<short SHA>` and requests a pull request into `main`. A rerun reuses a matching branch and open PR. A conflicting branch stops the job without overwriting it. If `main` moves, review the new commit and rerun from that revision.

If GitHub blocks automatic PR creation, the job fails with a comparison link in its summary. Check for an existing PR first, then use that link to open one if needed. No extra token or repository permission change is required.

**The tap updates when the PR merges.** Check that the automation changed only `Formula/blasto.rb` and that its version, source commit and checksum match the tested candidate. Review any later installation guide and website updates separately in the same PR. Approve any pending PR workflow runs after review. Wait for required checks and approvals, then merge into `main`. The workflow never merges for you. Homebrew Core requires a separate submission.

## Try a pull request before merge

From the root of a Git checkout on the pull request branch, use a separate local tap. Homebrew clones the checked-out commit. The formula still builds the pinned source archive. Start without another installation of Blasto.

```sh
brew tap blasto333/preview "$PWD"
brew install blasto333/preview/blasto
brew test blasto333/preview/blasto
blasto doctor
```

When switching to the main tap, run `brew uninstall blasto333/preview/blasto` and `brew untap blasto333/preview` first.

## Future binary distribution

Release maintainers can generate an alternative formula from the final Apple Silicon and Linux x64 [release archives](../release/). From the matching release checkout, run the following commands.

```sh
(cd dist/downloads && shasum -a 256 -c SHA256SUMS)
mkdir -p dist/Formula
python3 packaging/homebrew/formula.py dist/downloads > dist/Formula/blasto.rb
ruby -c dist/Formula/blasto.rb
```

The CI workflow also includes this file in `package-candidates`. Keep the source formula until the exact release archives are public and the binary formula has passed installation and `brew test` on both platforms.
