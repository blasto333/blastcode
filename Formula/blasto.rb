class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/9a8425f0e24abbc1bd0a492d08f44a4412342381.tar.gz"
  version "0.2.0"
  sha256 "08862de4231329e2b10cd73c64438eb24237c5fb770ae699f012176bf7712673"
  license "MIT"

  # The installed CLI uses rustc when building user programs.
  depends_on "rust"

  def install
    system "cargo", "install", *std_cargo_args, "--offline"
  end

  test do
    (testpath/"hello.blasto").write('fn main() { print("Hello, Blasto!") }')
    assert_equal "Hello, Blasto!", shell_output("#{bin}/blasto run hello.blasto").strip
  end
end
