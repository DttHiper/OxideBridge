class Oxidebridge < Formula
  desc "Zero-dependency bidirectional C++ <-> Rust transpiler, verifier, and studio"
  homepage "https://github.com/dtthiper/OxideBridge"
  url "https://github.com/dtthiper/OxideBridge/archive/refs/tags/v1.4.4.tar.gz"
  version "1.4.4"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(bin: "oxide-bridge")
  end

  test do
    (testpath/"hello.cpp").write <<~CPP
      int add(int a, int b) {
          return a + b;
      }
    CPP
    output = shell_output("#{bin}/oxide-bridge transpile #{testpath}/hello.cpp --from cpp --to rust")
    assert_match "fn add", output
  end
end
