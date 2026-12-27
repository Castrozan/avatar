{ pkgs }:
let
  blood = import ./blood { inherit pkgs; };
in
pkgs.mkShell {
  env = blood.environment // {
    LIBSQLITE3_SYS_USE_PKG_CONFIG = "1";
  };
  packages = [
    pkgs.cargo
    pkgs.rustc
    pkgs.rustfmt
    pkgs.pkg-config
    pkgs.libopus
    pkgs.sqlite
    pkgs.biome
    pkgs.nixfmt
  ]
  ++ blood.packages;
}
