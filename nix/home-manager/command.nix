{
  config,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.services.avatar;
  configuration = import ../configuration.nix {
    inherit pkgs lib;
    avatar = cfg;
    inherit (config.home) profileDirectory;
  };
in
{
  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.rustPackage ];
    xdg.configFile."avatar/config.json".source =
      (pkgs.formats.json { }).generate "avatar-config.json"
        configuration;
  };
}
