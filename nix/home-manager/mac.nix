{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.avatar;
  avatar = cfg.rustPackage;
  conversationLog = "${config.home.homeDirectory}/Library/Logs/avatar-conversation.log";
  onDemandAgent =
    name: programArguments:
    cfg.mac.launchAgent {
      inherit name programArguments;
      label = "com.dotfiles.${name}";
      package = avatar;
      executableName = "avatar";
      serviceConfig = {
        KeepAlive = false;
        ProcessType = "Interactive";
        RunAtLoad = false;
        ThrottleInterval = 1;
        StandardOutPath = conversationLog;
        StandardErrorPath = conversationLog;
      };
    };
  wakeLog = "${config.home.homeDirectory}/Library/Logs/avatar-wake.log";
  wakeLaunchAgent = cfg.mac.launchAgent {
    name = "avatar-wake";
    label = "com.dotfiles.avatar-wake";
    package = avatar;
    executableName = "avatar";
    programArguments = [ "wake" ];
    restartWhenPackageChanges = true;
    serviceConfig = {
      KeepAlive = true;
      ProcessType = "Interactive";
      RunAtLoad = true;
      StandardOutPath = wakeLog;
      StandardErrorPath = wakeLog;
    };
  };
  launchAgents = [
    wakeLaunchAgent
    (onDemandAgent "avatar-conversation" [ "listener" ])
    (onDemandAgent "avatar-live" [ "live" ])
    (onDemandAgent "avatar-control" [ "control" ])
    (onDemandAgent "avatar-renderer" [ "serve" ])
  ];
  homeAndLaunchdOnly = agent: {
    home = agent.home or { };
    launchd = agent.launchd or { };
  };
in
{
  config = lib.mkIf (cfg.enable && pkgs.stdenv.hostPlatform.isDarwin) (
    lib.mkMerge (
      [
        {
          launchd.agents.avatar-switch-latency = {
            enable = true;
            config = {
              Label = "com.dotfiles.avatar-switch-latency";
              ProgramArguments = [
                "${avatar}/bin/avatar"
                "switch-latency"
                "--record"
              ];
              RunAtLoad = false;
              StartCalendarInterval = [
                {
                  Hour = 0;
                  Minute = 0;
                }
              ];
              StandardOutPath = wakeLog;
              StandardErrorPath = wakeLog;
            };
          };
        }
      ]
      ++ map homeAndLaunchdOnly launchAgents
    )
  );
}
