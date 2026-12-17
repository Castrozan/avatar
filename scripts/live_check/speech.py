import json
import os
import shutil
import subprocess
import urllib.request
import wave

from .pulse import CACHE
from .reporting import CheckFailure, run

LEAD_SECONDS = 0.5
SILENCE_SECONDS = 3.5
VOICE_SOURCE = "https://huggingface.co/rhasspy/piper-voices/resolve/main"
VOICES = {
    "remote_a": ("en_US-ryan-medium", "en/en_US/ryan/medium"),
    "remote_b": ("en_GB-alba-medium", "en/en_GB/alba/medium"),
    "user": ("en_US-lessac-medium", "en/en_US/lessac/medium"),
    "guest_en": ("en_US-amy-medium", "en/en_US/amy/medium"),
    "guest_pt": ("pt_BR-faber-medium", "pt/pt_BR/faber/medium"),
}
SCRIPTS = {
    "room_before": ("user", "The cartographer finished drawing the northern harbor before Tuesday morning."),
    "remote_a": ("remote_a", "The quarterly budget review is scheduled for Thursday afternoon."),
    "remote_b": ("remote_b", "The deployment finished without errors and the dashboard is green."),
    "user_in_meeting": ("user", "Please remember to renew the passport before the trip to Lisbon."),
    "room_after": ("user", "The lighthouse keeper repaired the broken lantern yesterday evening."),
    "guest_en": ("guest_en", "The harbor master confirmed that the shipment arrived in Rotterdam this morning."),
    "guest_pt": ("guest_pt", "O mestre do porto confirmou que a carga chegou a Roterdã nesta manhã."),
}
ROOM_AND_MEETING_SCRIPTS = ("room_before", "remote_a", "remote_b", "user_in_meeting", "room_after")


def piper_command():
    search_path = json.loads(run(["avatar", "config"]).stdout)["programs"]["search_path"]
    piper = shutil.which("piper", path=os.pathsep.join(search_path))
    if piper is None:
        raise CheckFailure("piper is not in the avatar program search path")
    return piper


def voice_model(voice):
    name, location = VOICES[voice]
    directory = CACHE / "voices"
    directory.mkdir(parents=True, exist_ok=True)
    for suffix in (".onnx", ".onnx.json"):
        target = directory / f"{name}{suffix}"
        if not target.exists():
            partial = target.with_suffix(target.suffix + ".partial")
            urllib.request.urlretrieve(f"{VOICE_SOURCE}/{location}/{name}{suffix}", partial)
            partial.rename(target)
    return directory / f"{name}.onnx"


def silence_of(parameters, seconds):
    return b"\0" * (int(parameters.framerate * seconds) * parameters.sampwidth * parameters.nchannels)


def pad_with_silence(path):
    with wave.open(str(path)) as source:
        parameters, frames = source.getparams(), source.readframes(source.getnframes())
    with wave.open(str(path), "wb") as target:
        target.setparams(parameters)
        target.writeframes(silence_of(parameters, LEAD_SECONDS) + frames + silence_of(parameters, SILENCE_SECONDS))


def synthesize(voice, text, target):
    completed = subprocess.run([piper_command(), "-m", str(voice_model(voice)), "-f", str(target)], input=text, capture_output=True, text=True, timeout=120, check=False)
    if completed.returncode != 0:
        raise CheckFailure(f"piper failed: {completed.stderr.strip()[-300:]}")
    pad_with_silence(target)


def prepare_speech(directory, keys):
    files = {}
    for key in keys:
        voice, text = SCRIPTS[key]
        files[key] = directory / f"{key}.wav"
        synthesize(voice, text, files[key])
    return files


def play(file, sink):
    completed = run(["paplay", f"--device={sink}", str(file)], timeout=60)
    if completed.returncode != 0:
        raise CheckFailure(f"paplay {sink}: {completed.stderr.strip()}")


def start_playing(file, sink):
    return subprocess.Popen(["paplay", f"--device={sink}", str(file)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
