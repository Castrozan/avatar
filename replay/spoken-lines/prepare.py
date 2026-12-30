import fcntl
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path

PROGRAM = Path("spoken-lines")
MANIFEST = Path("replay/spoken-lines/Cargo.toml")
KEPT_PROGRAMS = 8


def fingerprints() -> dict[str, str]:
    return {
        str(path): hashlib.sha256(path.read_bytes()).hexdigest()
        for path in sorted(Path().rglob("*"))
        if path.is_file()
    }


def fingerprint_of(files: dict[str, str]) -> str:
    return hashlib.sha256(json.dumps(files).encode()).hexdigest()


def date_by_content(files: dict[str, str], built: Path) -> None:
    before = json.loads(built.read_text()) if built.exists() else {}
    for path, content in files.items():
        os.utime(path, None if before.get(path) != content else (1, 1))


def build(files: dict[str, str], cache: Path, kept: Path) -> None:
    built = cache / f"{Path.cwd().name}.json"
    date_by_content(files, built)
    built.unlink(missing_ok=True)
    target = cache / "target"
    subprocess.run(
        ["cargo", "build", "--offline", "--quiet", "--manifest-path", str(MANIFEST)],
        env={**os.environ, "CARGO_TARGET_DIR": str(target)},
        check=True,
    )
    built.write_text(json.dumps(files))
    partial = kept.with_suffix(".partial")
    shutil.copy2(target / "debug" / PROGRAM, partial)
    partial.rename(kept)


def forget_oldest(programs: Path) -> None:
    newest_first = sorted(programs.iterdir(), key=lambda path: path.stat().st_mtime, reverse=True)
    for program in newest_first[KEPT_PROGRAMS:]:
        program.unlink()


def main() -> None:
    cache = Path(os.environ["REPLAY_CACHE"])
    programs = cache / "programs"
    programs.mkdir(parents=True, exist_ok=True)
    shutil.copyfile("Cargo.lock", MANIFEST.with_name("Cargo.lock"))
    files = fingerprints()
    kept = programs / fingerprint_of(files)
    with open(cache / "building", "w") as turn:
        fcntl.flock(turn, fcntl.LOCK_EX)
        if not kept.exists():
            build(files, cache, kept)
        kept.touch()
        shutil.copy2(kept, PROGRAM)
        forget_oldest(programs)


if __name__ == "__main__":
    main()
