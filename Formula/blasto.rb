class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blastoinc/blasto"
  url "https://github.com/blastoinc/blasto/archive/b87a8276810dfbefe4592cbdbf11663b967f7846.tar.gz"
  version "0.7.0"
  sha256 "389488cef23e2ab6dbdd81fb76b9926f12954b9a773e8615775b97ee6d80b622"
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
