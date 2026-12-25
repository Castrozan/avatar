{ pkgs, crane }:
let
  craneLib = crane.mkLib pkgs;
  inherit (pkgs) lib;
  crateFixtureData = path: _type: builtins.match ".*/crates/.*\\.(json|log)$" path != null;
  cratePageScript = path: _type: builtins.match ".*/crates/.*\\.js$" path != null;
  bloodSource = path: _type: builtins.match ".*/crates/.*\\.blood$" path != null;
  fakeProgramLauncher = path: _type: builtins.match ".*/testing/.*\\.sh$" path != null;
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
      || fakeProgramLauncher path type
      || embeddedAsset path type
      || craneLib.filterCargoSources path type;
    name = "source";
  };
  blood = import ./blood { inherit pkgs; };
  commonArguments = blood.environment // {
    inherit src;
    strictDeps = true;
    nativeBuildInputs = [ pkgs.cmake ] ++ blood.packages;
    cargoExtraArgs = "--locked ${blood.cargoArguments}";
    dontUseCmakeConfigure = true;
    LIBOPUS_NO_PKG = "1";
  };
  cargoArtifacts = craneLib.buildDepsOnly commonArguments;
  checkArguments = commonArguments // {
    CARGO_PROFILE = "dev";
  };
  checkWithArtifacts = checkArguments // {
    cargoArtifacts = craneLib.buildDepsOnly checkArguments;
  };
in
{
  package = craneLib.buildPackage (
    commonArguments
    // {
      inherit cargoArtifacts;
      doCheck = false;
    }
  );
  checks = {
    rust-format = craneLib.cargoFmt { inherit src; };
    rust-clippy = craneLib.cargoClippy (
      checkWithArtifacts // { cargoClippyExtraArgs = "--all-targets -- -D warnings"; }
    );
    rust-tests = craneLib.cargoNextest checkWithArtifacts;
    rust-deny = craneLib.cargoDeny { inherit src; };
  };
}
