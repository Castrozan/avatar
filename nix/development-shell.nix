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
    pkgs.rustfmt
    pkgs.cmake
    pkgs.biome
    pkgs.nixfmt
  ]
  ++ blood.packages;
}
