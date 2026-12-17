{
  pkgs,
  lib,
  config,
}:
let
  avatar = config.services.avatar;
  inherit (pkgs.stdenv.hostPlatform) isLinux isDarwin;
  runtimeTools = [
    avatar.a2aPackage
    avatar.herdrPackage
    avatar.speechPackage
  ]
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
pkgs.runCommand "avatar" { nativeBuildInputs = [ pkgs.makeBinaryWrapper ]; } ''
  makeWrapper ${avatar.rustPackage}/bin/avatar $out/bin/avatar \
    --prefix PATH : ${lib.makeBinPath runtimeTools} \
    --suffix PATH : ${config.home.profileDirectory}/bin
''
