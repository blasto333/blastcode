"""Generate a formula for blastoinc/homebrew-tap from the final release archives."""

import argparse
import hashlib
import tomllib
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("downloads", type=Path)
    dist = parser.parse_args().downloads
    root = Path(__file__).resolve().parents[2]
    package = tomllib.loads((root / "Cargo.toml").read_text())["package"]
    version = package["version"]
    repo = package["repository"]

    def platform(system, host, arch):
        archive = dist / f"blasto-{version}-{host}.tar.gz"
        checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
        return f'''  on_{system} do
    depends_on arch: :{arch}

    url "{repo}/releases/download/v{version}/{archive.name}"
    sha256 "{checksum}"
  end'''

    print(f'''class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "{repo}"
  version "{version}"
  license "MIT"

{platform("macos", "darwin-arm64", "arm64")}

{platform("linux", "linux-x64", "x86_64")}

  depends_on "rust"

  def install
    bin.install "blasto"
  end

  test do
    (testpath/"hello.blasto").write('function main(): void {{ console.log("Hello, Blasto!"); }}')
    assert_equal "Hello, Blasto!", shell_output("#{{bin}}/blasto run hello.blasto").strip
  end
end''')


if __name__ == "__main__":
    main()
