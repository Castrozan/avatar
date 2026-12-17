import tempfile
from datetime import datetime
from pathlib import Path

from .pulse import CALL_SINK, MICROPHONE, MICROPHONE_PIPE, audio_rig, check_wake_follows_default_source, wake_capture_on
from .reporting import now_rfc3339, report
from .speech import ROOM_AND_MEETING_SCRIPTS, SCRIPTS, play, prepare_speech
from .transcript import check_line, check_meeting_start, check_meeting_stop, check_services_active, inside_meeting, notes_command_exists, outside_any_meeting, refuse_while_listening, running_meeting, transcript
from .wer import distinctive_word

LANGUAGE = "en"
SERVICES = ("avatar-wake.service", "hex.service")
ROOM_LINE_SECONDS = 60
MEETING_LINE_SECONDS = 90


def check_room_line_without_meeting(files, started_at):
    play(files["room_before"], MICROPHONE_PIPE)
    arguments = ["--since", started_at, "--source", "room"]
    return check_line("room_line_without_meeting", "room_before", arguments, ROOM_LINE_SECONDS, outside_any_meeting)


def play_the_call(files):
    play(files["remote_a"], CALL_SINK)
    play(files["remote_b"], CALL_SINK)
    play(files["user_in_meeting"], MICROPHONE_PIPE)


def check_meeting_lines(meeting, files):
    play_the_call(files)
    scope = ["--meeting", "latest"]
    accept = inside_meeting(meeting.identifier())
    remote_a = check_line("meeting_remote_voice_a", "remote_a", [*scope, "--source", "meeting"], MEETING_LINE_SECONDS, accept)
    remote_b = check_line("meeting_remote_voice_b", "remote_b", [*scope, "--source", "meeting"], MEETING_LINE_SECONDS, accept)
    check_line("meeting_user_voice_on_microphone", "user_in_meeting", [*scope, "--source", "human"], MEETING_LINE_SECONDS, accept)
    speakers = [line.get("speaker") if line else None for line in (remote_a, remote_b)]
    report("meeting_remote_speakers_differ", all(speakers) and speakers[0] != speakers[1], {"speakers": speakers})


def check_room_after_meeting(files, stopped_at, room_before):
    wake_capture_on(MICROPHONE, 30)
    play(files["room_after"], MICROPHONE_PIPE)
    arguments = ["--since", stopped_at, "--source", "room"]
    room_after = check_line("room_line_after_meeting", "room_after", arguments, ROOM_LINE_SECONDS, outside_any_meeting)
    members = {line["id"] for line in transcript("--meeting", "latest")}
    outsiders = {line["id"] for line in (room_before, room_after) if line}
    report("room_lines_not_in_meeting", not members & outsiders, {"meeting_line_ids": sorted(members), "room_line_ids": sorted(outsiders)})


def check_search(room_before):
    if room_before is None:
        return report("search_finds_spoken_word", False, "the line to search for was never heard")
    word = distinctive_word(SCRIPTS["room_before"][1], room_before["text"])
    found = transcript("--search", word, "--since", "15m")
    report("search_finds_spoken_word", room_before["id"] in {line["id"] for line in found}, {"word": word, "returned": len(found)})


def check_notes_removed():
    report("notes_command_removed", not notes_command_exists())


def room_and_meeting(directory, arguments):
    if not check_services_active(SERVICES):
        return
    refuse_while_listening()
    files = prepare_speech(Path(directory), ROOM_AND_MEETING_SCRIPTS)
    started_at = now_rfc3339(-2)
    with audio_rig(), tempfile.TemporaryDirectory(prefix="avatar-live-check-no-browser-") as no_browser:
        check_wake_follows_default_source()
        room_before = check_room_line_without_meeting(files, started_at)
        with running_meeting(f"live-check {datetime.now():%Y-%m-%d %H:%M:%S}", LANGUAGE, no_browser) as meeting:
            if check_meeting_start(meeting):
                check_meeting_lines(meeting, files)
            stopped_at = now_rfc3339(-1)
            check_meeting_stop(meeting)
        check_room_after_meeting(files, stopped_at, room_before)
    check_search(room_before)
    check_notes_removed()
