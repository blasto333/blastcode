class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/3e915890e5abcd59be2876e6ba1c28b69d8065eb.tar.gz"
  version "0.5.0"
  sha256 "b424ac5be315045fe719aead19385901d53e9b684fac97495ebedf7ab30918cc"
  license "MIT"

  # The installed CLI uses rustc when building user programs.
  depends_on "rust"

  def install
    system "cargo", "fetch", "--locked"
    system "cargo", "install", *std_cargo_args, "--offline"
  end

  test do
    system "#{bin}/blasto", "new", "hello"
    assert_equal "Hello, Blasto!", shell_output("#{bin}/blasto run hello/src/main.blasto").strip
  end
end
