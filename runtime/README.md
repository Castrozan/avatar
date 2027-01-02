# Avatar

The avatar runs locally and independently of an agent harness. Its VRM model, portrait assets and rendering libraries
are pinned by Nix and served locally. The characters come from
[VRoid's sample set](https://github.com/madjin/vrm-samples), each CC0 by its embedded VRM licence metadata, and are
declared in `cast/`, where every character has one gender and its model and cloud, local and live voices all match it.
A new one needs a VRM with VRoid's `Fcl_` face morphs, which drive the mouth and blink. `cast/servant-characters.txt`
gives every Servant in the roster a character of its gender, and whoever takes the floor appears as that character, so
nobody picks one by hand. The first declared character shows at start, and `avatar command character NAME` still swaps
it and its voice while running. Start
the avatar with `avatar start`, which also opens her voice and the default microphone. `avatar command mode camera` opens the external camera with no prompt: the avatar-owned
browser loads only this local renderer, so it accepts camera requests by itself. `avatar controls` chooses a camera by
hand.

Starting the avatar never takes over the screen: its output window opens on the hidden `special:avatar` Hyprland
workspace and keeps rendering there. Only `avatar controls` opens a visible window.

A rebuild leaves a running avatar alone: every avatar unit asks Home Manager to keep its old version, so a conversation
or meeting never drops when chise is rebuilt. New code runs only once a unit starts again: the conversation's
microphone, listener and live voice at the next conversation, and the audio, renderer, browser, camera, control server
and seat at the next `avatar stop` and `avatar start`, which is how a deployed change is made live once nobody listens.

## Health

`avatar doctor` runs on every machine and checks each link the voice depends on, naming the broken one. On Linux it
checks Hex, the wake listener and a transcription round trip; on a Mac it checks the wake agent, its microphone page and
the transcription. When `voice.listen_only_to` or `avatar listen to` names someone, it fails if none of those voices is
enrolled on that machine, because the listener then hears everyone. It asks no other machine, exits non-zero when any
link is broken, and `--json` prints the findings for another program.

`avatar heard [--minutes N] [--raw]` puts the last five minutes in the order they were spoken: each line heard, each
piece thrown away or trimmed because the voice did not match, who the line was judged to be for and the hand-over. It
ends with the commands that change the hearing at once. `--raw` prints the untouched log lines.

`avatar switch-latency [--since WHEN] [--until WHEN]` times each switch to another agent, today by default: every stage
from the end of the speech that named the agent to the first audio of its reply, then p50 and p95 per stage. The
listener, the wake, `avatar` and the control server each log the moment they own to
`~/.local/state/avatar/wake.log`. Each run, and a daily timer, keeps the newest thousand switches in
`switch-latency.jsonl` beside it, so the baseline outlives log rotation.

## Desktop conversation

`avatar` is the interface for talking with the avatar at the desk, with no meeting, virtual camera or virtual
device selected anywhere. It needs only a shell, so every harness reaches it the same way. On a Mac the same command
holds a voice conversation on that Mac alone, described under [conversation on a Mac](#conversation-on-a-mac).

| Command | Result |
| --- | --- |
| `avatar open [--language CODE] [--character NAME] [--seat room\|discord]` | Opens the microphone with no renderer or window running; repeating it from another session joins the conversation |
| `avatar open --live [--character NAME]` | Opens the conversation on the live duplex voice instead of the local listener and ElevenLabs |
| `avatar ask TEXT [EMOTION]` | Speaks and prints the reply; one verb per turn |
| `avatar hear [--wait SECONDS]` | Blocks for the next complete utterance and prints it; prints nothing on silence |
| `avatar follow` | Prints each utterance as a line, for harnesses with a background watcher; each joined session hears every line, and only one of `follow`, `hear` and `ask` listens at a time per session |
| `avatar say TEXT [EMOTION] [--voice VOICE]` | Speaks aloud and reports `finished` or `interrupted`, or `withheld` with a `reason` when the reply would talk over the room, answer a turn not yet heard out, or follow an interrupted or withheld reply; a withheld reply was not spoken, and an interrupted one adds `heard`, the words played by then, estimated from the time; both say so on stderr and exit 1. Refused while no conversation is open |
| `avatar status` | Reports whether a conversation is open |
| `avatar show` / `hide` | Starts the renderer and brings its window to the current workspace once it renders, failing after 45 seconds; `hide` closes it, or only tucks it away while a meeting holds it |
| `avatar close` | Leaves the conversation; when the last session leaves it hides or stops the avatar and closes the microphone, and a running meeting keeps its services and a meeting transcription keeps running |

`avatar-conversation.target` owns the control server and `avatar-room-microphone`. `show` starts `avatar-window.target`,
part of the conversation and bound to `avatar-browser`, the one renderer window whether or not the virtual camera is
attached. The renderer and the browser stop once neither the window nor a meeting needs them.
The target requires `avatar-window-reveal.service`, which waits for the page, brings the window to the current workspace and
presents the canvas each time the target starts. A control server restart restarts the browser and the target with it,
so a shown window comes back shown, and a page that loads with no target stays hidden.
`avatar-room-microphone` is a private PipeWire process running
[echo cancellation](https://docs.pipewire.org/page_module_echo_cancel.html) in monitor mode. Its reference is everything
the default output plays, so neither the avatar's voice nor a video playing on the speakers reaches the transcript.
Only the wake listener below opens the physical microphone before a conversation; `close` ends the conversation's
stream, while closing a shown window ends only the picture.
A conversation runs no renderer or window until the agent shows it, because the user wants the avatar on screen only
when an agent chooses to show it, and no idle window in the window list. Speech, interruption and transcription never
need the renderer, and the agent's character catches up when it connects. Gestures, poses, looks, `capabilities` and
`mode` answer `No renderer is connected` while hidden. `hide` stops the window, so the next `show` loads the page again
in a few seconds.
Speaking over the avatar stops it, so interrupting needs no agent turn. While a reply is queued or playing, the
listener follows it over one open connection to the control server and runs
[Silero VAD](https://github.com/snakers4/silero-vad) v6.2.3 on each 32 ms frame; five frames that are both above the
speech level and at least 0.85 likely speech stop the reply, about 0.16 s after the speaker starts. Typing, knocks,
clapping and music without singing never stop it, and nothing is sent while the avatar is silent.
In an open conversation a reply first waits for the room to fall quiet, so a sound that leaves no words only delays it,
and one sent right behind an interrupted or withheld reply is withheld, as
[LiveKit Agents](https://docs.livekit.io/agents/build/turns.md) drops the speech queued behind an interruption.

`voice.listen_only_to` names the enrolled voices the agent hears in a room conversation. While someone speaks, the
listener compares the last 1.5 seconds with those voices, using the same local model that names meeting speakers. A
television or another person then reaches neither the transcript nor the turn, and does not hold back or stop a reply.
Each stretch it ignores leaves one line in the listener's log with the closest similarity, never the words. An empty
list hears everyone, and `follow` prints a voice it does not know as `[voice] [unknown speaker]`. When the voices cannot
be loaded, the listener hears everyone and logs why. The voices are the ones enrolled on the machine where the
conversation runs.

`avatar listen to` changes what the room conversation hears within a second, without reopening it. `avatar listen to
Lucas` hears only that enrolled voice and `avatar listen to everyone` hears all. `--strictness 0.5` asks for a closer
match than the usual 0.4. `--louder-than -35` takes quieter sound, in decibels below full scale, as silence; the usual
gate is near -41. The choice ends with the conversation or with `avatar listen to --configured`, and `avatar listen to`
alone prints it.

A pause alone does not end the speaker's turn. After each pause, [Smart Turn](https://github.com/pipecat-ai/smart-turn)
v3.2 judges the turn's last 8 seconds of audio locally, and an unfinished turn holds the reply 0.8 seconds for the rest
of the sentence instead of 0.5. Each transcript entry records that verdict as `turn_finished`. Its Whisper log-mel input
is computed in Rust by `crates/avatar-listening/src/mel`, and the model runs on `tract-onnx`, so the listener needs no
Python or torch.

The renderer presents its canvas only while an agent shows the window: a presented canvas in a hidden window intermittently
stalled the camera near one frame per second, while a hidden canvas held 60.

The window code is the Hyprland boundary in `crates/avatar-adapters/src/commands/talk/hyprland_desktop.rs`; the rest of the conversation
depends only on the shared services. It addresses the first Hyprland instance by index, because a command forwarded
over ssh carries no `HYPRLAND_INSTANCE_SIGNATURE`. This module is NixOS only because its audio graph is PipeWire.

## Conversation on a Mac

Every `avatar` verb on a Mac runs on that Mac and needs no other machine. `open` starts two launch agents:
`com.dotfiles.avatar-control`, the same control server Linux runs, and `com.dotfiles.avatar-conversation`, the
same listener Linux runs. `show` adds `com.dotfiles.avatar-renderer`, which serves the avatar page on
`127.0.0.1:3000`, and `close` stops all three. The listener captures through a headless Chrome page served on
`127.0.0.1:8772`, which also plays the voice, so Chrome cancels the avatar's own speech from the microphone.
Chrome's automatic volume stays off, for the wake too: it lifts a quiet television over the level that counts as speech.

`say` goes through the control server like on Linux, so voices, emotions, the speaking queue and interruption behave
the same. Only the player differs: on a Mac the control server plays through the conversation page and moves the mouth
from the loudness of the recording it is playing. `show` starts the renderer, opens the avatar
window on the Mac once it answers and presents it once it renders, each wait failing after 15 seconds. `hide` closes the
window and leaves the renderer serving until `close`. Sustained speech from the room hushes the avatar mid-sentence, and
`close` deletes the transcript.

A meeting runs on the Mac too, described under [meetings on a Mac](#meetings-on-a-mac); the conversation and the meeting
refuse each other. `open --live` runs the live voice on the Mac itself: the `com.dotfiles.avatar-live` launch agent
hears the seat page's microphone resampled to the model rate, plays into the page's `/stream` websocket, moves the mouth
through the control server's `voiceLevel` command, and `avatar claim-floor` gives the opening pane the floor.

## On the desktop

On a Mac, `avatar desktop on [--height POINTS]` stands the whole character over every window and on every Space, with
nothing behind it. Clicks pass through it, its eyes follow the pointer, and holding Option lets you drag it. What it
says appears as a caption at its feet. `avatar desktop off` takes it away, and so does `avatar play open chess`, whose page shows the character itself.

The window is a native panel in `crates/platforms/avatar-desktop` showing the renderer's `/?viewer&desktop` page, so it
opens no browser. No microphone opens: without a conversation, `avatar command speak TEXT EMOTION speakers` plays on
the Mac's speakers. The control server and renderer start with it and stop once no conversation, game or desktop
character needs them.

## Games

`avatar play open` opens a table at `ws://localhost:8000` that speaks the
[Neuro game API](https://github.com/VedalAI/neuro-sdk), so a game or mod written for Neuro-sama can be played by the
agent that opened it. `avatar play open chess` also opens our own chess page, with the character as the opponent; the
game is kept in the browser and survives a reload.

| Command | Result |
| --- | --- |
| `avatar play act ACTION [JSON] [--say TEXT] [--emotion NAME]` | Plays the action, speaks while the game answers, then waits for the next turn |
| `avatar play next [--wait SECONDS]` | Waits for the next turn |
| `avatar play status` | Shows each connected game, its actions and whether it waits for the agent |
| `avatar play close` | Closes the table |

A turn that arrives while the agent is not waiting is sent to its session with `a2a send`; comments a game allows are
sent at most every 20 seconds. The table accepts only games on this machine, and closes after half an hour with no
game connected. `crates/avatar-play` holds the protocol and the table, `runtime/renderer/games/` the pages.

## Live chat

`avatar chat PLACE` reads a live stream's chat with no account: `twitch.tv/CHANNEL`, `youtube.com/watch?v=ID`,
`youtube.com/@NAME` while it is live, or `kick.com/CHANNEL`. Every 20 seconds (`--every`) it prints one JSON line with
how many messages came and the five (`--most`) most worth answering: paid ones first, then those that say a `--name`,
ask a question or come from a first-time chatter. Repeats count once; commands and lone emotes are dropped. It only
reads. YouTube and Kick are read through the endpoints their own pages use, which can change without notice.

## Speaking first

`avatar initiative on` lets the agent holding an open conversation speak without being spoken to. After 90 to 180
quiet seconds the wake sends it one `[lull]` line, which invites it to say one thing worth hearing or to stay silent.
The second wait is twice as long, and after two with no answer it waits for somebody to speak. It is off until turned
on, `avatar initiative off` ends it, and it never opens a conversation.

## Meetings on a Mac

A video call that runs on a Mac is accompanied by the same commands as on chise, and nothing runs on another machine. In
the call app the user selects once the camera `OBS Virtual Camera` and leaves the microphone and speaker on the system
default. `avatar start` records the Mac's default input and output, then sets them to `BlackHole 2ch` and `BlackHole
16ch` through `SwitchAudioSource` and opens both to full volume, because `BlackHole` scales the sound it carries by its
own volume; `avatar stop` restores the recorded ones, and a second start keeps the first record. Until then the volume
keys turn `BlackHole 16ch`, which changes only what the user hears: the avatar hears the call through `BlackHole Call
Tap`, an input of the same driver that ignores its volume and mute.
The seat page pins the user's real microphone and speaker before that switch, and the wake page never follows the
default onto a call device. The seat page, opened in headless Chrome on `127.0.0.1:8772` as `/?meeting`, carries the
call audio from `BlackHole Call Tap` to the listener as the `meeting` source, plays `BlackHole 16ch` to the user, and feeds the user's
microphone and the avatar's voice into `BlackHole 2ch`. The camera is a windowless Mac OBS instance named `Avatar` whose
browser source shows `?stage&bare` from the local renderer. That page joins the control server as the stage, the one
page that owns the camera, so the camera and composite modes open the Mac's webcam.

| Command on a Mac | Does |
| --- | --- |
| `avatar start` | Stands the control server, the renderer and the avatar window, opens the meeting page, starts the meeting listener with the call as `meeting` and the Mac's microphone as `human`, then starts OBS with its virtual camera; any failure undoes the steps already taken |
| `avatar listen start [--language CODE]` | Starts the meeting listener on this Mac; every other `avatar listen` verb is the ordinary listen command |
| `avatar command speak TEXT [EMOTION]` | Plays into the call through the seat page, so speech reaches `BlackHole 2ch` |
| `avatar controls` | Opens the controls window on this Mac; it refuses unless `avatar start` left the seat page and OBS running here |
| `avatar stop` | Ends the listener and its records, OBS, the meeting page and the stage |

`avatar start`, `avatar stop` and `avatar listen start` refuse while a conversation is open on the Mac, and talking
refuses while a meeting runs. The Mac has no `avatar audio`.

The controls window owns no camera. It asks the control server, which passes `listCameras`, `enableCamera` and
`disableCamera` to the stage inside OBS and returns its `cameraList` and `cameraResult`, so the cameras offered are the
ones on the Mac showing the call picture.

The seat page fails with the name of the missing device when `BlackHole 2ch`, `BlackHole 16ch` or `BlackHole Call Tap` is not installed.

## Meeting mode

`avatar meeting start [--title TEXT] [--language CODE] [--local-only] [--poll SECONDS]` makes the avatar a silent recorder of a call:
it never speaks, runs in the foreground until the call ends, and refuses while a conversation is open. It runs together
with `avatar start` and with `avatar listen start`: a meeting listener that already runs is adopted and left running at
the end, and otherwise the command starts the listener itself and stops it at the end. The people in the call must be
told about cloud transcription.

Everything the machine hears goes into one SQLite archive at `$XDG_STATE_HOME/avatar/transcript.sqlite`, the call as
source `meeting` and the user's microphone as `human`. A meeting does not copy or move any of it: a meeting is its time
window. Starting records the meeting's start, and every poll moves the end of its window forward, so a recorder that
died still leaves a closed window. Each stdout line is an event: `started` with the meeting `id` and the cloud
transcription notice, `page_attached` or `page_unavailable`, `captions_off`, and `ended` with the `id`, the `reason`
(`call_ended`, `stopped` or `listening_stopped`) and the number of `lines` heard.

Once the captions of a line have had 10 seconds to show who spoke, the recorder writes the caption name that matches it
by its words, or else the latest name shown before it. Lines from the user's microphone get `audience`, read from the
call's mute state: `avatar` for dictation while muted, `call` for speech to the room. Each time the shared screen settles
on new content the picture is saved under `$XDG_STATE_HOME/avatar/captures/<meeting id>/` with its presenter.

The call page is read from the first Google Meet tab in the default browser context of the user's Chrome (a Meet tab in
another context, such as a private window, is used only when no default one is open), which needs remote debugging
enabled at `chrome://inspect/#remote-debugging`; captions must be on in the call. On every start Chrome shows an "Allow
remote debugging?" dialog and the recorder waits up to 60 seconds for the click. The meeting is opened and `started` is
printed before that wait, so the call is heard from the first second either way. Chrome is found through the `DevToolsActivePort` file in its user-data directory, taken from
`AVATAR_MEETING_BROWSER_DIRECTORY`, else `meeting.browser_directory` in the configuration (Nix option
`services.avatar.meeting.browserDirectory`), else `~/.config/google-chrome` on Linux and
`~/Library/Application Support/Google/Chrome` on macOS.
Without the page the meeting is still recorded, and says so in a `page_unavailable` event. Each meeting application has
one adapter under `crates/avatar-cli/src/start/meeting/pages`, which is the only place that knows its page.

Every meeting listener saves the raw sound of each source under `$XDG_STATE_HOME/avatar/recordings`, before the
transcription queue, so speech dropped from a full queue is still kept. Files are private to the user. Those older than
7 days are removed when a new one starts and whenever the wake listener hears speech. Once the meeting has ended and
released its lock, the recorder has Hex transcribe that sound with the model selected in Hex, names the lines from the
captions, and keeps them in the `final_lines` table. It then prints `final_transcript` with the number of lines, or
`final_transcript_failed` with the reason. `avatar transcript --meeting ID|latest --final` prints them.

`--local-only` keeps the call off ElevenLabs: Hex transcribes the live lines as well. It refuses to adopt a running
listener that uses the cloud.

`avatar meeting stop` ends the running meeting early and prints `{"meeting":"stopped"}`, or `{"meeting":"not_running"}`.
`avatar meeting list [--limit N]` prints one JSON line per meeting, newest first, with `id`, `started_at`,
`heard_until`, `title` and `application` when present, and `captures`, an array of `taken_at`, `file` and `presenter`
(when known) for the shared-screen pictures, empty when there are none. Listening left behind by a recorder that died
ends with `avatar stop` on a Mac or `avatar listen stop` on Linux. The archive holds untrusted text from other people.

## Reading the transcript

`avatar transcript [--since X] [--until X] [--meeting ID|latest] [--speaker NAME] [--source S] [--search Q]
[--limit N]` reads the archive, whether or not a meeting ran. `X` is an RFC 3339 time or a span ago such as `90m`, `2h`
or `7d`; `--meeting` keeps the lines inside that meeting's window. A read bounded by `--meeting`, `--since` or `--until`
prints every matching line, any other prints the latest 200, and `--limit N` keeps the latest N of either. It prints JSON
Lines with `id`, `started_at`,
`ended_at`, `source` and `text` and, when present, `speaker`, `speaker_source`, `audience` and `meeting`.
`speaker_source` is `voice` for an enrolled voice, `captions` for the name the call page showed, `captions_by_voice` for
the caption name most often shown with the same unnamed voice in the meeting, or `voice_label` for a label such as
`Speaker 2`.

## Discord calls

A Discord call is a conversation with the `discord` seat: the bridge on a Linux machine carries the call's audio to the
same listener, floor and voices as the room, so a Servant answers in its own character voice. Join any voice channel and
ask an agent to join you: it runs `avatar open --seat discord`, which starts the bridge, and the bot enters your channel
once and stays there.

The call stays open for as long as you are in the channel, however long the avatar is silent. Each person is heard apart, so a line reaches
the agent as `[voice] [from: NAME]`. Everyone in the channel is
heard and other bots are not; while the avatar speaks, only your voice interrupts it. Naming a Servant in the call gives
it the floor, as in the room. Leaving the channel ends the call, deletes its transcript, sends every bot out and stops
the bridge. No agent joins a channel by itself or follows you between channels.

`avatar open --live --seat discord` puts the call on the [live voice](#live-voice) instead. The live voice hears the
call through `avatar discord-voice capture` and speaks through `avatar discord-voice stream`, which plays 16-bit mono PCM into the
call as it arrives and never runs more than a fifth of a second ahead, so an interruption cuts the voice at once. It
ends without a failure when the call does.

One bridge process holds many bots and many calls. Each bot is a name and a token file; a bot connects to Discord when
it is first asked to join and disconnects when it leaves, and the process starts on demand and stops when no bot is in a
call. Every `avatar discord-voice` subcommand takes `--bot NAME` and uses the default bot when it is left out.
`avatar open --seat discord --bot NAME` makes that agent speak through that bot, in the normal and in the live
conversation. When several agents share one call and the floor passes between them, each speaks through the bot it
opened with, and an agent that named none uses the default bot. The conversation hears the call once, through the bot of
the agent that opened it, not once per bot. A bot leaves when the last agent using it leaves the conversation; if the conversation was hearing through it, the hearing moves to the bot of an agent that remains within a second or two. Each bot counts its own speaking, so one bot speaking never changes what another hears, and `--separate` capture is never gated on it.

`avatar discord-voice join --bot NAME` enters the owner's channel and stays while the owner is in it.
`avatar discord-voice join --bot NAME --channel ID` enters that voice channel instead and stays while any person is in it.
Both wait one minute after the last reason to stay is gone. `avatar discord-voice status [--bot NAME]` prints JSON with
every bot's name, whether it is the default, whether it is `joined`, its `channel`, whether the owner is there
(`listener_present`) and who is `present` with their Discord id, display name and whether each is a bot.

`avatar discord-voice capture [--bot NAME]` writes the call as 16 kHz mono 16-bit PCM, hearing the owner and other
people but not bots, and never the bot's own voice. `--with-bots` adds the other bots. `--separate` keeps the speakers
apart: it writes one JSON line per speaker for every 20 ms, with `user` (Discord id), `name`, `bot` and `pcm` (base64 of
the 16-bit PCM). While the avatar speaks, no person but the owner is heard in either form; bots are heard whenever
`--with-bots` is set.

`avatar discord-voice hear [--bot NAME] [--with-bots] [--language CODE] [--model MODEL]` prints one JSON line for each
event until the call ends, hearing every person apart: `speech_started` (`user`, `name`, `at_ms`) as soon as someone
starts speaking, so a caller can stop talking within about a fifth of a second; `utterance` (`user`, `name`, `bot`,
`text`, `start_ms`, `end_ms`) once that person has finished a turn, transcribed by
ElevenLabs Scribe and by the local Hex at once (Portuguese and `cohere_transcribe_2` unless `--language` or `--model`
say otherwise), with Hex's text used when Scribe fails or takes over 3 s; `joined` and `left` (`user`, `name`, `bot`) for
people entering and leaving, with a `joined` line for each person already there; and `bot_left` when the bot itself
leaves. `bot` says whether the speaker is a bot, `at_ms`, `start_ms` and `end_ms` count milliseconds from the moment
`hear` started, and bots are heard only with `--with-bots`. Each person is segmented and judged for the end of the turn
on their own with the avatar's listening models, and the utterances wait in one queue, oldest first, so Hex never
receives two at once; a Hex that refuses with a full queue is asked again, and a dictation in progress goes first. When Hex's app is stopped, each utterance goes through `hex transcribe` instead (set `services.avatar.hexPackage` so the bridge finds it), and the app is used again as soon as it answers; when neither works, one `cannot_hear` line (`user`, `name`, `reason`) is printed until something transcribes again. No
audio and no text is written anywhere but that output. Closing a `stream` connection stops the bot's voice within a
frame; to let the last of the audio finish instead, shut the connection's writing side and wait for the answer, as
`avatar discord-voice stream` does.

`services.avatar.discordVoice` sets the bridge up on that machine: `enable`, `bots` (a list of `{ name, tokenFile }`),
`defaultBot` (one of those names) and `listenerUserId` for your Discord user id. It adds the `avatar-discord-voice.service`
user unit, which runs only during a call.

## Several machines

Each machine is complete: its own wake, microphone, speakers, listener, control server, transcript and floor. A
conversation runs on the machine where it was opened or woken, its state lives in that machine's runtime directory, and
only that machine writes it. No other machine is asked before a call opens, speaks or closes, so one that is off or slow
changes nothing.

Another machine only adds its Servants. `services.avatar.topology.machines` names the machines, and the wake reads each
one's live sessions with `avatar wake --sessions` over ssh in the background every 20 seconds; one that does not answer
only takes its own Servants out of reach. A session called from another machine's room starts its commands with
`AVATAR_ROOM=MACHINE`, which runs them there over ssh, carrying its pane and its machine as `HERDR_PANE_ID` and
`AVATAR_CALLER_HOST`. The same variable reaches a Discord call, whose bridge runs on one machine: `AVATAR_ROOM=MACHINE
avatar open --seat discord`.

Every command between the machines shares one ssh connection, kept open at `~/.ssh/avatar-*` and dropped 15 seconds
after the other machine stops answering.

## Live voice

`avatar open --live` puts the conversation on a cloud speech-to-speech agent: the
[ElevenLabs Agents Platform](https://elevenlabs.io/docs/agents-platform/overview) hears the room microphone and answers
within about a second, so it can listen and speak while work runs. The bridge creates its ElevenLabs agent and hand-off
tool by name on first use and patches them back when their settings drift. It speaks in the ElevenLabs voice of the
floor holder's character, and the room audio streams to ElevenLabs for as long as the conversation stays open. A
session keeps the voice it started with, so when the floor passes to a Servant with another voice the bridge opens a
new session in that voice, tells it to carry on without greeting, and closes the old one. The new session gets no transcript, so it starts
without the earlier turns and asks when it needs them. It speaks the answer to a task the old one asked for.
`avatar-live.service` runs the
bridge inside `avatar-conversation.target` in place of the listener and plays a second copy of the voice into
`AvatarLipSync` so the mouth moves.

The voice does no work itself. When a request needs the machine it delegates, and the bridge asks the session holding
the floor over `a2a send` and reads the task with `a2a status` every two seconds. The task asks the agent to open its
answer with a numbered `LIVE-ANSWER` tag, so that line goes back to the voice as soon as it appears, even while
background work keeps the agent's turn running; a turn that ends untagged gives its last line instead. The voice's
hand-off tool returns at once, and the answer reaches it later as a user message it reads aloud. Every half minute
without an answer the voice hears that the agent is still working, and after five minutes it says no answer came.
Opening claims the floor for the opening pane, and naming another live Servant hands it over as in any conversation,
because the bridge writes each finished turn to the shared transcript: the room's lines as `human`, its own as speaker
`avatar`. In a Discord call the voice speaks through the bot of the agent that holds the floor, so each agent is
heard from the bot it opened with.

## Wake by name

`avatar-wake.service` keeps the default microphone open whenever no avatar conversation owns the room, and closes it
while one runs, because that conversation's own listener then owns the room. Each utterance is transcribed locally by
Hex's Parakeet and kept, with the time it was heard and the source `room`, in the archive at
`$XDG_STATE_HOME/avatar/transcript.sqlite`, read with `avatar transcript` (see "Reading the transcript"). That holds
with no live session too: the utterance matches nobody and is only kept. An archive that cannot be written costs one
`wake.log` line and the wake carries on. One that starts with a greeting and a live Servant's first name or nickname,
such as "hey Voyager, check the build", is delivered to that session's herdr pane or Rex block with `a2a send`, falling
back to `a2a notify` while the session is busy, and the avatar conversation then opens, so the reply continues on
ElevenLabs. A turn sent while the conversation is still opening waits for it, up to 30 seconds. After a clear call such
as "hey", "oi" or "ok", a name also matches by its sound, so "Hey Cersei" reaches Circe; the 10,000 most common words
never match that way. The live sessions come from `a2a list`, one entry per harness session, so a session reachable from both
herdr and Rex still answers to its name. Anyone in the room can say a name, so the prompt marks the speaker as not
verified. It starts with the graphical session, systemd starts it again whenever it ends, and `avatar stop` leaves it
running. `systemctl --user stop avatar-wake.service` turns it off; with the service stopped, `avatar wake --dry-run`
reports matches without delivering or keeping them.

On a Mac the same listener runs as the `com.dotfiles.avatar-wake` launchd agent, logging to
`~/Library/Logs/avatar-wake.log`. It is a rebuild-safe launch agent: a rebuild never unloads it, and when the wake code
changes the rebuild restarts it in place with `launchctl kickstart -k`, because a reload once left it unloaded
overnight. A rebuild that finds it unloaded loads it again. Its machine effects live in
`crates/avatar-cli/src/mac/wake`. `avatar mac microphone` serves a capture page on `127.0.0.1:8771`, opens it in
headless Chrome on the profile `~/.local/share/avatar/wake-browser` and writes the page's frames to stdout in place of
`parec`. The page opens the default input, or the built-in microphone when the default is Bluetooth, which would
otherwise force call-quality sound on everything the Mac plays. Each utterance is transcribed by Hex on the Mac itself,
with Parakeet v3 when that Mac has it and otherwise a model Hex has installed, and kept in that Mac's own archive. A
wake opens the conversation with `avatar open` on the Mac that heard the name, as it does on Linux.

During a conversation the wake reads that conversation's transcript instead of the microphone. Naming another live
Servant by the first or last word of a turn, with or without a greeting, hands the room to it: `addressee.json` in the
avatar runtime directory names the session now addressed and gives it the floor. The conversation is a channel:
`members.json` there holds one cursor per joined session, `avatar open` from a session joins it at the latest line, and
every later line is typed by that machine's wake, as `[voice] [to: NAME] TEXT`, into the joined session it
addresses only, or into every joined session when it is for everyone or unknown, and a session that is running `follow`, `hear` or `ask`
reads it there instead. Any joined session can speak, one at a time; one that never joined is refused. `addressed.jsonl`
records whom the wake judged each line to address, `NAME` being the Servant, `everyone` or `unknown`; a follower waits
up to two seconds for the wake's verdict on a line and prints `unknown` when none comes. The room turning to one session
ends no other session's `follow`. Joining takes no floor, and `avatar close` from a session only leaves, ending that
session's own `follow` with a message: the floor goes to the default holder or is freed, and the conversation ends when
the last session leaves. Silence never ends it. A close from outside any herdr pane or Rex block ends the conversation
outright. The wake opens the conversation as the session it woke, under that session's pane and machine, so the woken
session is its first member and its `avatar close` ends a conversation nobody else joined. A member counts as alive
while its `follow` holds its `heard-NAME.lock` or while `a2a list` lists its pane; joining and leaving drop the members
that are neither, so a session whose harness died never keeps the microphone open, and every member counts as alive when
`a2a list` fails. A session on another machine is a member like any other: every command it forwards carries its pane
and its machine as `HERDR_PANE_ID` and `AVATAR_CALLER_HOST`, `members.json` keeps that machine beside its cursor, and
its pane is looked up in that machine's `a2a list` over ssh, counting as alive while that machine cannot be reached. A
session resumed in another pane keeps its place: within five seconds its machine's wake finds the same harness session
in `a2a list` and moves its membership and the floor. A session outside any herdr pane or Rex block cannot be told from
another, so all of them share one member. `NAME` in the lock file name keeps letters, digits and `-` and writes every
other byte as `_` and two hex digits, so no two members share a lock. Only lines from the room's own microphone prompt a
session; a voice from a meeting moves the room without prompting anyone. The wake judges a turn once it ends: at a line
Smart Turn marks finished, or, after an unfinished line, once the same 0.8 seconds that hold the reply pass with no
newer line and no speech in progress, so a sentence left unfinished before silence is still judged, once.

Two machines close enough to hear the same words must not both answer, and the machine where the named Servant lives
settles that. A wake of its own Servant takes the claim there and then, without asking anyone; the one exception is a
claim another room took last, when that room is asked whether the Servant still talks there, and only if it answered
lately. A wake of a Servant elsewhere waits one second, then asks that Servant's machine once for the claim. It is
refused when another room claimed the Servant within ten seconds, or when a conversation open on that machine heard its
room speak during the utterance, because that conversation already routes the words. Only a duration crosses the
network, never audio or text.

Parakeet cannot be told the names, so the wake also accepts a misheard one, such as "chise hresnade" for Scheherazade,
but only from words that are not ordinary speech: a window of words matches loosely only when none of them is among
the most frequent English and Brazilian Portuguese words of
[FrequencyWords](https://github.com/hermitdave/FrequencyWords), pinned in `ordinary-words.nix`. A wake opens a
conversation for an unverified voice, so without the word lists only an exact name or one that sounds the same wakes.
A Brazilian R at the start of a word sounds like an H, so the key hears "Hama" as Rama. A name heard as ordinary words,
as "Hey Rama" once came out "her mom", still wakes nobody.

A Servant with a long or hard name also answers to the nicknames `NICKNAMES` in
`crates/libraries/avatar-routing/src/names/spoken_names.rs` gives it, such as "Shera" for Scheherazade. A short name
only matches exactly, so its list also holds the spelling Parakeet writes for it, "Shira" for Scheherazade and "Ku" for
Cu, but never an ordinary word such as "Sara", which would wake that Servant on ordinary speech.

`addressee.json` is also the floor every speaking agent shares, in conversations and meetings alike. `avatar command
speak` from a herdr pane or Rex block first claims it under a lock, as `avatar claim-floor` does: the holder speaks at
once, a live holder silences every session that never joined, and otherwise the first live Servant to claim takes it. A
refused claim stops the speech and names the holder. In an open conversation `avatar say` makes the same claim in the
CLI itself before speaking, under the same lock, and a session that never joined gets
`{"status": "withheld", "reason": "floor"}`; that answer does not queue the holder behind it. A session that joined with
`avatar open` speaks without holding the floor, one at a time, with its own character on screen, and the floor stays
with its holder. The claim counts the sessions on the holder's machine and on the caller's machine as live, read with
`avatar wake --sessions` over ssh, so a holder elsewhere still silences the others, and a first claim records the
claimer's machine. A session outside any herdr pane or Rex block is held to no floor. Starting a listener frees the
floor, and without one anyone may speak.

## Meetings

The audio graph starts muted at unity gain, and `avatar start` then runs `avatar audio open`: it attaches the default
microphone and unmutes both inputs, so a meeting that selects `AvatarMicrophone` hears the avatar and the user with no
further step. Nothing reaches a meeting until it selects that source. `avatar audio status` shows ownership, mute and
level state.

When PipeWire restarts, `avatar-audio-recovery.service` starts with `pipewire-pulse.service` and runs
`avatar audio recover`, which rebuilds a mix the restart removed and builds nothing when no mix was started, then
restarts the room microphone. The rebuilt inputs return muted with no microphone attached, so run `avatar audio open`
again during a meeting. An open `avatar follow`, `hear` or `ask` treats the conversation as closed only after it
stays closed for 20 seconds. Speech meant for `AvatarLipSync` or `AvatarMic` fails when that sink is missing instead of
playing on the default output. The Mac owns no PipeWire mix and gets only the 20 second rule.

To use another microphone, run `avatar audio attach SOURCE` before `avatar audio open`. The human and agent mute and
volume controls are independent: `avatar audio mute human 1` silences the user alone, and `avatar audio volume agent 70`
changes the avatar's level on PulseAudio's nonlinear scale. Send other playback to `AvatarMic` with
`PULSE_SINK=AvatarMic paplay --client-name=agent generated.wav`.

`avatar command mode camera` and `mode composite` open the external camera, falling back to the built-in one, and
`mode avatar` releases it. In camera mode the avatar replaces the camera while she speaks, then the camera returns.

A running application may need its own output selector or an explicitly selected PulseAudio sink-input moved to
`AvatarMic`. Setting an environment variable on a second launch does not reroute an existing application instance.
Streams routed to `AvatarMic` stay there: desktop audio switching only moves streams on hardware sinks.
Keep meeting playback on headphones or the normal output; routing meeting playback into the mix creates feedback.
This generic audio route does not expose a voice session's internal audio API or provide an integration for a remote app
whose playback never reaches this computer.

Select `Avatar Cam` as the meeting camera after `avatar start` is ready. The local controls request physical camera
permission; no physical camera is opened at startup. `avatar command mode avatar`, `mode camera` and `mode composite`
request switching and wait for the renderer's result. Camera modes require a locally enabled camera first.
`avatar command capabilities` lists what the avatar can do. `expression NAME [INTENSITY]` sets the face, `gesture NAME`
plays a short gesture, `motion NAME` a full-body clip (`motion stop` ends it), `pose NAME` holds a body pose, `look TARGET` moves the eyes and head, `idle MODE` sets the resting motion,
and `avatar command status` reports the control connection. An unknown name fails with an error. An expression keeps its
brows and eyes during speech while speech owns the mouth; `speak` restores the previous expression when the turn ends.

`avatar command speak "Text" happy` plays to the meeting and to your own output, since a meeting never returns your own
microphone to you, and sends that text to ElevenLabs over a
connection kept open between sentences, with the emotion mapped to a
delivery direction, then plays it into the meeting mix. Character timing shapes the mouth to the spoken vowels. The
default voice is Jessica. If the cloud fails or takes over 15 seconds, the same turn uses the local Kokoro voice
`pf_dora`, which is also female and takes longer to start. Piper speaks only when Kokoro fails too, and every Portuguese
Piper voice is male. A fourth argument of `pf_dora` or a Piper voice from `speech-voices.nix` stays local; any other
fourth argument is an ElevenLabs voice ID. Spoken text goes to ElevenLabs, and a
captured utterance only when Hex fails; transcripts and
video stay on this machine.
Speech from every agent shares one floor: turns run in arrival order, the agent channel opens only for a turn
and returns to its previous mute state, and the command returns when the speech has finished or was cut off.
`avatar command stop-speaking` ends the current turn and drops the waiting ones. Applications playing local audio need
no speech service.

Stop agent playback, mute both channels and switch the meeting application's selected microphone/camera before `avatar stop` removes the
virtual devices. Meeting applications can choose their own fallback device when a selected device disappears.
WirePlumber restores saved volume per client name, so a client saved at zero plays silently into the mix.
Teardown refuses to remove an input sink that still has agent playback connected, keeping the inputs muted so that
playback cannot fall back to speakers. Stop that playback, then run `avatar audio stop` to finish cleanup.
The avatar stop operation releases its camera, owned browser and audio modules, without stopping other applications.

The virtual camera uses [v4l2loopback's exclusive capture mode](https://github.com/v4l2loopback/v4l2loopback), so it appears
as a capture device only while its producer runs. A meeting application may need to refresh its device list.
The renderer sends raw frames to the camera over a local socket at 60 frames per second; JPEG through DevTools capped it
near 54.
The agent audio path is buffered to match the local camera pipeline; the human path stays low latency.
Meeting applications can add their own processing delay, so local alignment is not a guarantee for every remote client.

Audio routing uses PipeWire's [loopback](https://docs.pipewire.org/page_pulse_module_loopback.html) and
[remapped source](https://docs.pipewire.org/page_pulse_module_remap_source.html) modules with explicit endpoints.

Transcription gives each utterance to the running [Hex](https://github.com/anomalyco/hex), which answers in about 0.2
seconds on the Mac and 1.5 on chise, at no cost. Only when Hex fails does the utterance go to ElevenLabs
[Scribe](https://elevenlabs.io/docs/capabilities/speech-to-text), through the key in `~/.secrets/elevenlabs-api-key`, which needs the
Speech to Text permission. Scribe takes about one second, and on room audio it beat Hex's Parakeet and Whisper and
invented nothing in silence; Parakeet ignores a pinned language and Whisper invents "Obrigado."
`RECOGNIZED_TERMS` in `crates/avatar-transcription/src/scribe/keyterms.rs`, the first word of each roster Servant's name, the one the wake listens
for, and its nicknames are sent as
[keyterms](https://elevenlabs.io/docs/eleven-api/guides/how-to/speech-to-text/batch/keyterm-prompting), which add 20%
to the transcription cost and turned "X" and "Eleven Labs" into "Hex" and "ElevenLabs". The full name biases nothing
toward the word people say: with "Hassan-i-Sabbah" as a keyterm, "Hey Hassan" came out as "Hey, what's up?". More than
100 keyterms bills every request as at least 20 seconds, so the names least like ordinary words fill the slots left by
the fixed terms.

`avatar listen start` transcribes what this computer plays as the `meeting` source and the default microphone as the
`human` source into a private transcript under the user runtime directory, and refuses while a desktop conversation is
open. `--microphone SOURCE` names another microphone. Pass `--language CODE` for a meeting in one language: detection
on short clips invents other languages.
The microphone is not echo-cancelled, so wear a headset: a phrase both sources hear within 15 seconds is kept once.
Entries carry a `speaker` name when a voice enrolled with `avatar listen enroll NAME --first N --last M` (at least 3
segments) matches, else null; `avatar listen voices` lists and `avatar listen forget NAME` deletes profiles, stored as
embeddings only.

Capture ends rather than moves when its device disappears, then resumes on the current
default output, so a Bluetooth drop cannot redirect it to a real microphone. `avatar listen read --since N --wait 30`
returns new entries and `avatar listen follow --match NAME` streams them. `avatar listen stop` or `avatar stop` ends
capture. Starting again replaces the transcript. Other people in a call are transcribed by Hex, and by ElevenLabs when Hex fails: tell them.
