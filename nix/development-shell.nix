{ pkgs }:
let
  blood = import ./blood { inherit pkgs; };
in
pkgs.mkShell {
  env = blood.environment // {
    AVATAR_CARGO_ARGUMENTS = blood.cargoArguments;
  };
  packages = [
    pkgs.cargo
    pkgs.rustc
    pkgs.clippy
    pkgs.rustfmt
    pkgs.cargo-nextest
    pkgs.cargo-deny
    pkgs.cmake
    pkgs.ast-grep
    (import ./packages/deslop-please.nix { inherit pkgs; })
    pkgs.biome
    pkgs.shellcheck
    pkgs.nixfmt
    pkgs.statix
    pkgs.deadnix
  ]
  ++ blood.packages;
}
