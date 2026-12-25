{
  lib,
  pkgs,
  avatar,
  ...
}:
let
  sharedPlugInFactory = "e395c745-4eea-4d94-bb92-46224221047c";
  callSpeakerPlugInFactory = "05aefe08-00d9-4e93-9951-5d19dc1aa184";
  driverBundle = package: channel: "${package}/Library/Audio/Plug-Ins/HAL/BlackHole${channel}.driver";
  callMicrophone = pkgs.blackhole.override { channel = "2ch"; };
  callSpeaker = (pkgs.blackhole.override { channel = "16ch"; }).overrideAttrs (previous: {
    postPatch = (previous.postPatch or "") + ''
      substituteInPlace BlackHole/BlackHole.plist --replace-fail ${sharedPlugInFactory} ${callSpeakerPlugInFactory}
      sed -i '1i #define kNumber_Of_Channels 16\n#define kPlugIn_BundleID "audio.existential.BlackHole16ch"\n#define kDevice2_Name "BlackHole Call Tap"\n#define kDevice2_IsHidden false\n#define kDevice2_HasOutput false' BlackHole/BlackHole.c
      substituteInPlace BlackHole/BlackHole.c \
        --replace-fail 'if (gMute_Master_Value ||' 'if ((gMute_Master_Value && inDeviceObjectID != kObjectID_Device2) ||' \
        --replace-fail 'if(kEnableVolumeControl)' 'if(kEnableVolumeControl && inDeviceObjectID != kObjectID_Device2)'
    '';
  });
in
{
  homebrew.casks = [ "obs" ];
  system.activationScripts.postActivation.text = lib.mkAfter ''
    ${avatar}/bin/avatar mac install-call-audio-drivers ${driverBundle callMicrophone "2ch"} ${driverBundle callSpeaker "16ch"} || echo "Installing the avatar's call audio drivers failed; continuing activation" >&2
  '';
}
