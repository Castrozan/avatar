{
  config,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.services.avatar;
  avatar = import ../package.nix { inherit pkgs lib config; };
  keepRunningThroughRebuild =
    (import ../../runtime/home-manager/avatar-rebuild-home-manager.nix {
      inherit lib;
      isNixOS = true;
    }).config;
in
{
  config = lib.mkIf (cfg.enable && cfg.role == "host") (
    lib.mkMerge [
      keepRunningThroughRebuild
      {
        systemd.user.services.avatar-remote-seat = {
          Unit.Description = "Avatar microphone and voice lent by another machine";
          Service = {
            ExecStart = "${avatar}/bin/avatar remote-seat";
            ExecStopPost = "${pkgs.systemd}/bin/systemctl --user --no-block stop avatar-conversation.target avatar-listener.service";
          };
        };
      }
    ]
  );
}
