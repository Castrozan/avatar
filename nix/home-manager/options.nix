{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.avatar;
  namesIn =
    file:
    map (line: lib.head (lib.splitString " | " line)) (
      lib.filter (line: line != "") (lib.splitString "\n" (builtins.readFile file))
    );
  defaultLaunchAgent =
    {
      name,
      label,
      package,
      executableName,
      programArguments ? [ ],
      serviceConfig,
      ...
    }:
    {
      launchd.agents.${name} = {
        enable = true;
        config = serviceConfig // {
          Label = label;
          ProgramArguments = [ "${package}/bin/${executableName}" ] ++ programArguments;
        };
      };
    };
in
{
  options.services.avatar = {
    enable = lib.mkEnableOption "the local voice avatar";

    role = mkOption {
      type = types.enum [
        "host"
        "remote"
      ];
      default = if cfg.hostName == cfg.topology.host then "host" else "remote";
      defaultText = lib.literalExpression ''if hostName == topology.host then "host" else "remote"'';
      description = "The host role runs the avatar on Linux with systemd user units; the remote role lends a Mac's microphone and runs its own wake through launchd agents.";
    };

    hostName = mkOption {
      type = types.str;
      description = "This machine's name in the topology, also the ssh alias its peers use to reach it.";
    };

    topology = {
      host = mkOption {
        type = types.str;
        description = "The machine that runs the host role.";
      };
      machines = mkOption {
        type = types.listOf types.str;
        description = "Every machine taking part, the host included; each must answer `ssh <name>` in BatchMode.";
      };
    };

    servantRoster = mkOption {
      type = types.path;
      description = "Servant roster, one `Name | description` line per Servant; every name needs a line in the avatar's cast/servant-characters.txt.";
    };

    rustPackage = mkOption {
      type = types.package;
      description = "Package providing `bin/avatar`, the only implementation of the avatar commands; the modules install it as `avatar` and list the runtime tools in its configuration file. The flake sets it to its own build.";
    };

    focusProvider = mkOption {
      type = types.enum [
        "herdr"
        "rex"
      ];
      default = "herdr";
      description = "Terminal provider used to identify the focused agent for voice routing.";
    };

    focusPackage = mkOption {
      type = types.nullOr types.package;
      default = null;
      description = "Terminal provider package when the executable is outside the user profile.";
    };

    pieces.speechFeatures = mkOption {
      type = types.enum [
        "rust"
        "blood"
      ];
      default = "rust";
      description = "Language of the code that turns the last eight seconds of speech into features for the turn model. Blood needs a binary built with it, which is every platform but x86_64-darwin.";
    };

    a2aPackage = mkOption {
      type = types.package;
      description = "The agent-to-agent client providing `bin/a2a`.";
    };

    speechPackage = mkOption {
      type = types.package;
      description = "Package providing `bin/media-speech`, the control server's speech synthesizer.";
    };

    voice.listenOnlyTo = mkOption {
      type = types.listOf types.str;
      default = [ ];
      description = "Enrolled voices the agent hears in a room conversation. Empty hears everyone and marks the voices it does not know.";
    };
    discordVoice = {
      enable = lib.mkEnableOption "the Discord voice bridge that carries `avatar open --seat discord`";
      botTokenFile = mkOption {
        type = types.str;
        description = "Path of a file holding the Discord bot token, read each time the bridge starts.";
      };
      listenerUserId = mkOption {
        type = types.strMatching "[1-9][0-9]{16,19}";
        description = "Discord user id of the listener: the bot joins that user's voice channel and only that voice interrupts it.";
      };
    };

    meeting = {
      browserDirectory = mkOption {
        type = types.nullOr types.str;
        default = null;
        description = "Absolute path of the user-data directory of the Chrome that holds the call, the directory where its `DevToolsActivePort` file lives; `avatar meeting start` reads the call page through it. Unset, it uses the Chrome default of the operating system, and `AVATAR_MEETING_BROWSER_DIRECTORY` overrides both.";
      };
    };

    mac = {
      browserApplication = mkOption {
        type = types.str;
        description = "Path to the macOS application bundle that opens the remote role's browser pages.";
      };
      launchAgent = mkOption {
        type = types.functionTo types.attrs;
        default = defaultLaunchAgent;
        defaultText = lib.literalMD "a plain `launchd.agents.<name>` entry running the package's executable";
        description = "Function from `{ name, label, package, executableName, programArguments ? [ ], serviceConfig, restartWhenPackageChanges ? false }` to a Home Manager configuration that sets only `home` and `launchd`.";
      };
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = cfg.role == "host" -> pkgs.stdenv.hostPlatform.isLinux;
        message = "services.avatar: the host role runs on Linux only.";
      }
      {
        assertion = cfg.role == "remote" -> pkgs.stdenv.hostPlatform.isDarwin;
        message = "services.avatar: the remote role runs on macOS only.";
      }
      {
        assertion = cfg.discordVoice.enable -> cfg.role == "host";
        message = "services.avatar: the Discord voice bridge runs on the host role only.";
      }
      {
        assertion =
          lib.allUnique (namesIn cfg.servantRoster)
          && namesIn cfg.servantRoster == namesIn ../../runtime/cast/servant-characters.txt;
        message = "services.avatar: every Servant in servantRoster needs exactly one line, in roster order, in cast/servant-characters.txt.";
      }
    ];
  };
}
