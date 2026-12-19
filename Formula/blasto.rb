class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/cc517df5b41c0d1bf07748a0818bd0dddb544445.tar.gz"
  version "0.2.0"
  sha256 "aa854995fc086661719d921f047ae71771dad31510e3ce5ad5e9ab2d6d42e74d"
  license "MIT"
  revision 1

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
