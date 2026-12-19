class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/9bcdd0aa925b945f7cd422d6e1d65e38a65f112a.tar.gz"
  version "0.4.0"
  sha256 "6c8cade9231e3cf6fd400e2be65cb197ea546e936c0c2fbe67c0067edc95a11e"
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
