{
  self,
  pkgs,
  home-manager,
  nix-darwin,
}:
let
  inherit (pkgs) lib;
  servantLines = lib.filter (line: line != "") (
    lib.splitString "\n" (builtins.readFile ../../runtime/cast/servant-characters.txt)
  );
  servantNames = map (line: lib.head (lib.splitString " | " line)) servantLines;
  rosterOf =
    names: builtins.toFile "roster.txt" (lib.concatMapStrings (name: "${name} | A Servant\n") names);
  executable = name: pkgs.writeShellScriptBin name "exit 0";
  fixture = {
    enable = true;
    topology = {
      host = "avatar-host";
      machines = [
        "avatar-host"
        "avatar-mac"
      ];
    };
    servantRoster = rosterOf servantNames;
    focusPackage = executable "herdr";
    a2aPackage = executable "a2a";
    speechPackage = executable "media-speech";
    mac.browserApplication = "/Applications/Browser.app";
  };
  platformHostName = if pkgs.stdenv.hostPlatform.isDarwin then "avatar-mac" else "avatar-host";
  homeFor =
    settings:
    (home-manager.lib.homeManagerConfiguration {
      inherit pkgs;
      modules = [
        self.homeManagerModules.default
        {
          home = {
            username = "avatar";
            homeDirectory = if pkgs.stdenv.hostPlatform.isDarwin then "/Users/avatar" else "/home/avatar";
            stateVersion = "26.05";
          };
          services.avatar = fixture // settings;
        }
      ];
    });
  interfaceFor =
    settings:
    lib.evalModules {
      specialArgs = { inherit pkgs; };
      modules = [
        ../home-manager/options.nix
        "${pkgs.path}/nixos/modules/misc/assertions.nix"
        { services.avatar = fixture // settings; }
      ];
    };
  failedAssertionMessagesFor =
    settings:
    map (assertion: assertion.message) (
      lib.filter (assertion: !assertion.assertion) (interfaceFor settings).config.assertions
    );
  profileDirectory = (homeFor { hostName = platformHostName; }).config.home.profileDirectory;
  configurationFor =
    settings:
    import ../configuration.nix {
      inherit pkgs lib profileDirectory;
      avatar = (interfaceFor settings).config.services.avatar;
    };
  configurationFileFor =
    settings: (pkgs.formats.json { }).generate "avatar-config.json" (configurationFor settings);
  schemaDirectory = ../../crates/avatar-cli/src/support/configuration;
  schemaSource = lib.concatMapStrings (name: builtins.readFile (schemaDirectory + "/${name}")) (
    lib.filter (name: lib.hasSuffix ".rs" name && name != "tests.rs") (
      lib.attrNames (builtins.readDir schemaDirectory)
    )
  );
  keysOf =
    configuration:
    lib.attrNames configuration ++ lib.concatMap lib.attrNames (lib.attrValues configuration);
  installedCopiesOf =
    home: lib.count (package: package.outPath == rustPackage.outPath) home.config.home.packages;
  rustPackage = (homeFor { hostName = platformHostName; }).config.services.avatar.rustPackage;
  rejects =
    fragment: settings:
    lib.any (message: lib.hasInfix fragment message) (failedAssertionMessagesFor settings);
  onTheWrongPlatform = {
    hostName = if pkgs.stdenv.hostPlatform.isDarwin then "avatar-host" else "avatar-mac";
  };
  withAServantMissing = {
    hostName = if pkgs.stdenv.hostPlatform.isDarwin then "avatar-mac" else "avatar-host";
    servantRoster = rosterOf (lib.tail servantNames);
  };
  withTheDiscordBridge = {
    hostName = "avatar-host";
    discordVoice = {
      enable = true;
      botTokenFile = "/run/secrets/discord-bot-token";
      listenerUserId = "123456789012345678";
    };
  };
  discordBridgeOnARemote = withTheDiscordBridge // {
    hostName = "avatar-mac";
  };
  withTheMeetingBrowser = {
    hostName = "avatar-host";
    meeting.browserDirectory = "/home/avatar/.config/chrome-global";
  };
  meetingBrowserConfiguration = configurationFor withTheMeetingBrowser;
  hostConfiguration = configurationFor { hostName = "avatar-host"; };
  remoteConfiguration = configurationFor { hostName = "avatar-mac"; };
  discordConfiguration = configurationFor withTheDiscordBridge;
  unitCommands = {
    avatar-audio = [
      "audio start"
      "audio stop"
    ];
    avatar-audio-recovery = [ "audio recover" ];
    avatar-browser = [
      "browser supervise http://localhost:3000/?output=1"
      "browser stop"
    ];
    avatar-camera = [ "camera --fps 60 --width 1280 --height 720" ];
    avatar-control-server = [ "control" ];
    avatar-listener = [ "listener" ];
    avatar-live = [ "live" ];
    avatar-remote-seat = [ "remote-seat" ];
    avatar-renderer = [ "serve" ];
    avatar-room-microphone = [ ];
    avatar-switch-latency = [ "switch-latency --record" ];
    avatar-transcriber = [ ];
    avatar-wake = [ "wake" ];
    avatar-window-reveal = [ "window-reveal" ];
  };
  launchAgentCommands = {
    avatar-control = [ "control" ];
    avatar-conversation = [ "listener" ];
    avatar-live = [ "live" ];
    avatar-renderer = [ "serve" ];
    avatar-switch-latency = [
      "switch-latency"
      "--record"
    ];
    avatar-wake = [ "wake" ];
  };
  linux = rec {
    home = homeFor { hostName = "avatar-host"; };
    discordBridge = (homeFor withTheDiscordBridge).config.systemd.user.services.avatar-discord-voice;
    inherit (home.config.systemd.user) services targets;
    avatarServices = lib.filterAttrs (name: _: lib.hasPrefix "avatar" name) services;
    avatarCommandsOf =
      unit:
      map (lib.removePrefix "${rustPackage}/bin/avatar ") (
        lib.filter (lib.hasPrefix "${rustPackage}/bin/avatar ") (
          lib.concatMap (key: lib.toList (unit.Service.${key} or [ ])) [
            "ExecStart"
            "ExecStop"
            "ExecStopPost"
          ]
        )
      );
    pictureUnits = [
      "avatar-renderer.service"
      "avatar-browser.service"
    ];
    system = pkgs.nixos {
      imports = [ self.nixosModules.default ];
      services.avatar.virtualCamera.enable = true;
      boot.loader.grub.enable = false;
      fileSystems."/" = {
        device = "/dev/null";
        fsType = "ext4";
      };
      system.stateVersion = "26.05";
    };
    expectations = {
      "host role" = home.config.services.avatar.role == "host";
      "host units" =
        lib.attrNames (
          lib.filterAttrs (name: _: lib.hasPrefix "avatar" name) home.config.systemd.user.services
        ) == [
          "avatar-audio"
          "avatar-audio-recovery"
          "avatar-browser"
          "avatar-camera"
          "avatar-control-server"
          "avatar-listener"
          "avatar-live"
          "avatar-remote-seat"
          "avatar-renderer"
          "avatar-room-microphone"
          "avatar-switch-latency"
          "avatar-transcriber"
          "avatar-wake"
          "avatar-window-reveal"
        ];
      "the wake daemon restarts when the configuration changes" =
        home.config.systemd.user.services.avatar-wake.Unit.X-Restart-Triggers == [
          home.config.xdg.configFile."avatar/config.json".source
        ];
      "host keeps its units through a rebuild" =
        home.config.systemd.user.services.avatar-live.Unit.X-SwitchMethod == "keep-old";
      "a hidden conversation starts no renderer or browser" =
        !(targets.avatar-conversation.Unit ? BindsTo)
        && !(lib.any (unit: lib.elem unit targets.avatar-conversation.Unit.Requires) pictureUnits);
      "the shown window brings its browser and ends with the conversation" =
        targets.avatar-window.Unit.BindsTo == [ "avatar-browser.service" ]
        && targets.avatar-window.Unit.PartOf == [ "avatar-conversation.target" ];
      "the window reveals itself again every time it starts, so a restarted browser comes back shown" =
        targets.avatar-window.Unit.Requires == [ "avatar-window-reveal.service" ]
        && lib.elem "avatar-window-reveal.service" targets.avatar-window.Unit.After
        && services.avatar-window-reveal.Unit.After == [ "avatar-browser.service" ]
        && services.avatar-window-reveal.Unit.PartOf == [ "avatar-window.target" ]
        && services.avatar-window-reveal.Service.Type == "oneshot"
        && !(services.avatar-window-reveal.Service ? RemainAfterExit);
      "the renderer and its browser stop once nothing needs them" =
        services.avatar-renderer.Unit.StopWhenUnneeded && services.avatar-browser.Unit.StopWhenUnneeded;
      "a meeting still brings the renderer, its browser and the camera" = lib.all (
        unit: lib.elem unit targets.avatar.Unit.Requires
      ) (pictureUnits ++ [ "avatar-camera.service" ]);
      "the audio server starting brings the mix and the room microphone back" =
        services.avatar-audio-recovery.Install.WantedBy == [ "pipewire-pulse.service" ]
        && services.avatar-audio-recovery.Unit.PartOf == [ "pipewire-pulse.service" ];
      "the room microphone restarts without restarting the conversation" =
        !(lib.elem "avatar-room-microphone.service" targets.avatar-conversation.Unit.Requires)
        && targets.avatar-conversation.Unit.Wants == [ "avatar-room-microphone.service" ]
        && services.avatar-room-microphone.Unit.PartOf == [ "avatar-conversation.target" ];
      "the Discord bridge starts only for a call and survives a rebuild during one" =
        !(discordBridge ? Install)
        && !(discordBridge.Service ? Restart)
        && discordBridge.Unit.X-SwitchMethod == "keep-old"
        && lib.all (lib.hasSuffix "discord-voice serve") (lib.toList discordBridge.Service.ExecStart);
      "the Discord bridge reads its token from a file named in the configuration, never from the unit" =
        (discordBridge.Service.Environment or [ ]) == [ ]
        &&
          discordConfiguration.discord == {
            bot_token_file = "/run/secrets/discord-bot-token";
            listener_user_id = "123456789012345678";
          };
      "every unit runs the one avatar by subcommand" =
        lib.mapAttrs (_: avatarCommandsOf) avatarServices == unitCommands;
      "no unit sets an environment" = lib.all (unit: (unit.Service.Environment or [ ]) == [ ]) (
        lib.attrValues avatarServices ++ [ discordBridge ]
      );
      "the host configuration names the machine, the audio monitor and the camera" =
        hostConfiguration.machine == {
          name = "avatar-host";
          role = "host";
          host = "avatar-host";
          peers = [ "avatar-mac" ];
        }
        && hostConfiguration.voice.audio_monitor == "AvatarLipSync.monitor"
        &&
          hostConfiguration.camera == {
            device = "/dev/video10";
          }
        && !(hostConfiguration ? discord);
      "the meeting browser directory is written only when it is set" =
        meetingBrowserConfiguration.meeting == {
          browser_directory = "/home/avatar/.config/chrome-global";
        }
        && !(hostConfiguration ? meeting);
      "no launch agents on the host" = home.config.launchd.agents == { };
      "virtual camera module" = lib.elem "v4l2loopback" system.config.boot.kernelModules;
    };
    evaluated = [
      home.activationPackage.drvPath
      system.config.system.build.toplevel.drvPath
    ];
  };
  darwin = rec {
    home = homeFor { hostName = "avatar-mac"; };
    system = nix-darwin.lib.darwinSystem {
      modules = [
        self.darwinModules.default
        {
          services.avatar.callDevices.enable = true;
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          system.stateVersion = 6;
        }
      ];
    };
    expectations = {
      "remote role" = home.config.services.avatar.role == "remote";
      "every launch agent runs the one avatar by subcommand" =
        lib.mapAttrs (_: agent: agent.config.ProgramArguments) home.config.launchd.agents
        == lib.mapAttrs (_: arguments: [ "${rustPackage}/bin/avatar" ] ++ arguments) launchAgentCommands;
      "no launch agent sets an environment" = lib.all (
        agent: (agent.config.EnvironmentVariables or null) == null
      ) (lib.attrValues home.config.launchd.agents);
      "the remote configuration names the machine, its host and its browser, with no audio monitor or camera" =
        remoteConfiguration.machine == {
          name = "avatar-mac";
          role = "remote";
          host = "avatar-host";
          peers = [ "avatar-host" ];
          browser_application = "/Applications/Browser.app";
        }
        && !(remoteConfiguration.voice ? audio_monitor)
        && !(remoteConfiguration ? camera)
        && !(remoteConfiguration ? discord);
      "launch agents keep the labels the avatar's code addresses" =
        lib.mapAttrsToList (_: agent: agent.config.Label) home.config.launchd.agents == [
          "com.dotfiles.avatar-control"
          "com.dotfiles.avatar-conversation"
          "com.dotfiles.avatar-live"
          "com.dotfiles.avatar-renderer"
          "com.dotfiles.avatar-switch-latency"
          "com.dotfiles.avatar-wake"
        ];
      "no systemd units on a Mac" = home.config.systemd.user.services == { };
      "call devices module" = lib.any (cask: cask.name == "obs") system.config.homebrew.casks;
    };
    evaluated = [
      home.activationPackage.drvPath
      system.config.system.build.toplevel.drvPath
    ];
  };
  platform = if pkgs.stdenv.hostPlatform.isDarwin then darwin else linux;
  expectations = platform.expectations // {
    "the one avatar on the PATH is the unwrapped rustPackage" = installedCopiesOf platform.home == 1;
    "the configuration puts the runtime tools on the search path and the home profile last" =
      lib.all
        (
          configuration:
          lib.last configuration.programs.search_path == "${profileDirectory}/bin"
          && lib.all (package: lib.elem "${package}/bin" configuration.programs.search_path) [
            fixture.a2aPackage
            fixture.focusPackage
            fixture.speechPackage
          ]
        )
        [
          hostConfiguration
          remoteConfiguration
        ];
    "Rex focus needs only the user profile on a Mac" =
      let
        remote = configurationFor {
          hostName = "avatar-mac";
          focusProvider = "rex";
          focusPackage = null;
        };
      in
      remote.programs.focus_provider == "rex"
      && !(lib.elem "${fixture.focusPackage}/bin" remote.programs.search_path);
    "a piece is written in Rust until the module option names Blood" =
      hostConfiguration.pieces.speech_features == "rust"
      &&
        (configurationFor {
          hostName = "avatar-host";
          pieces.speechFeatures = "blood";
        }).pieces.speech_features == "blood";
    "the configuration file is written from the module options" =
      platform.home.config.xdg.configFile."avatar/config.json".source.outPath
      == (configurationFileFor { hostName = platformHostName; }).outPath;
    "both roles carry the same assets" =
      lib.attrNames hostConfiguration.assets == lib.attrNames remoteConfiguration.assets
      && lib.length hostConfiguration.assets.ordinary_words == 2;
    "every configuration key is a field of the avatar's schema" =
      lib.all (key: lib.hasInfix "pub(crate) ${key}:" schemaSource)
        (
          keysOf hostConfiguration
          ++ keysOf remoteConfiguration
          ++ keysOf discordConfiguration
          ++ keysOf meetingBrowserConfiguration
        );
    "the role refuses the wrong platform" = rejects "runs on" onTheWrongPlatform;
    "the Discord bridge is refused off the host" =
      rejects "Discord voice bridge" discordBridgeOnARemote;
    "a roster Servant without a character is rejected" = rejects "servantRoster" withAServantMissing;
    "the exported browser class is the one the owned browser launches with" =
      lib.hasInfix ''const WINDOW_CLASS: &str = "${self.lib.browserWindowClass}";'' (
        builtins.readFile ../../crates/avatar-control/src/entrypoints/owned_browser/spawn.rs
      );
  };
  unmet = lib.attrNames (lib.filterAttrs (_: met: !met) expectations);
in
assert lib.assertMsg (
  unmet == [ ]
) "avatar module evaluation: unmet ${lib.concatStringsSep "; " unmet}";
pkgs.runCommand "avatar-module-evaluation" {
  evaluated = map builtins.unsafeDiscardStringContext platform.evaluated;
} "touch $out"
