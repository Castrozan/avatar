import datetime
import json
import re
import sqlite3
from pathlib import Path

HOME = Path.home()
STATE = HOME / ".local/state/avatar"
CONFIGURATION = HOME / ".config/avatar/config.json"
TRANSCRIPT = STATE / "transcript.sqlite"
DICTATIONS = HOME / ".blood-hex/history.sqlite"
LOGS = ("wake.log.2", "wake.log.1", "wake.log")

LINES_BEFORE = 12
DICTATION_WINDOW_SECONDS = 600
TURN_SETTLE_SECONDS = 0.8
SAME_END_SECONDS = 0.5
SPOKEN_WORDS_PER_SECOND = 2.5
APP_NAMES = {"com.superlogical.rex": "the Rex terminal", "": "another app"}
STRANGER = "The voice is not one the room knows"

WOKEN = re.compile(r"^Wake (.+?) at (\S+?)[,:]?(?:\s|$)")
TOLD = re.compile(r"^Told (\S+) line (\d+) by ")
HELD_KEYS = re.compile(r"held (.+) down for ([\d.]+) of the ([\d.]+) s")


def seconds(stamp: str) -> float:
    return datetime.datetime.fromisoformat(stamp).timestamp()


def read_only(path: Path) -> sqlite3.Connection:
    return sqlite3.connect(f"file:{path}?mode=ro", uri=True)


def log_events():
    for name in LOGS:
        path = STATE / name
        if not path.exists():
            continue
        with open(path, errors="replace") as log:
            for line in log:
                if not line.startswith("{"):
                    yield line.rstrip("\n")
                    continue
                try:
                    yield json.loads(line)
                except ValueError:
                    continue


def recorded_answer(decision: dict) -> dict | None:
    verdict = decision.get("verdict")
    if verdict == "candidate":
        return {"choice": decision["choice"]}
    if verdict in ("nobody", "keep"):
        return {"choice": "nobody" if verdict == "nobody" else "holder"}
    return None


def signals(decision: dict) -> dict:
    noticed = " ".join(decision.get("observations") or [])
    held = HELD_KEYS.search(noticed)
    return {
        "stranger": STRANGER in noticed,
        "keys": held[1].split("+") if held else [],
        "held_for": float(held[2]) if held else 0.0,
        "spoke_for": float(held[3]) if held else 0.0,
    }


def fragment(record: dict) -> dict:
    heard_at = seconds(record["timestamp"])
    return {
        "sequence": record["sequence"],
        "source": record["source"],
        "speaker": record["speaker"],
        "text": record["text"],
        "started": None,
        "ended": record["speech_ended"] or heard_at,
        "heard_at": heard_at,
        "finished": record["turn_finished"],
        "holder": None,
        "answer": None,
        **signals({}),
    }


def conversations() -> tuple[list[list[dict]], list[dict]]:
    found, current, by_sequence, replies = [], [], {}, []
    names_of_panes, holder = {}, None
    for event in log_events():
        if isinstance(event, str):
            if woken := WOKEN.match(event):
                holder = woken[1]
                names_of_panes[woken[2]] = holder
            elif (told := TOLD.match(event)) and told[1] in names_of_panes:
                holder = names_of_panes[told[1]]
                if int(told[2]) in by_sequence:
                    by_sequence[int(told[2])]["holder"] = holder
        elif event.get("servant") and event.get("pane"):
            holder = event["servant"]
            names_of_panes[event["pane"]] = holder
        elif event.get("phase") == "speech":
            if event.get("text") and event.get("pane") in names_of_panes:
                servant = names_of_panes[event["pane"]]
                replies.append(
                    {"at": event["invoked"], "servant": servant, "text": event["text"]}
                )
        elif "segment_closed" in event:
            line = fragment(event)
            if current and line["sequence"] <= current[-1]["sequence"]:
                current, by_sequence = [], {}
            if not current:
                found.append(current)
            line["holder"] = holder
            current.append(line)
            by_sequence[line["sequence"]] = line
        elif event.get("decision") == "addressing" and event.get("phase") == "conversation":
            if line := by_sequence.get(event.get("sequence")):
                line["answer"] = recorded_answer(event)
                line.update(signals(event))
    return found, replies


def give_start_times(lines: list[dict]) -> None:
    with read_only(TRANSCRIPT) as transcript:
        spoken = transcript.execute(
            "select started_at, ended_at, text from utterances where source != 'room'"
        ).fetchall()
    starts = {}
    for started, ended, text in spoken:
        starts.setdefault(text.strip(), []).append((started, ended))
    for line in lines:
        near = [
            started
            for started, ended in starts.get(line["text"].strip(), [])
            if abs(ended - line["ended"]) <= SAME_END_SECONDS
        ]
        guessed = line["ended"] - len(line["text"].split()) / SPOKEN_WORDS_PER_SECOND
        line["started"] = near[0] if near else guessed


def continues(turn: dict, line: dict) -> bool:
    return (
        not turn["finished"]
        and (turn["source"], turn["speaker"]) == (line["source"], line["speaker"])
        and line["started"] <= turn["heard_at"] + TURN_SETTLE_SECONDS
    )


def joined_turns(lines: list[dict]) -> list[dict]:
    turns = []
    for line in lines:
        if turns and continues(turns[-1], line):
            earlier = turns[-1]
            text = f"{earlier['text']} {line['text']}".strip()
            turns[-1] = {**line, "text": text, "started": earlier["started"]}
        else:
            turns.append(line)
    return turns


def dictations() -> list[dict]:
    if not DICTATIONS.exists():
        return []
    with read_only(DICTATIONS) as history:
        rows = history.execute(
            "select created_ms / 1000.0, duration_ms / 1000.0, app_bundle, raw_text"
            " from transcripts order by created_ms"
        ).fetchall()
    return [
        {
            "started": ended - lasted,
            "ended": ended,
            "app": APP_NAMES.get(app or "", app),
            "text": text,
        }
        for ended, lasted, app, text in rows
    ]


def machine() -> dict:
    configuration = json.loads(CONFIGURATION.read_text())
    return {
        "machine": configuration["machine"]["name"],
        "ordinary_words": ":".join(configuration["assets"]["ordinary_words"]),
    }


def day_of(line: dict) -> datetime.date:
    return datetime.date.fromtimestamp(line["ended"])


def with_what_came_before(turns: list[dict], index: int) -> list[dict]:
    first = max(0, index - LINES_BEFORE)
    last_recognized = [
        turn for turn in turns[:first]
        if turn["speaker"] and (turn["answer"] or {}).get("choice") != "nobody"
    ][-1:]
    return [*last_recognized, *turns[first : index + 1]]


def inputs():
    found, replies = conversations()
    give_start_times([line for lines in found for line in lines])
    turns_of = [
        [turn for turn in joined_turns(lines) if turn["holder"]] for lines in found
    ]
    present = {}
    for turns in turns_of:
        for turn in turns:
            present.setdefault(day_of(turn), set()).add(turn["holder"])
    here = machine()
    dictated = dictations()
    for turns in turns_of:
        for index, turn in enumerate(turns):
            lines = with_what_came_before(turns, index)
            opened = lines[0]["started"] - DICTATION_WINDOW_SECONDS
            yield {
                **here,
                "present": sorted(present[day_of(turn)]),
                "dictations": [
                    dictation
                    for dictation in dictated
                    if opened < dictation["ended"] < turn["ended"]
                ],
                "replies": [
                    reply for reply in replies if opened < reply["at"] < turn["ended"]
                ],
                "lines": lines,
            }
