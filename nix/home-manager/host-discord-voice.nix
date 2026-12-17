{
  config,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.services.avatar;
  avatar = import ../package.nix { inherit pkgs lib config; };
in
{
  config = lib.mkIf (cfg.enable && cfg.role == "host" && cfg.discordVoice.enable) {
    systemd.user.services.avatar-discord-voice = {
      Unit = {
        Description = "Avatar Discord voice bridge, started by a call and gone when it ends";
        X-SwitchMethod = "keep-old";
      };
      Service = {
        ExecStart = "${avatar}/bin/avatar discord-voice serve";
      };
    };
  };
}
