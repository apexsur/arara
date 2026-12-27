# Arara as a Nix flake: the package, an overlay, an app, a development
# shell and the checks CI runs (`nix flake check`).
#
#   nix run github:apexsur/arara
#   nix profile install github:apexsur/arara
#   nix develop            # the pinned nightly, the display libraries, the CI tools
#
# The compiler is the dated nightly rust-toolchain.toml pins, from
# rust-overlay; moving the pin needs a rust-overlay new enough to know the
# date (`nix flake update rust-overlay`). The version is read from
# Cargo.toml and the crates from Cargo.lock, so releases change nothing here.
{
  description = "Arara, a hardware-accelerated terminal emulator";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      inherit (nixpkgs) lib;
      # Linux only: the macOS build is an app bundle with a Metal
      # renderer, packaged by the Homebrew formula.
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forEachSystem =
        f:
        lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      # The pinned nightly: rust-toolchain.toml names `nightly-YYYY-MM-DD`.
      nightly = lib.removePrefix "nightly-" (lib.importTOML ./rust-toolchain.toml).toolchain.channel;
      # The package needs rustc and cargo, and llvm-profdata for PGO.
      toolchainFor =
        pkgs: pkgs.rust-bin.nightly.${nightly}.minimal.override { extensions = [ "llvm-tools" ]; };
      # The checks and development: clippy and rustfmt too.
      fullToolchainFor =
        pkgs:
        pkgs.rust-bin.nightly.${nightly}.minimal.override {
          extensions = [
            "clippy"
            "rustfmt"
          ];
        };
      packageFor =
        pkgs:
        pkgs.callPackage ./nix/package.nix {
          toolchain = toolchainFor pkgs;
        };
      # Its name before the rename, for configurations that still use it.
      renamed = lib.warn "poopterm is now called arara";
    in
    {
      packages = forEachSystem (pkgs: rec {
        arara = packageFor pkgs;
        # The plain release build (fat LTO, no PGO or BOLT): one build
        # instead of the default's three builds and two training runs.
        arara-plain = arara.override { enablePgo = false; };
        default = arara;
        poopterm = renamed arara;
      });

      # Adds `arara` to a nixpkgs, built with the pinned nightly
      # whatever overlays that nixpkgs already has.
      overlays.default =
        final: prev:
        let
          pkgs = prev.extend rust-overlay.overlays.default;
        in
        {
          arara = packageFor pkgs;
          poopterm = renamed final.arara;
        };

      apps = forEachSystem (pkgs: rec {
        arara = {
          type = "app";
          program = lib.getExe self.packages.${pkgs.stdenv.hostPlatform.system}.arara;
          meta.description = "Run Arara";
        };
        default = arara;
      });

      devShells = forEachSystem (pkgs: {
        default = import ./nix/shell.nix {
          inherit pkgs;
          toolchain = (fullToolchainFor pkgs).override {
            extensions = [
              "rust-src"
              "rust-analyzer"
              "clippy"
              "rustfmt"
              "llvm-tools"
            ];
            targets = [
              "x86_64-unknown-freebsd"
              "aarch64-apple-darwin"
            ];
          };
          package = self.packages.${pkgs.stdenv.hostPlatform.system}.arara;
        };
      });

      checks = forEachSystem (
        pkgs:
        import ./nix/checks.nix {
          inherit pkgs;
          toolchain = fullToolchainFor pkgs;
          package = self.packages.${pkgs.stdenv.hostPlatform.system}.arara;
        }
      );

      formatter = forEachSystem (pkgs: pkgs.nixfmt);
    };
}
