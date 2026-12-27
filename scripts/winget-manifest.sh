#!/usr/bin/env bash
# Write the winget manifests for a released Windows zip into dist/winget/.
# Usage: scripts/winget-manifest.sh VERSION ZIP
set -euo pipefail
version=${1:?usage: scripts/winget-manifest.sh VERSION ZIP}
zip=${2:?usage: scripts/winget-manifest.sh VERSION ZIP}
if [ ! -f "$zip" ]; then
  echo "no such archive: $zip" >&2
  exit 1
fi
sha=$(sha256sum "$zip" | cut -d' ' -f1)
out="dist/winget/Apexsur/Arara/$version"
url="https://github.com/apexsur/arara/releases/download/v$version/arara-$version-windows-x64.zip"
mkdir -p "$out"
cat > "$out/Apexsur.Arara.yaml" <<YAML
PackageIdentifier: Apexsur.Arara
PackageVersion: $version
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.10.0
YAML
cat > "$out/Apexsur.Arara.installer.yaml" <<YAML
PackageIdentifier: Apexsur.Arara
PackageVersion: $version
InstallerType: zip
NestedInstallerType: portable
NestedInstallerFiles:
  - RelativeFilePath: ara.exe
    PortableCommandAlias: ara
Installers:
  - Architecture: x64
    InstallerUrl: $url
    InstallerSha256: $sha
ManifestType: installer
ManifestVersion: 1.10.0
YAML
cat > "$out/Apexsur.Arara.locale.en-US.yaml" <<YAML
PackageIdentifier: Apexsur.Arara
PackageVersion: $version
PackageLocale: en-US
Publisher: apexsur
PackageName: Arara
License: AGPL-3.0-or-later
LicenseUrl: https://github.com/apexsur/arara/blob/main/LICENSE
ShortDescription: A fast, hardware-accelerated terminal emulator written in Rust.
Description: A fast, hardware-accelerated terminal emulator written in Rust, with its own Vulkan renderer, escape-sequence parser, font engine and image decoders.
Moniker: arara
Tags:
  - terminal
  - terminal-emulator
  - rust
PackageUrl: https://github.com/apexsur/arara
PublisherUrl: https://github.com/apexsur
ManifestType: defaultLocale
ManifestVersion: 1.10.0
YAML
echo "winget manifests in $out"
