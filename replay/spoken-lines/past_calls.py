import bisect
import re
import subprocess
from pathlib import Path

from past_lines import HELD_KEYS, HOME, log_events, machine, seconds

SESSIONS = HOME / ".claude/projects"
SERVANT = r"\\nServant: [^\\\"]{2,40}? - "
OTHER_LINES = 200
LINES_BEFORE = 8
CONTEXT_SECONDS = 120
GREETING = re.compile(r"^\W*(hey|hei|hi|hello|ok|okay|oi|ola|olá|ei|e aí)\b", re.IGNORECASE)
NAMED = ("wake ", "Ignored wake: ")
UNNAMED = ("Ignored wake: no unique live servant named", "Ignored wake: empty transcript")


def first_moment(path: Path) -> float | None:
    with open(path, errors="replace") as session:
        for line in session:
            if found := re.search(r'"timestamp":"([^"]+)"', line):
                return seconds(found[1])
    return None


def servants_by_time() -> list[tuple[float, float, str]]:
    found = subprocess.run(
        ["rg", "--only-matching", "--with-filename", "--null", "--no-line-number",
         "--max-count=1", "--glob=*.jsonl", "--glob=!**/subagents/**", SERVANT, str(SESSIONS)],
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    ).stdout
    lived = {}
    for row in found.splitlines():
        path, matched = row.split("\0")
        lived.setdefault(path, matched.split("Servant: ")[1].removesuffix(" - "))
    windows = []
    for path, servant in lived.items():
        started = first_moment(Path(path))
        if started is not None:
            windows.append((started, Path(path).stat().st_mtime, servant))
    return windows


def heard_lines() -> list[dict]:
    lines = []
    waiting = False
    for event in log_events():
        if isinstance(event, str):
            if waiting and event.startswith(NAMED):
                lines[-1]["named"] |= not event.startswith(UNNAMED)
                waiting = False
        elif event.get("phase") != "wake":
            continue
        elif "audio_seconds" in event:
            ended = seconds(event["timestamp"])
            waiting = bool(event["text"].strip())
            if waiting:
                lines.append({
                    "text": event["text"],
                    "started": ended - event["audio_seconds"],
                    "ended": ended,
                    "keys": [],
                    "held_for": 0.0,
                    "named": False,
                })
        elif event.get("decision") == "addressing" and waiting:
            lines[-1]["named"] = True
            if held := HELD_KEYS.search(" ".join(event.get("observations") or [])):
                lines[-1] |= {"keys": held[1].split("+"), "held_for": float(held[2])}
    return lines


def chosen(lines: list[dict], limit: int) -> list[int]:
    named, greeted, others = [], [], []
    for index, line in enumerate(lines):
        if line["named"]:
            named.append(index)
        elif GREETING.match(line["text"]):
            greeted.append(index)
        else:
            others.append(index)
    first_choice = [*others[-OTHER_LINES:], *greeted, *named]
    return sorted(first_choice[-limit:])


def inputs(limit: int):
    lines, windows, here = heard_lines(), servants_by_time(), machine()
    ends = [line["ended"] for line in lines]
    for index in chosen(lines, limit):
        line = lines[index]
        opened = bisect.bisect_left(ends, line["ended"] - CONTEXT_SECONDS)
        yield {
            **here,
            "present": sorted({
                servant for started, ended, servant in windows
                if started <= line["ended"] <= ended
            }),
            "heard": lines[max(opened, index - LINES_BEFORE) : index + 1],
        }
