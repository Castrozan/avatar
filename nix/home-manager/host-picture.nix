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
  config = lib.mkIf (cfg.enable && cfg.role == "host") {
    systemd.user = {
      targets.avatar-window.Unit = {
        Description = "Avatar window shown in a desktop conversation";
        PartOf = [ "avatar-conversation.target" ];
        BindsTo = [ "avatar-browser.service" ];
        Requires = [ "avatar-window-reveal.service" ];
        After = [
          "avatar-browser.service"
          "avatar-window-reveal.service"
        ];
      };
      services = {
        avatar-window-reveal = {
          Unit = {
            Description = "Avatar window revealed every time its browser starts";
            PartOf = [ "avatar-window.target" ];
            After = [ "avatar-browser.service" ];
          };
          Service = {
            Type = "oneshot";
            ExecStart = "${avatar}/bin/avatar window-reveal";
          };
        };
        avatar-renderer = {
          Unit = {
            Description = "Offline avatar renderer";
            PartOf = [ "avatar.target" ];
            After = [ "avatar-audio.service" ];
            Requires = [ "avatar-audio.service" ];
            StopWhenUnneeded = true;
          };
          Service = {
            ExecStart = "${avatar}/bin/avatar serve";
            Restart = "on-failure";
          };
          Install.WantedBy = [ "avatar.target" ];
        };
        avatar-browser = {
          Unit = {
            Description = "Avatar output browser";
            PartOf = [ "avatar.target" ];
            After = [
              "avatar-renderer.service"
              "avatar-control-server.service"
            ];
            Requires = [
              "avatar-renderer.service"
              "avatar-control-server.service"
            ];
            StopWhenUnneeded = true;
          };
          Service = {
            ExecStart = "${avatar}/bin/avatar browser supervise http://localhost:3000/?output=1";
            ExecStopPost = "${avatar}/bin/avatar browser stop";
            KillMode = "mixed";
          };
          Install.WantedBy = [ "avatar.target" ];
        };
        avatar-camera = {
          Unit = {
            Description = "Avatar virtual camera";
            PartOf = [ "avatar.target" ];
            After = [ "avatar-browser.service" ];
            Requires = [ "avatar-browser.service" ];
          };
          Service = {
            ExecStart = "${avatar}/bin/avatar camera --fps 60 --width 1280 --height 720";
            Restart = "always";
          };
          Install.WantedBy = [ "avatar.target" ];
        };
      };
    };
  };
}
