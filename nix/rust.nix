{ pkgs }:
let
  inherit (pkgs) lib;
  root = ../.;
  blood = import ./blood { inherit pkgs; };
  crateGenerator = pkgs.callPackage "${pkgs.crate2nix.src}/tools.nix" { };

  sourceOf =
    directories:
    lib.fileset.toSource {
      inherit root;
      fileset = lib.fileset.unions directories;
    };

  generatedCrateGraph =
    (crateGenerator.generatedCargoNix {
      name = "avatar";
      src = sourceOf [
        ../Cargo.toml
        ../Cargo.lock
        ../crates
      ];
    }).overrideAttrs
      {
        buildInputs = [
          pkgs.cargo
          pkgs.crate2nix
          pkgs.jq
        ];
      };

  crateGraph = pkgs.callPackage generatedCrateGraph { };

  codegenUnitsPerWorkspaceCrate = 16;

  splitAcrossCores =
    name: _: crate:
    { codegenUnits = codegenUnitsPerWorkspaceCrate; } // (workspaceOverrides.${name} or (_: { })) crate;

  externalOverrides = {
    libopus_sys = _: {
      nativeBuildInputs = [ pkgs.pkg-config ];
      buildInputs = [ pkgs.libopus ];
    };
    libsqlite3-sys = _: {
      nativeBuildInputs = [ pkgs.pkg-config ];
      buildInputs = [ pkgs.sqlite ];
      LIBSQLITE3_SYS_USE_PKG_CONFIG = "1";
    };
  };

  workspaceOverrides = {
    avatar-assets = _: {
      src = sourceOf [
        ../crates/libraries/avatar-assets
        ../runtime
        ../skills/avatar/avatars
      ];
      workspace_member = "crates/libraries/avatar-assets";
    };
    avatar-blood = _: blood.environment // { nativeBuildInputs = blood.packages; };
    avatar-cli = _: { extraRustcOpts = [ "-C opt-level=1" ]; };
  };

  crateOverrides =
    pkgs.defaultCrateOverrides
    // externalOverrides
    // lib.mapAttrs splitAcrossCores crateGraph.workspaceMembers;

  package = crateGraph.workspaceMembers.avatar-cli.build.override {
    inherit crateOverrides;
    features = blood.features;
  };
in
{
  package = package.overrideAttrs (previous: {
    passthru = (previous.passthru or { }) // {
      rebuildInputs = [
        pkgs.crate2nix.src
        generatedCrateGraph
        generatedCrateGraph.inputDerivation
        package.inputDerivation
      ];
    };
  });
}
