# avatar

A local voice avatar for AI agents. A VRM character speaks for whichever agent holds the floor, listens for its Servant
name, holds conversations by voice in the room, in meetings and on Discord calls, and can stand in as a virtual camera and
microphone. The avatar host runs NixOS; Macs on nix-darwin lend it their microphone and run their own wake.

The implementation is Rust, in the `avatar` binary built from `crates/`. The renderer and the seat and wake pages are
browser JavaScript under `runtime/`, and Nix wires everything into services.

- [`runtime/README.md`](runtime/README.md) explains how the system works.

## Install

The `avatar` binary is self-contained: it embeds the renderer, the seat and wake pages, the cast tables and a default
portrait, and with no [configuration file](#configuration) it runs from those defaults. Models and the renderer's
libraries are too large to embed, so `avatar setup` downloads them (see [Setup](#setup)).

### Install script

```sh
curl -fsSL https://raw.githubusercontent.com/Castrozan/avatar/main/install.sh | sh
```

The script detects the operating system and architecture, downloads the matching release archive, verifies its sha256,
installs `avatar` into `~/.local/bin` (`AVATAR_INSTALL_DIRECTORY` changes that) and copies the portraits into the data
directory. `AVATAR_VERSION=v0.1.0` picks a release instead of the latest.

### Release archives

Each release at [Castrozan/avatar releases](https://github.com/Castrozan/avatar/releases) carries one archive per
platform, `avatar-<target>.tar.gz`, with a matching `.sha256` file. Each holds the `avatar` binary, `LICENSE`, this
README and the `avatars/` portraits. Targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
`x86_64-apple-darwin` and `aarch64-apple-darwin`. Pushing a tag `v*` builds and publishes them
([`release.yml`](.github/workflows/release.yml)). Every commit on `main` also publishes the same archives as the
prerelease `build-<commit>`, each carrying a `revision` file naming that commit. The Linux archives are built in a
Debian bookworm container, so they need glibc 2.36 or newer.

### Nix

Add the flake as an input and import its modules. The modules install the binary as `avatar` and write the
[configuration file](#configuration) that points it at store paths and at the tools it calls:

```nix
inputs.avatar.url = "github:Castrozan/avatar";
inputs.avatar.inputs.nixpkgs.follows = "nixpkgs";
```

- `homeManagerModules.default` sets up `services.avatar`: the host role on Linux (systemd user units) or the remote role
  on macOS (launch agents). Every unit and launch agent runs `avatar <subcommand>` and sets no environment.
  [`nix/home-manager/options.nix`](nix/home-manager/options.nix) documents every option.
- `nixosModules.default` adds `services.avatar.virtualCamera.enable`, the `Avatar Cam` loopback device on
  `/dev/video10`.
- `darwinModules.default` adds `services.avatar.callDevices.enable`, the BlackHole call drivers, installed by `avatar mac install-call-audio-drivers`, and OBS.
- `skillSourceDirectory` is the agent skill directory, and `lib.browserWindowClass` is the window class a compositor
  should hide.
- `lib.prebuiltPackage { pkgs; release; }` wraps an unpacked `build-<commit>` archive as the package, so a machine
  installs the published binary instead of compiling the workspace. Pass it to `services.avatar.rustPackage`, with the
  archive as a `flake = false` input for the same commit as the flake; evaluation fails when the two differ.

- `services.avatar.discordVoice` adds the Discord voice bridge on the host: set `enable`, `botTokenFile` and
  `listenerUserId`. See [Discord calls](runtime/README.md#discord-calls).

The machine also has to provide what the avatar calls but does not own: a `hex.service` user unit serving local
transcription, `hermes` on the profile PATH, `ssh <machine>` in BatchMode for every topology machine, and the API keys in
`~/.secrets/elevenlabs-api-key` and `~/.secrets/openai-api-key`.

`servantRoster` and [`runtime/cast/servant-characters.txt`](runtime/cast/servant-characters.txt) must list the same
Servants in the same order, and evaluation fails until they do. So adding, removing or reordering a Servant in the
consumer's roster needs a matching line here and a new pin.

### Skill as a plugin

The repository root is also an agent plugin carrying the `avatar` skill. In Claude Code: `/plugin marketplace add
Castrozan/avatar`, then `/plugin install avatar@avatar`. Codex reads the same marketplace: `codex plugin marketplace add
Castrozan/avatar`, then `codex plugin add avatar@avatar`. [`plugin.json`](plugin.json) makes the root an
[Agent Plugins](https://agent-plugins.org/specification) package, which spec loaders such as Pi's and Hermes' read from
its directory. A Nix consumer can register the pinned flake source as a local marketplace instead, so the skill and the
runtime move with one pin. The plugin carries the instructions only: the commands the skill calls, such as
`avatar`, still come from the modules above.

## Configuration

One file holds what differs per machine: `$XDG_CONFIG_HOME/avatar/config.json` when `XDG_CONFIG_HOME` is absolute,
otherwise `~/.config/avatar/config.json`. A machine without the file runs on the defaults, `avatar config` prints what
the binary read, and a key the binary does not know is refused with the file named. The Nix modules write the file from
the `services.avatar` options.

| Section | Keys |
| --- | --- |
| `machine` | `name`, `role` (`host` or `remote`), `host`, `peers`, `browser_application` |
| `assets` | `data_directory`, `renderer_root`, `seat_page`, `wake_page`, `character_voices`, `servant_characters`, `servant_roster`, `turn_model`, `voice_activity_model`, `speaker_model`, `voice_directory`, `ordinary_words` (a list) |
| `voice` | `cloud_voice`, `cloud_language` (`pt-br`), `local_voice` (`pt_BR-faber-medium`), `audio_monitor` |
| `programs` | `search_path`, a list of directories; the binary re-executes itself once with `PATH` set to them followed by the inherited `PATH`, so it and everything it spawns find the tools it calls |
| `ports` | `websocket` (8765), `http` (8766), `renderer` (3000) |
| `camera` | `device` (`/dev/video10`) |
| `meeting` | `browser_directory`, the user-data directory of the Chrome that holds the call; unset, `avatar meeting start` uses the Chrome default of the system |
| `discord` | `bot_token_file`, `listener_user_id`; the bridge is configured only when the section is present |
| `pieces` | `speech_features` (`rust` or `blood`), the language each swappable piece runs in; see [Blood pieces](#blood-pieces) |

```json
{
  "machine": { "name": "kira", "role": "remote", "host": "chise", "peers": ["chise"] },
  "assets": { "seat_page": "/nix/store/…-page" },
  "voice": { "cloud_voice": "nova" }
}
```

## Blood pieces

Parts of the avatar can be written in [Blood](https://github.com/anomalyco/blood) and run beside the Rust ones in the
same process. `crates/platforms/avatar-blood` holds them: its build script compiles the Blood sources in `blood/` into a
static library, and Cargo links that into `avatar`. Today there is one, the speech features that the Rust turn model
reads to decide whether someone has finished talking. Both languages give the same features to within float
rounding (a test holds them to 0.000001); Rust is the default because it is faster.

```json
{ "pieces": { "speech_features": "blood" } }
```

With the Nix modules the same choice is `services.avatar.pieces.speechFeatures = "blood"`. The listener reads it when it
starts.

Blood is the Cargo feature `blood` of `avatar-cli`. The releases and the Nix package turn it on everywhere except
`x86_64-darwin`, for which Blood has no static library; a binary built without it refuses the value `blood`. `nix develop`
provides the pinned compiler. Outside Nix, `scripts/install-blood DIRECTORY` downloads it, and Linux also needs Clang 16
or newer:

```sh
scripts/install-blood ~/.local/share/blood
PATH="$HOME/.local/share/blood:$PATH" cargo build --release -p avatar-cli --features blood
```

A new piece takes four edits: an `@export` function in `blood/src/exports.blood`, its declaration in `src/foreign.rs`, a
safe wrapper in `src/lib.rs` with the signature of the Rust piece it can replace, and a key in the `pieces` section. A
Blood trap, such as an index out of bounds, becomes a Rust panic that names the Blood line.

Blood also checks how agents share the room, without shipping in `avatar`. `crates/libraries/avatar-floor/model` tries
every order in which three agents can take the room or speak in it, and fails if the character on screen is not the
room's holder. `scripts/check` runs it.

## Setup

```sh
avatar setup
```

downloads everything the binary does not embed into the data directory: the voice activity, turn and speaker models,
the transcription model for a local `whisper-server`, the Piper speech voices, the ordinary-word frequency lists, the
renderer's `three` and `three-vrm` libraries and the character models. Every file is checked against the digest pinned
in [`runtime/assets/manifest.json`](runtime/assets/manifest.json) and is replaced only when it verifies, so an
interrupted run leaves nothing half written and a repeated run downloads nothing that is already present. `--manifest
FILE` reads another manifest.

The data directory is `$XDG_DATA_HOME/avatar` (`~/.local/share/avatar`) on Linux and `~/Library/Application
Support/avatar` on macOS; `assets.data_directory` replaces it. The Nix modules read the same manifest, so a Nix install
and `avatar setup` fetch identical bytes.

Each asset resolves in the same order: its key in the `assets` section, then the data directory.

| Key | Default |
| --- | --- |
| `renderer_root` | embedded renderer written to `<data>/renderer`, with the downloaded libraries and characters |
| `seat_page`, `wake_page` | embedded pages written to `<data>/seat-page` and `<data>/wake-page` |
| `character_voices`, `servant_characters` | embedded cast tables written to `<data>/cast` |
| `ordinary_words` | `<data>/words/*.txt` |
| `turn_model`, `voice_activity_model`, `speaker_model` | `<data>/models/` (after `avatar setup`) |
| `voice_directory` | `<data>/voices` |

The portraits beyond the embedded `jarvis.jpeg` are not in the binary: the install script and the release archives put
them in `<data>/renderer/portraits`.

## Platform support

| Platform | Status |
| --- | --- |
| Linux x86_64, aarch64 | Release binaries and the Nix modules. The host role runs here. |
| macOS x86_64, aarch64 | Release binaries and the Nix modules. The remote role runs here. |
| Windows | Not supported. |

Windows does not build, and a port is a project of its own, not a flag. `cargo check --workspace --target
x86_64-pc-windows-gnu` fails in five library crates (`avatar-audio-graph`, `avatar-control`, `avatar-doctor`,
`avatar-floor`, `avatar-transcript`) before `avatar-cli` is reached, and 44 source files outside the
tests use Unix-only APIs:

- `std::os::unix` in 22 files: `PermissionsExt` file modes, `OpenOptionsExt::mode` and `DirBuilderExt::mode` on the state
  and lock files, `symlink`, `CommandExt::process_group` for the owned browser and `ExitStatusExt`.
- The `nix` crate in 17 files: `nix::unistd` and `nix::sys` (users, hostnames, signals, process groups), which do not
  exist on Windows.
- `tokio::signal::unix` for SIGINT and SIGTERM handling in 5 files, `flock` based locks in 4 and `/proc` in 2.
- Runtime paths and tools with no Windows counterpart in this design: `/run/user/<uid>`, `/dev/video*`, `systemctl`,
  `pactl` and `parec`, `hyprctl` and `herdr`.

The binary's own asset code (`avatar-assets`: the embedded files, the data directory and `avatar setup`) is portable and
compiles for that target.

## Test

```sh
nix flake check -L
```

This builds the packages and the Rust workspace checks, lints, and evaluates the modules: the host role and the NixOS
module on Linux, the remote role and the nix-darwin module on macOS. CI runs it on both. `scripts/check` runs the Rust
gates alone.

GitHub sometimes has no Mac to give. On a push to `main`, the Apple silicon jobs of the fourth try onward wait for a
runner labeled `main-fallback-<run number>` instead. `mac-ci-fallback <run number>`, installed on the maintainer's Mac,
retries a failed run up to that point and then serves those jobs one at a time. Pull requests always use GitHub's
machines.
