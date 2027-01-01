class Termical < Formula
  desc "Statistics and probability calculator for the terminal"
  homepage "https://github.com/morrisonkuhlsen/termical"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.5.0/termical-aarch64-apple-darwin.tar.gz"
      sha256 "38df1696f26d296753b8295ad547806c419ff500cc719c4c609e308d57a3497a"
    end
    on_intel do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.5.0/termical-x86_64-apple-darwin.tar.gz"
      sha256 "c5d78a75a7d248a0d2733c10ba32ed4a2f82c8808d31c9eb42331f23976a2799"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.5.0/termical-aarch64-unknown-linux-musl.tar.gz"
      sha256 "e3a95fea5a2bfce02e410d76d6ff20116729b5e3ae4262a87f906fdf9957de74"
    end
    on_intel do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.5.0/termical-x86_64-unknown-linux-musl.tar.gz"
      sha256 "1a01695ce4517afbb2bc1eee06250656bf0198482135f326706a1e14cd550d67"
    end
  end

  def install
    bin.install "termical"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/termical --version")
    assert_equal "2598960", shell_output("#{bin}/termical --lang en 'C(52,5)'").strip
  end
end
