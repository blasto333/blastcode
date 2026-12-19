class Blasto < Formula
  desc "Compiler and command-line tools for Blasto"
  homepage "https://github.com/blasto333/blasto"
  url "https://github.com/blasto333/blasto/archive/86efea7e811f0dfd0c25bc582e04ab9ea6b10441.tar.gz"
  version "0.1.0"
  sha256 "438c5634121e2440eebe8fc1ce409944e9cd88f9df8c0c1ffa1ba16ed45c53c5"
  license "MIT"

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
