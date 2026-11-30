{
  pkgs,
  release,
  revision,
}:
let
  inherit (pkgs) lib stdenv;
  releaseRevision = lib.fileContents "${release}/revision";
in
assert lib.assertMsg (revision == null || releaseRevision == revision)
  "The avatar release binary was built from ${releaseRevision}, not from this flake's ${toString revision}";
stdenv.mkDerivation {
  pname = "avatar";
  version = builtins.substring 0 7 releaseRevision;
  src = release;
  nativeBuildInputs = lib.optionals stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [ stdenv.cc.cc.lib ];
  dontConfigure = true;
  dontBuild = true;
  dontStrip = true;
  installPhase = ''
    runHook preInstall
    install -Dm755 avatar $out/bin/avatar
    runHook postInstall
  '';
  doInstallCheck = true;
  installCheckPhase = ''
    runHook preInstallCheck
    $out/bin/avatar --help > /dev/null
    runHook postInstallCheck
  '';
  meta.mainProgram = "avatar";
}
