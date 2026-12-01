{
  description = "Advent of Code solutions";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    { nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            rust-analyzer
            just
            prek
            cargo-codspeed
          ];
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
          shellHook = ''
            # Current event: this year in December, last year otherwise.
            if [ "$(date -u +%m)" = 12 ]; then
              export AOC_YEAR=$(date -u +%Y)
            else
              export AOC_YEAR=$(( $(date -u +%Y) - 1 ))
            fi
            prek install --allow-missing-config >/dev/null
          '';
        };
      }
    );
}
