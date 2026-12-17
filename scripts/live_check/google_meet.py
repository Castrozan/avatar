import contextlib
from datetime import datetime
from pathlib import Path

from .desktop import connected_browser, consent_while, desktop_restored, devtools_endpoint
from .meet import GUEST_NAME, enable_captions, guest_in_call, hosted_call, unmute_guest_microphone
from .pulse import GUEST_SINK, audio_rig, chrome_inputs, route_new_chrome_inputs_to_guest
from .reporting import report, wait_for
from .room import SERVICES
from .speech import SCRIPTS, play, prepare_speech
from .transcript import MAXIMUM_WORD_ERROR_RATE, await_line, check_meeting_start, check_meeting_stop, check_services_active, inside_meeting, refuse_while_listening, running_meeting

GUEST_LINE_SECONDS = 45
GUEST_ATTEMPTS = 3


def host_page_attached(devtools, host):
    return any(target["targetId"] == host.page.target_id and target["attached"] for target in devtools.targets())


def attach_meeting_to_host(devtools, host, meeting, port):
    host.page.detach()
    attached = consent_while(port, lambda: host_page_attached(devtools, host))
    host.page.attach()
    report("meeting_attached_to_host_page", attached and check_meeting_start(meeting))


def route_guest_microphone(devtools, guest):
    known = chrome_inputs()
    unmute_guest_microphone(devtools, guest)
    routed = wait_for(lambda: route_new_chrome_inputs_to_guest(known), 20, interval=1.0)
    live = wait_for(guest.microphone_live, 20, interval=1.0)
    route_new_chrome_inputs_to_guest(known)
    report("guest_microphone_routed_to_guest_voice", bool(routed) and bool(live), {"inputs": sorted(routed or []), "microphone_live": bool(live)})


def hear_guest(meeting, key, file):
    scope = ["--meeting", "latest", "--source", "meeting"]
    outcome = (1.0, None)
    for _ in range(GUEST_ATTEMPTS):
        play(file, GUEST_SINK)
        outcome = await_line(SCRIPTS[key][1], scope, GUEST_LINE_SECONDS, inside_meeting(meeting.identifier()))
        if outcome[1] is not None:
            break
    return outcome


def check_guest_line(meeting, key, file):
    rate, line = hear_guest(meeting, key, file)
    heard = line is not None and rate <= MAXIMUM_WORD_ERROR_RATE
    report("guest_line_heard_in_meeting", heard, {"word_error_rate": round(rate, 3), "line": line})
    speaker = line and line.get("speaker")
    source = line and line.get("speaker_source")
    report("guest_line_named_by_captions", heard and speaker == GUEST_NAME and source == "captions", {"speaker": speaker, "speaker_source": source, "expected": GUEST_NAME})


def run_call(stack, devtools, host, directory, browser_directory):
    language = host.language()
    key = f"guest_{language}"
    files = prepare_speech(Path(directory), (key,))
    report("host_captions_on", enable_captions(host), {"language": language})
    title = f"live-check {datetime.now():%Y-%m-%d %H:%M:%S}"
    meeting = stack.enter_context(running_meeting(title, language, browser_directory))
    attach_meeting_to_host(devtools, host, meeting, devtools_endpoint(browser_directory)[0])
    with guest_in_call(devtools, host, GUEST_NAME) as guest:
        route_guest_microphone(devtools, guest)
        check_guest_line(meeting, key, files[key])
    check_meeting_stop(meeting)


def google_meet(directory, arguments):
    if not check_services_active(SERVICES):
        return
    refuse_while_listening()
    with contextlib.ExitStack() as stack:
        stack.enter_context(desktop_restored())
        stack.enter_context(audio_rig())
        devtools = stack.enter_context(connected_browser(arguments.browser_directory))
        host = stack.enter_context(hosted_call(devtools))
        run_call(stack, devtools, host, directory, arguments.browser_directory)
