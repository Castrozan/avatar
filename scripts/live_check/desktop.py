import contextlib
import json
import re
import threading
from pathlib import Path

from .devtools import DevTools
from .reporting import CheckFailure, run, wait_for

ALLOW_OFFSET_FROM_CENTER = 160
ALLOW_OFFSET_FROM_TOP_WITH_TABS = 276
ALLOW_OFFSET_FROM_TOP_WITHOUT_TABS = 232
TABBED_WINDOW_TITLE_ENDING = "Google Chrome"
CONSENT_PERIOD_SECONDS = 2.0


def hyprland(*arguments):
    return json.loads(run(["hyprctl", "-j", *arguments]).stdout)


def listening_process(port):
    listing = run(["ss", "-ltnpH", f"sport = :{port}"]).stdout
    match = re.search(r"pid=(\d+)", listing)
    return int(match.group(1)) if match else None


def browser_window(port):
    process = listening_process(port)
    windows = [window for window in hyprland("clients") if window["pid"] == process and window["mapped"]]
    return min(windows, key=lambda window: window["focusHistoryID"], default=None)


def focus(window):
    run(["hyprctl", "dispatch", "focuswindow", f"address:{window['address']}"])


def allow_offset_from_top(window):
    tabbed = window["title"].endswith(TABBED_WINDOW_TITLE_ENDING)
    return ALLOW_OFFSET_FROM_TOP_WITH_TABS if tabbed else ALLOW_OFFSET_FROM_TOP_WITHOUT_TABS


def click_allow(window):
    horizontal = window["at"][0] + window["size"][0] // 2 + ALLOW_OFFSET_FROM_CENTER
    vertical = window["at"][1] + allow_offset_from_top(window)
    run(["hypruse", "pointer", "click", str(horizontal), str(vertical)])


def consent_until(done, port):
    while not done.wait(CONSENT_PERIOD_SECONDS):
        window = browser_window(port)
        if window:
            focus(window)
            click_allow(window)


@contextlib.contextmanager
def consenting_to_remote_debugging(port):
    done = threading.Event()
    thread = threading.Thread(target=consent_until, args=(done, port), daemon=True)
    thread.start()
    try:
        yield done
    finally:
        done.set()
        thread.join(15)


@contextlib.contextmanager
def desktop_restored():
    active = hyprland("activewindow").get("address")
    cursor = hyprland("cursorpos")
    try:
        yield
    finally:
        if active:
            run(["hyprctl", "dispatch", "focuswindow", f"address:{active}"])
        run(["hyprctl", "dispatch", "movecursor", str(cursor["x"]), str(cursor["y"])])


def devtools_endpoint(browser_directory):
    active_port = Path(browser_directory) / "DevToolsActivePort"
    if not active_port.exists():
        raise CheckFailure(f"{active_port} does not exist: enable remote debugging in the browser")
    port, path = active_port.read_text().split()[:2]
    return int(port), path


@contextlib.contextmanager
def connected_browser(browser_directory):
    port, path = devtools_endpoint(browser_directory)
    with consenting_to_remote_debugging(port):
        devtools = DevTools(f"ws://127.0.0.1:{port}{path}", 60)
    try:
        yield devtools
    finally:
        devtools.call("Browser.resetPermissions")
        devtools.close()


def consent_while(port, done_when):
    with consenting_to_remote_debugging(port):
        return wait_for(done_when, 60, interval=1.0)
