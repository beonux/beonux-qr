# SPDX-FileCopyrightText: 2027 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# For a tap. scripts/release.sh writes the checksum of a release into its own copy of this file.
class Qrc < Formula
  desc "Write a text as a QR code: PNG, SVG, PDF, EPS or on the terminal"
  homepage "https://github.com/beonux/beonux-qr"
  url "https://github.com/beonux/beonux-qr/releases/download/v0.0.10/qrc-0.0.10.tar.gz"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"
  license any_of: ["MIT", "Apache-2.0"]

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
    man1.install "man/qrc.1"
    bash_completion.install "completions/qrc.bash" => "qrc"
    fish_completion.install "completions/qrc.fish"
    zsh_completion.install "completions/_qrc"
  end

  test do
    assert_match "<svg", pipe_output("#{bin}/qrc --format svg", "https://example.com", 0)
  end
end
