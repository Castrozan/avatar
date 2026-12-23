{ pkgs }:
let
  inherit (pkgs) lib;
  compiler = pkgs.callPackage ./compiler.nix { };
  isAvailable = lib.meta.availableOn pkgs.stdenv.hostPlatform compiler;
in
{
  packages = lib.optional isAvailable compiler;
  environment = lib.optionalAttrs isAvailable { BLOOD_CC = "${pkgs.clang}/bin/clang"; };
  cargoArguments =
    if isAvailable then
      "--workspace --features avatar-cli/blood"
    else
      "--workspace --exclude avatar-blood";
}
