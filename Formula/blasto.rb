class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blastoinc/blasto"
  url "https://github.com/blastoinc/blasto/archive/1f2e923b716bf1e7b292d1c773d45b82de4d2293.tar.gz"
  version "0.6.0"
  sha256 "5f05767169e2b4692d065bd70b57243ee9f9306c3678089b6dc5fce7639b4ecc"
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
