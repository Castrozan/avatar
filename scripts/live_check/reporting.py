import json
import subprocess
import time
from datetime import datetime, timedelta, timezone

RESULTS = []


class CheckFailure(Exception):
    pass


def report(check, passed, detail=None):
    RESULTS.append(bool(passed))
    print(json.dumps({"check": check, "passed": bool(passed), "detail": detail}), flush=True)
    return bool(passed)


def run(arguments, timeout=30, environment=None):
    return subprocess.run(arguments, capture_output=True, text=True, timeout=timeout, check=False, env=environment)


def now_rfc3339(offset_seconds=0):
    moment = datetime.now(timezone.utc) + timedelta(seconds=offset_seconds)
    return moment.isoformat(timespec="seconds")


def wait_for(find, timeout, interval=2.0):
    deadline = time.monotonic() + timeout
    while True:
        found = find()
        if found or time.monotonic() >= deadline:
            return found
        time.sleep(interval)
