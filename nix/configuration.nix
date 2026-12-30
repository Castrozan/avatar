{
  pkgs,
  lib,
  avatar,
  profileDirectory,
}:
let
  characters = import ../runtime/cast/characters.nix { inherit pkgs; };
  assets = import ../runtime/assets { inherit pkgs; };
  inherit (pkgs.stdenv.hostPlatform) isLinux isDarwin;
  runtimeTools = [
    avatar.a2aPackage
    avatar.speechPackage
  ]
  ++ lib.optional (avatar.focusPackage != null) avatar.focusPackage
  ++ lib.optional (avatar.hexPackage != null) avatar.hexPackage
  ++ lib.optionals isLinux [
    pkgs.chromium
    pkgs.ffmpeg
    pkgs.hyprland
    pkgs.openssh
    pkgs.piper-tts
    pkgs.pulseaudio
    pkgs.systemd
    pkgs.v4l-utils
  ]
  ++ lib.optionals isDarwin [ pkgs.switchaudio-osx ];
in
{
  machine = {
    name = avatar.hostName;
    role = if isLinux then "linux" else "mac";
    peers = lib.filter (machine: machine != avatar.hostName) avatar.topology.machines;
  }
  // lib.optionalAttrs (isDarwin) { browser_application = avatar.mac.browserApplication; };
  assets = {
    renderer_root = import ./packages/renderer.nix { inherit pkgs; };
    seat_page = ../runtime/scripts/conversation/page;
    wake_page = ../runtime/scripts/wake/page;
    character_voices = import ../runtime/cast/character-voices.nix { inherit pkgs; };
    servant_characters = ../runtime/cast/servant-characters.txt;
    servant_roster = avatar.servantRoster;
    turn_model = import ../runtime/home-manager/avatar-turn-model.nix { inherit pkgs; };
    voice_activity_model = import ../runtime/home-manager/avatar-voice-activity-model.nix {
      inherit pkgs;
    };
    speaker_model = assets.fetch "speaker-embedding";
    voice_directory = import ../runtime/speech-voices.nix { inherit pkgs; };
    ordinary_words = import ../runtime/scripts/listening/transcription/ordinary-words.nix {
      inherit pkgs;
    };
  };
  programs.focus_provider = avatar.focusProvider;
  programs.search_path = map (package: "${lib.getBin package}/bin") runtimeTools ++ [
    "${profileDirectory}/bin"
  ];
  pieces = {
    speech_features = avatar.pieces.speechFeatures;
    voice_activity = avatar.pieces.voiceActivity;
  };
  voice = {
    cloud_voice = (lib.head characters).cloudVoice;
    local_voice = "pt_BR-faber-medium";
    listen_only_to = avatar.voice.listenOnlyTo;
    agent_language = avatar.voice.agentLanguage;
  }
  // lib.optionalAttrs isLinux { audio_monitor = "AvatarLipSync.monitor"; };
}
// lib.optionalAttrs isLinux {
  camera.device = "/dev/video10";
}
// lib.optionalAttrs (avatar.meeting.browserDirectory != null) {
  meeting.browser_directory = avatar.meeting.browserDirectory;
}
// lib.optionalAttrs (avatar.localDecisionsUrl != null) {
  decisions.local_url = avatar.localDecisionsUrl;
}
// lib.optionalAttrs (isLinux && avatar.discordVoice.enable) {
  discord = {
    bots = map (bot: {
      inherit (bot) name;
      token_file = bot.tokenFile;
    }) avatar.discordVoice.bots;
    default_bot = avatar.discordVoice.defaultBot;
    listener_user_id = avatar.discordVoice.listenerUserId;
  };
}
