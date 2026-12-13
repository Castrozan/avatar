{
  config,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.services.avatar;
  programs = import ../programs.nix {
    inherit pkgs lib;
    avatar = cfg;
  };
in
{
  config = lib.mkIf (cfg.enable && cfg.role == "host" && cfg.discordVoice.enable) {
    home.packages = [ programs.discordVoice ];
    systemd.user.services.avatar-discord-voice = {
      Unit = {
        Description = "Avatar Discord voice bridge, started by a call and gone when it ends";
        X-SwitchMethod = "keep-old";
      };
      Service = {
        ExecStart = "${programs.avatarExecutable} discord-voice serve";
        Environment = [
          "AVATAR_DISCORD_BOT_TOKEN_FILE=${cfg.discordVoice.botTokenFile}"
          "AVATAR_DISCORD_LISTENER_USER_ID=${cfg.discordVoice.listenerUserId}"
        ];
      };
    };
  };
}
