class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/45f467608db0fe22ca6dbc20968f55260b3ed858.tar.gz"
  version "0.2.1"
  sha256 "259ad80abb3b1bc2c64ec18a99b455d0678bf13bed607f1d03d1a21c56e46332"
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
