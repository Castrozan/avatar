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

  crateGraph = crateGenerator.appliedCargoNix {
    name = "avatar";
    src = sourceOf [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
    ];
  };

  crateOverrides = pkgs.defaultCrateOverrides // {
    libopus_sys = _: {
      nativeBuildInputs = [ pkgs.pkg-config ];
      buildInputs = [ pkgs.libopus ];
    };
    libsqlite3-sys = _: {
      nativeBuildInputs = [ pkgs.pkg-config ];
      buildInputs = [ pkgs.sqlite ];
      LIBSQLITE3_SYS_USE_PKG_CONFIG = "1";
    };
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
in
{
  package = crateGraph.workspaceMembers.avatar-cli.build.override {
    inherit crateOverrides;
    features = blood.features;
  };
}
