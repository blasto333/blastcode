class Blasto < Formula
  desc "Compiler and command-line tools for Blasto"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/a417bee54e01da8d8991452b42178a8566e3ca93.tar.gz"
  version "0.1.0"
  sha256 "131517becbd20582e16604162661459d2f28b8dd2c00529dc0eb980f842d7c06"

  # The installed CLI uses rustc when building user programs.
  depends_on "rust"

  def install
    system "cargo", "install", *std_cargo_args, "--offline"
  end

  test do
    (testpath/"hello.blast").write('fn main() { print("Hello, Blasto!") }')
    assert_equal "Hello, Blasto!", shell_output("#{bin}/blasto run hello.blast").strip
  end
end
