class Termical < Formula
  desc "Statistics and probability calculator for the terminal"
  homepage "https://github.com/morrisonkuhlsen/termical"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.4.0/termical-aarch64-apple-darwin.tar.gz"
      sha256 "898d430f016434c483ff35ee705d9f606bd179331261a8807d0d89211a96b43a"
    end
    on_intel do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.4.0/termical-x86_64-apple-darwin.tar.gz"
      sha256 "a11aacee69782921be44eb9744376a283d8db10d7f97809ae6d29f7fcbe92ad1"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.4.0/termical-aarch64-unknown-linux-musl.tar.gz"
      sha256 "4ad14d1eafc9c3c0c55d3f4cdcd4c91e4eff90e3566c820f6b5c49dbc71a5688"
    end
    on_intel do
      url "https://github.com/morrisonkuhlsen/termical/releases/download/v0.4.0/termical-x86_64-unknown-linux-musl.tar.gz"
      sha256 "f825e61dc5e2050800689d31a68b0e3875d74c82658619e4db979fb71d9e6177"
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
