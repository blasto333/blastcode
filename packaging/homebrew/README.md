# Homebrew tap

The proposed install name is `blasto333/tap/blastcode`. The formula installs `blastc` and depends on Rust for compiling applications. It supports Apple Silicon macOS and x64 Linux with glibc. The existing `brew install blast` installs unrelated software.

Generate the formula from a full set of [release archives](../release/) in the same checkout used to build them.

```sh
(cd dist/downloads && sha256sum -c SHA256SUMS)
mkdir -p dist/Formula
python3 packaging/homebrew/formula.py dist/downloads > dist/Formula/blastcode.rb
ruby -c dist/Formula/blastcode.rb
```

The generator obtains the version and GitHub release base URL from Cargo.toml. Both Unix archives are required. The CI workflow also includes this file in `package-candidates`.

Once the exact release files are publicly accessible, test in a local clone of the `blasto333/homebrew-tap` repository. Place the generated file at `Formula/blastcode.rb`. Run these checks on both architectures before merging the formula into that tap.

```sh
brew install blasto333/tap/blastcode
brew test blasto333/tap/blastcode
blastc doctor
brew uninstall blasto333/tap/blastcode
```

A fresh install requires the tap to exist. Running the generator does not create a tap or modify anyone's Homebrew installation.
