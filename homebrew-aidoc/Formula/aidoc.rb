class Aidoc < Formula
  desc "Read-only elevated diagnostic summarizer for development environments"
  homepage "https://github.com/aidoc/aidoc"
  version "0.1.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/aidoc/aidoc/releases/download/v#{version}/aidoc-v#{version}-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_AARCH64_APPLE_DARWIN_SHA256"
    else
      url "https://github.com/aidoc/aidoc/releases/download/v#{version}/aidoc-v#{version}-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_X86_64_APPLE_DARWIN_SHA256"
    end
  end

  on_linux do
    url "https://github.com/aidoc/aidoc/releases/download/v#{version}/aidoc-v#{version}-x86_64-unknown-linux-gnu.tar.gz"
    sha256 "REPLACE_WITH_X86_64_UNKNOWN_LINUX_GNU_SHA256"
  end

  def install
    bin.install "aidoc"
  end

  test do
    assert_match "aidoc explain", shell_output("#{bin}/aidoc explain")
  end
end
