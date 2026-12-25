{ pkgs }:
let
  version = "0.3.0";
  releases = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      hash = "sha256-WJoLxHlTASc6PVyXMjG/ntLO0JcPVZcg7rkfdX+NyEc=";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-musl";
      hash = "sha256-Vmv9exEeufRaPboSNjnncYeGJOj/gEL4wEbgCxr8pvs=";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-musl";
      hash = "sha256-4URzzHXHB9v7J3zs68M2uojeJ0Et/FNNppskUTrJhnY=";
    };
  };
  release = releases.${pkgs.stdenv.hostPlatform.system};
in
pkgs.stdenvNoCC.mkDerivation {
  pname = "deslop-please";
  inherit version;
  src = pkgs.fetchurl {
    url = "https://github.com/deterministic-machines/deslop-please/releases/download/v${version}/deslop-please-${release.target}-v${version}.tar.gz";
    inherit (release) hash;
  };
  sourceRoot = ".";
  dontConfigure = true;
  dontBuild = true;
  installPhase = ''
    install -Dm755 deslop-please "$out/bin/deslop-please"
  '';
  meta = {
    description = "Module structure linter";
    homepage = "https://github.com/deterministic-machines/deslop-please";
    license = pkgs.lib.licenses.mit;
    mainProgram = "deslop-please";
    platforms = builtins.attrNames releases;
  };
}
