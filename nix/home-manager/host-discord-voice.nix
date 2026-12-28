{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.avatar;
  avatar = cfg.rustPackage;
in
{
  config = lib.mkIf (cfg.enable && pkgs.stdenv.hostPlatform.isLinux && cfg.discordVoice.enable) {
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
