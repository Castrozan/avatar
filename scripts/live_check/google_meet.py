import contextlib
from datetime import datetime
from pathlib import Path

from .desktop import connected_browser, consent_while, desktop_restored, devtools_endpoint, listening_process
from .meet import enable_captions, hosted_call, second_tab_in_call
from .pulse import GUEST_SINK, audio_rig, chrome_inputs, chrome_outputs, chrome_outputs_on_call, route_new_chrome_inputs_to_guest, route_new_chrome_outputs_off_call
from .reporting import report, wait_for
from .room import SERVICES
from .speech import SCRIPTS, start_playing, prepare_speech
from .transcript import MAXIMUM_WORD_ERROR_RATE, check_meeting_listed, check_meeting_start, check_meeting_stop, check_services_active, configured_browser_directory, inside_meeting, refuse_while_listening, running_meeting, transcript
from .wer import best_match

LINE_SECONDS = 45
ATTEMPTS = 3
ATTRIBUTION_SECONDS = 30
SCOPE = ["--meeting", "latest", "--source", "meeting"]


def host_page_attached(devtools, host):
    return any(target["targetId"] == host.page.target_id and target["attached"] for target in devtools.targets())


def attach_meeting_to_host(devtools, host, meeting, port):
    host.page.detach()
    attached = consent_while(port, lambda: host_page_attached(devtools, host))
    host.page.attach()
    report("meeting_attached_to_host_page", attached and check_meeting_start(meeting))


def route_second_tab_microphone(second, browser_process, known_inputs):
    routed = wait_for(lambda: route_new_chrome_inputs_to_guest(browser_process, known_inputs), 20, interval=1.0)
    live = wait_for(second.microphone_live, 20, interval=1.0)
    route_new_chrome_inputs_to_guest(browser_process, known_inputs)
    report("second_tab_microphone_routed_to_guest_voice", bool(routed) and bool(live), {"inputs": sorted(routed or []), "microphone_live": bool(live)})


def hear_second_tab(host, meeting, key, file, browser_process, known_outputs):
    names = set()
    outcome = {"rate": 1.0, "line": None}

    def heard():
        route_new_chrome_outputs_off_call(browser_process, known_outputs)
        names.update(host.caption_speakers())
        outcome["rate"], outcome["line"] = best_match(SCRIPTS[key][1], transcript(*SCOPE))
        line = outcome["line"]
        return line is not None and outcome["rate"] <= MAXIMUM_WORD_ERROR_RATE and inside_meeting(meeting.identifier())(line)

    for _ in range(ATTEMPTS):
        playback = start_playing(file, GUEST_SINK)
        try:
            if wait_for(heard, LINE_SECONDS, interval=1.0):
                break
        finally:
            playback.terminate()
            playback.wait()
    return outcome["rate"], outcome["line"], names


def await_caption_attribution(line):
    current = {"line": line}

    def attributed():
        current["line"] = next((candidate for candidate in transcript(*SCOPE) if candidate["id"] == line["id"]), line)
        return current["line"].get("speaker_source") == "captions"

    wait_for(attributed, ATTRIBUTION_SECONDS, interval=2.0)
    return current["line"]


def check_second_tab_line(host, meeting, key, file, browser_process, known_outputs):
    rate, line, names = hear_second_tab(host, meeting, key, file, browser_process, known_outputs)
    heard = line is not None and rate <= MAXIMUM_WORD_ERROR_RATE
    line = await_caption_attribution(line) if heard else line
    report("second_tab_line_heard_in_meeting", heard, {"word_error_rate": round(rate, 3), "line": line})
    speaker = line and line.get("speaker")
    source = line and line.get("speaker_source")
    named = heard and speaker in names and source == "captions"
    report("second_tab_line_named_by_captions", named, {"speaker": speaker, "speaker_source": source, "caption_names_on_host_page": sorted(names)})
    leaked = chrome_outputs_on_call(browser_process) - known_outputs
    report("second_tab_audio_kept_off_call_sink", not leaked, {"leaked_streams": sorted(leaked)})


def run_call(stack, devtools, host, directory, arguments):
    port = devtools_endpoint(arguments.browser_directory or configured_browser_directory())[0]
    browser_process = listening_process(port)
    language = host.language()
    key = f"guest_{language}"
    files = prepare_speech(Path(directory), (key,))
    report("host_captions_on", enable_captions(host), {"language": language})
    title = f"live-check {datetime.now():%Y-%m-%d %H:%M:%S}"
    meeting = stack.enter_context(running_meeting(title, language, arguments.browser_directory))
    attach_meeting_to_host(devtools, host, meeting, port)
    known_inputs, known_outputs = chrome_inputs(browser_process), chrome_outputs(browser_process)
    with second_tab_in_call(devtools, host) as second:
        route_second_tab_microphone(second, browser_process, known_inputs)
        check_second_tab_line(host, meeting, key, files[key], browser_process, known_outputs)
    check_meeting_stop(meeting)
    check_meeting_listed(meeting)
    return second


def page_targets(devtools):
    return {target["targetId"] for target in devtools.targets() if target["type"] == "page"}


def check_call_left_and_tabs_closed(devtools, tabs_before, host, second):
    closed = wait_for(lambda: page_targets(devtools) == tabs_before, 15, interval=1.0)
    report("call_left_and_tabs_closed", bool(closed) and host.left and second.left, {"host_left": host.left, "second_tab_left": second.left, "tabs_not_in_original_set": sorted(page_targets(devtools) ^ tabs_before)})


def google_meet(directory, arguments):
    if not check_services_active(SERVICES):
        return
    refuse_while_listening()
    with contextlib.ExitStack() as stack:
        stack.enter_context(desktop_restored())
        stack.enter_context(audio_rig())
        devtools = stack.enter_context(connected_browser(arguments.browser_directory or configured_browser_directory()))
        tabs_before = page_targets(devtools)
        with hosted_call(devtools) as host:
            second = run_call(stack, devtools, host, directory, arguments)
        check_call_left_and_tabs_closed(devtools, tabs_before, host, second)
