{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.avatar;
  avatar = cfg.rustPackage;
  configurationFile = config.xdg.configFile."avatar/config.json".source;
in
{
  config = lib.mkIf (cfg.enable && pkgs.stdenv.hostPlatform.isLinux) {
    systemd.user = {
      services = {
        avatar-switch-latency = {
          Unit.Description = "Keep the measured avatar switch round trips past wake log rotation";
          Service = {
            Type = "oneshot";
            ExecStart = "${avatar}/bin/avatar switch-latency --record";
          };
        };
        avatar-wake = {
          Unit = {
            Description = "Wake a live agent session by its Servant name";
            X-Restart-Triggers = [ configurationFile ];
            After = [
              "graphical-session.target"
              "hex.service"
            ];
            PartOf = [ "graphical-session.target" ];
            Wants = [ "hex.service" ];
          };
          Service = {
            ExecStart = "${avatar}/bin/avatar wake";
            Restart = "always";
            RestartSec = 5;
          };
          Install.WantedBy = [ "graphical-session.target" ];
        };
      };
      timers.avatar-switch-latency = {
        Unit.Description = "Daily keep of the measured avatar switch round trips";
        Timer = {
          OnCalendar = "daily";
          Persistent = true;
        };
        Install.WantedBy = [ "timers.target" ];
      };
    };
  };
}
