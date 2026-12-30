import collections
import datetime
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import past_lines

BUILDS = Path.home() / ".cache/avatar-spoken-lines"
USAGE = "usage: compare_with_model.py OLD_COMMIT NEW_COMMIT [LATEST_LINES]"


def built(commit: str, side: str, directory: Path) -> Path:
    version = directory / side
    version.mkdir()
    archive = subprocess.run(
        ["git", "archive", commit], stdout=subprocess.PIPE, check=True
    )
    subprocess.run(["tar", "-xf", "-"], cwd=version, input=archive.stdout, check=True)
    subprocess.run(
        ["python3", "replay/spoken-lines/prepare.py"],
        cwd=version,
        env={**os.environ, "REPLAY_CACHE": str(BUILDS)},
        check=True,
    )
    return version / "spoken-lines"


def outcomes(program: Path, model: str, lines: list[dict]) -> list[str]:
    asked = "".join(json.dumps(line) + "\n" for line in lines)
    answered = subprocess.run(
        [program, model], input=asked, stdout=subprocess.PIPE, text=True, check=True
    )
    return [
        json.loads(answer)["line"]["verdict"] for answer in answered.stdout.splitlines()
    ]


def main() -> None:
    if len(sys.argv) not in (3, 4):
        sys.exit(USAGE)
    old, new = sys.argv[1:3]
    latest = int(sys.argv[3]) if len(sys.argv) == 4 else 200
    configuration = json.loads(past_lines.CONFIGURATION.read_text())
    model = configuration.get("decisions", {}).get("local_url")
    if not model:
        sys.exit("this machine has no local decision model, and speech stays off the cloud")
    lines = list(past_lines.inputs())[-latest:]
    with tempfile.TemporaryDirectory() as directory:
        programs = [
            built(commit, side, Path(directory))
            for commit, side in ((old, "before"), (new, "after"))
        ]
        before, after = [outcomes(program, model, lines) for program in programs]
    changes = collections.defaultdict(list)
    for line, was, is_now in zip(lines, before, after, strict=True):
        if was != is_now:
            spoken = datetime.datetime.fromtimestamp(line["lines"][-1]["ended"])
            changes[was, is_now].append(f"{spoken:%Y-%m-%d %H:%M:%S}")
    print(f"{len(lines)} lines, {sum(map(len, changes.values()))} with another outcome")
    for (was, is_now), times in changes.items():
        print(f"{was} -> {is_now}: {len(times)}, spoken at {', '.join(times)}")


if __name__ == "__main__":
    main()
