import contextlib
import json
import os
import signal
import subprocess
import threading
from pathlib import Path

from .reporting import CheckFailure, report, run, wait_for
from .speech import SCRIPTS
from .wer import best_match

MAXIMUM_WORD_ERROR_RATE = 0.3
BROWSER_DIRECTORY_VARIABLE = "AVATAR_MEETING_BROWSER_DIRECTORY"
DEFAULT_BROWSER_DIRECTORY = Path.home() / ".config" / "google-chrome"


def configured_browser_directory():
    meeting = json.loads(run(["avatar", "config"]).stdout).get("meeting") or {}
    return meeting.get("browser_directory") or DEFAULT_BROWSER_DIRECTORY


def meeting_environment(browser_directory):
    if browser_directory is None:
        return dict(os.environ)
    return {**os.environ, BROWSER_DIRECTORY_VARIABLE: str(browser_directory)}


def parse_event(line):
    try:
        event = json.loads(line)
    except json.JSONDecodeError:
        return {"raw": line.strip()}
    return event if isinstance(event, dict) else {"raw": line.strip()}


class MeetingProcess:
    def __init__(self, title, language, browser_directory):
        self.events = []
        self.started = threading.Event()
        self.process = subprocess.Popen(
            ["avatar", "meeting", "start", "--title", title, "--language", language],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            start_new_session=True,
            env=meeting_environment(browser_directory),
        )
        threading.Thread(target=self.collect, daemon=True).start()

    def collect(self):
        for line in self.process.stdout:
            event = parse_event(line)
            self.events.append(event)
            if event.get("meeting") == "started":
                self.started.set()

    def identifier(self):
        return next(event["id"] for event in self.events if event.get("meeting") == "started")

    def exited(self, timeout):
        try:
            self.process.wait(timeout)
        except subprocess.TimeoutExpired:
            return False
        return True

    def stop(self):
        stopped = run(["avatar", "meeting", "stop"], timeout=60)
        return stopped.returncode, self.exited(30)

    def ensure_ended(self):
        if self.process.poll() is None:
            with contextlib.suppress(subprocess.TimeoutExpired):
                run(["avatar", "meeting", "stop"], timeout=60)
        for signal_number in (signal.SIGTERM, signal.SIGKILL):
            if not self.exited(15):
                os.killpg(self.process.pid, signal_number)


@contextlib.contextmanager
def running_meeting(title, language, browser_directory):
    meeting = MeetingProcess(title, language, browser_directory)
    try:
        yield meeting
    finally:
        meeting.ensure_ended()


def transcript(*arguments):
    completed = run(["avatar", "transcript", *arguments, "--limit", "500"], timeout=60)
    if completed.returncode != 0:
        raise CheckFailure(f"avatar transcript {' '.join(arguments)}: {completed.stderr.strip()}")
    return [json.loads(line) for line in completed.stdout.splitlines() if line.strip()]


def notes_command_exists():
    return run(["avatar", "notes", "--help"]).returncode == 0


def conversation_or_meeting_running():
    return json.loads(run(["avatar", "listen", "status"]).stdout).get("listening") is True


def await_line(script, arguments, timeout, accept):
    outcome = {"rate": 1.0, "line": None}

    def found():
        outcome["rate"], outcome["line"] = best_match(script, transcript(*arguments))
        return outcome["line"] is not None and outcome["rate"] <= MAXIMUM_WORD_ERROR_RATE and accept(outcome["line"])

    wait_for(found, timeout)
    return outcome["rate"], outcome["line"]


def check_line(name, key, arguments, timeout, accept=lambda line: True):
    rate, line = await_line(SCRIPTS[key][1], arguments, timeout, accept)
    passed = line is not None and rate <= MAXIMUM_WORD_ERROR_RATE and accept(line)
    report(name, passed, {"word_error_rate": round(rate, 3), "line": line})
    return line


def outside_any_meeting(line):
    return "meeting" not in line


def inside_meeting(identifier):
    return lambda line: line.get("meeting") == identifier


def check_services_active(services):
    states = {service: run(["systemctl", "--user", "is-active", service]).stdout.strip() for service in services}
    return report("services_active", all(state == "active" for state in states.values()), states)


def refuse_while_listening():
    if conversation_or_meeting_running():
        report("nothing_already_running", False, run(["avatar", "listen", "status"]).stdout.strip())
        raise SystemExit(2)


def check_meeting_stop(meeting):
    code, exited = meeting.stop()
    return report("meeting_stopped", code == 0 and exited, {"stop_exit_code": code, "start_process_ended": exited})


def check_meeting_listed(meeting):
    listed = run(["avatar", "meeting", "list"], timeout=60)
    entries = [parse_event(line) for line in listed.stdout.splitlines() if line.strip()]
    entry = next((entry for entry in entries if entry.get("id") == meeting.identifier()), None)
    application = entry.get("application") if entry else None
    report("meeting_listed_with_application", listed.returncode == 0 and isinstance(application, str) and bool(application), {"entry": entry})


def check_meeting_start(meeting):
    started = meeting.started.wait(60)
    first = meeting.events[0] if meeting.events else None
    report("meeting_started", started and first.get("meeting") == "started", {"first_event": first})
    return started
