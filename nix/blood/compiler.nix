{
  lib,
  stdenv,
  stdenvNoCC,
  fetchurl,
  autoPatchelfHook,
}:
let
  archives = {
    aarch64-darwin = "macos-arm64";
    x86_64-linux = "linux-x86_64";
    aarch64-linux = "linux-arm64";
  };
  releases = map (builtins.match "([0-9a-f]+)  (blood-([0-9.]+)-(.+)\\.tar\\.gz)") (
    lib.splitString "\n" (lib.fileContents ./releases.sha256)
  );
  version = lib.elemAt (lib.head releases) 2;
  release = lib.findFirst (
    found: lib.elemAt found 3 == archives.${stdenvNoCC.hostPlatform.system}
  ) (throw "no Blood release for ${stdenvNoCC.hostPlatform.system}") releases;
in
stdenvNoCC.mkDerivation {
  pname = "blood";
  inherit version;

  src = fetchurl {
    url = "https://github.com/anomalyco/blood/releases/download/v${version}/${lib.elemAt release 1}";
    sha256 = lib.head release;
  };

  sourceRoot = ".";
  dontConfigure = true;
  dontBuild = true;
  dontStrip = true;

  nativeBuildInputs = lib.optionals stdenvNoCC.hostPlatform.isLinux [ autoPatchelfHook ];
  buildInputs = lib.optionals stdenvNoCC.hostPlatform.isLinux [ stdenv.cc.cc.lib ];

  installPhase = ''
    runHook preInstall
    mkdir -p $out/libexec/blood $out/bin
    cp -R blood blood-dev std-store share $out/libexec/blood/
    ln -s ../libexec/blood/blood $out/bin/blood
    runHook postInstall
  '';

  meta = {
    description = "Compiler for the Blood programming language";
    homepage = "https://github.com/anomalyco/blood";
    license = lib.licenses.mit;
    platforms = lib.attrNames archives;
    mainProgram = "blood";
  };
}
