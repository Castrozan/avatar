import argparse
import os
import signal
import tempfile
from pathlib import Path

from .google_meet import google_meet
from .reporting import RESULTS, report
from .room import room_and_meeting
from .transcript import BROWSER_DIRECTORY_VARIABLE

MODES = {"room-and-meeting": room_and_meeting, "google-meet": google_meet}
DEFAULT_BROWSER_DIRECTORY = Path.home() / ".config" / "google-chrome"


def interrupt(signal_number, frame):
    raise SystemExit(128 + signal_number)


def install_signal_handlers():
    for signal_number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(signal_number, interrupt)


def parse_arguments():
    parser = argparse.ArgumentParser(description="Live end-to-end check of the transcript archive and meeting mode")
    parser.add_argument("mode", choices=sorted(MODES))
    default = os.environ.get(BROWSER_DIRECTORY_VARIABLE, DEFAULT_BROWSER_DIRECTORY)
    parser.add_argument("--browser-directory", default=default, help="directory holding the DevToolsActivePort file of the Chrome that joins the call as host")
    return parser.parse_args()


def main():
    arguments = parse_arguments()
    install_signal_handlers()
    try:
        with tempfile.TemporaryDirectory(prefix="avatar-live-check-") as directory:
            MODES[arguments.mode](directory, arguments)
    except Exception as failure:
        report("run", False, f"{type(failure).__name__}: {failure}")
    return 0 if RESULTS and all(RESULTS) else 1
