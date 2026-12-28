class Arara < Formula
  desc "Hardware-accelerated terminal emulator"
  homepage "https://github.com/apexsur/arara"
  url "https://github.com/apexsur/arara.git",
      tag: "v26.12.10",
      using: :git
  version "26.12.10"
  license "AGPL-3.0-or-later"

  depends_on "rustup" => :build

  def install
    ENV["RUSTUP_HOME"] = (buildpath/".rustup").to_s
    ENV["CARGO_HOME"] = (buildpath/".cargo").to_s
    # The nightly the tag pins.
    toolchain = (buildpath/"rust-toolchain.toml").read[/^channel = "([^"]+)"/, 1]
    system "rustup", "toolchain", "install", toolchain, "--profile", "minimal"
    system "rustup", "run", toolchain, "cargo", "build", "--release", "--locked"
    unless OS.mac?
      bin.install "target/release/ara"
      (share/"doc/arara").install "THIRD_PARTY_NOTICES"
      return
    end

    app = prefix/"Arara.app"
    macos = app/"Contents/MacOS"
    resources = app/"Contents/Resources"
    macos.mkpath
    resources.mkpath
    (macos/"Arara").write (buildpath/"target/release/ara").binread
    (resources/"Arara.icns").write (buildpath/"assets/arara.icns").binread
    (resources/"THIRD_PARTY_NOTICES").write (buildpath/"THIRD_PARTY_NOTICES").read
    (app/"Contents/Info.plist").write <<~PLIST
      <?xml version="1.0" encoding="UTF-8"?>
      <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
      <plist version="1.0">
      <dict>
        <key>CFBundleExecutable</key><string>Arara</string>
        <key>CFBundleIdentifier</key><string>labs.poopterm.app</string>
        <key>CFBundleName</key><string>Arara</string>
        <key>CFBundleDisplayName</key><string>Arara</string>
        <key>CFBundlePackageType</key><string>APPL</string>
        <key>CFBundleIconFile</key><string>Arara.icns</string>
        <key>CFBundleVersion</key><string>#{version}</string>
        <key>CFBundleShortVersionString</key><string>#{version}</string>
        <key>LSMinimumSystemVersion</key><string>11.0</string>
        <key>NSHighResolutionCapable</key><true/>
      </dict>
      </plist>
    PLIST
    chmod 0755, macos/"Arara"
    bin.install "target/release/ara"
    (share/"doc/arara").install "THIRD_PARTY_NOTICES"
  end

  test do
    assert_predicate bin/"ara", :executable?
    assert_equal "arara #{version}", shell_output("#{bin}/ara --version").strip
    if OS.mac?
      assert_predicate prefix/"Arara.app/Contents/MacOS/Arara", :executable?
      assert_predicate prefix/"Arara.app/Contents/Resources/Arara.icns", :exist?
    end
  end

  def caveats
    return unless OS.mac?

    "To put Arara.app into ~/Applications, where it stays in the Dock and follows upgrades:\n  ara --install-app"
  end
end
