{ pkgs, crane }:
let
  craneLib = crane.mkLib pkgs;
  inherit (pkgs) lib;
  crateFixtureData = path: _type: builtins.match ".*/crates/.*\\.json$" path != null;
  cratePageScript = path: _type: builtins.match ".*/crates/.*\\.js$" path != null;
  bloodSource = path: _type: builtins.match ".*/crates/.*\\.blood$" path != null;
  embeddedAsset =
    path: _type:
    builtins.match ".*/(runtime/(renderer|scripts/conversation/remote_seat/page|scripts/wake/page|cast|assets)/[^/]+|skills/avatar/avatars/jarvis\\.jpeg)$" path
    != null;
  src = lib.cleanSourceWith {
    src = ../.;
    filter =
      path: type:
      crateFixtureData path type
      || cratePageScript path type
      || bloodSource path type
      || embeddedAsset path type
      || craneLib.filterCargoSources path type;
    name = "source";
  };
  blood = import ./blood { inherit pkgs; };
  commonArguments = blood.environment // {
    inherit src;
    strictDeps = true;
    nativeBuildInputs = [ pkgs.pkg-config ] ++ blood.packages;
    buildInputs = [
      pkgs.libopus
      pkgs.sqlite
    ];
    cargoExtraArgs = "--locked ${blood.cargoArguments}";
    LIBSQLITE3_SYS_USE_PKG_CONFIG = "1";
  };
  cargoArtifacts = craneLib.buildDepsOnly (
    commonArguments
    // {
      buildPhaseCargoCommand = "cargoWithProfile build ${commonArguments.cargoExtraArgs}";
      doCheck = false;
    }
  );
in
{
  package = craneLib.buildPackage (
    commonArguments
    // {
      inherit cargoArtifacts;
      doCheck = false;
    }
  );
}
