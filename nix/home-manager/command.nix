{
  config,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.services.avatar;
  avatar = import ../package.nix { inherit pkgs lib config; };
  configuration = import ../configuration.nix {
    inherit pkgs lib;
    avatar = cfg;
  };
in
{
  config = lib.mkIf cfg.enable {
    home.packages = [ avatar ];
    xdg.configFile."avatar/config.json".source =
      (pkgs.formats.json { }).generate "avatar-config.json"
        configuration;
  };
}
