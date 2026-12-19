# Homebrew

The [source formula](../../Formula/blasto.rb) installs the `blasto` command from a pinned source archive. Homebrew checks its SHA-256, supplies Rust and builds the CLI with the project's lockfile. The installed compiler also uses Rust when building applications.

## Install from this repository

Register this repository as the tap. The explicit URL is needed because the repository is named `blasto`.

```sh
brew tap blasto333/tap https://github.com/blasto333/blasto.git
brew install blasto333/tap/blasto
brew test blasto333/tap/blasto
blasto doctor
```

For subsequent updates, run `brew update` and `brew upgrade blasto333/tap/blasto`. To remove the CLI, run `brew uninstall blasto333/tap/blasto`.

## Publish the tap

Choose Homebrew in the [release workflow](../../.github/workflows/release.yml) on `main`. A dry run pins the selected commit's GitHub source archive, checks its commit ID, computes SHA-256, then installs and tests the candidate on macOS. An existing version is skipped only if its compiler sources and archive checksum still match. Changed sources require a new version.

Publishing uses the repository's built-in Actions token to commit only `Formula/blasto.rb`. The caller must grant this job `contents: write`, and branch rules must allow the push. If `main` moves during testing, review the new commit and rerun. This updates the project tap. Homebrew Core requires a separate submission.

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
