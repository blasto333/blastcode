class Blasto < Formula
  desc "Blasto compiler for native code and WebAssembly"
  homepage "https://github.com/blastoinc/blasto"
  url "https://github.com/blastoinc/blasto/archive/02c505fad3b627669304f93f7d627c300518bc0b.tar.gz"
  version "0.8.0"
  sha256 "198531ba374106478dc824238dd1751e57865cd8bcc9f990b2798b3fa8e248e8"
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
