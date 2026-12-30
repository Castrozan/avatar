import json
import sys

import past_calls
import past_lines

INPUTS = 2000
LINES = 1000


def main() -> None:
    lines = list(past_lines.inputs())[-LINES:]
    calls = past_calls.inputs(INPUTS - len(lines))
    for past in [*lines, *calls]:
        json.dump(past, sys.stdout, ensure_ascii=False)
        print()


if __name__ == "__main__":
    main()
