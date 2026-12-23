{
  lib,
  stdenv,
  stdenvNoCC,
  fetchFromGitHub,
  fetchurl,
  autoPatchelfHook,
  clang,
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
  source = fetchFromGitHub {
    name = "blood-${version}-source";
    owner = "anomalyco";
    repo = "blood";
    tag = "v${version}";
    hash = "sha256-RkPexNHGgn8bID0+2mP7otw2nbxBY3uH7w0r8uy3XQQ=";
  };
  inherit (stdenvNoCC.hostPlatform) isLinux;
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
  dontPatchELF = true;
  dontAutoPatchelf = true;

  nativeBuildInputs = lib.optionals isLinux [ autoPatchelfHook ];
  buildInputs = lib.optionals isLinux [ stdenv.cc.cc.lib ];

  installPhase = ''
    runHook preInstall
    mkdir -p $out/libexec/blood $out/bin
    cp -R blood blood-dev std-store share $out/libexec/blood/
    ln -s ../libexec/blood/blood $out/bin/blood
    runHook postInstall
  '';

  postInstall = lib.optionalString isLinux ''
    autoPatchelf $out
    rm -r $out/libexec/blood/std-store
    cd ${source}
    HOME=$TMPDIR BLOOD_CC=${lib.getExe clang} $out/bin/blood build --std-store $out/libexec/blood/std-store
  '';

  meta = {
    description = "Compiler for the Blood programming language";
    homepage = "https://github.com/anomalyco/blood";
    license = lib.licenses.mit;
    platforms = lib.attrNames archives;
    mainProgram = "blood";
  };
}
