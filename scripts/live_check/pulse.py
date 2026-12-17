import contextlib
import json
import os
from pathlib import Path

from .reporting import CheckFailure, report, run, wait_for

CACHE = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "avatar-live-check"
RIG_STATE = CACHE / "rig.json"
CALL_SINK = "live_check_call"
MICROPHONE_PIPE = "live_check_microphone_pipe"
MICROPHONE = "live_check_microphone"
GUEST_SINK = "live_check_guest"
CHROME_INPUT = "Google Chrome input"
CHROME_OUTPUT = "Google Chrome"


def pactl(*arguments):
    completed = run(["pactl", *arguments])
    if completed.returncode != 0:
        raise CheckFailure(f"pactl {' '.join(arguments)}: {completed.stderr.strip()}")
    return completed.stdout.strip()


def pactl_list(kind):
    return json.loads(pactl("--format=json", "list", kind))


def defaults():
    return {"sink": pactl("get-default-sink"), "source": pactl("get-default-source")}


def device_names(kind):
    return {entry["index"]: entry["name"] for entry in pactl_list(kind)}


def stream_devices(kind, device_kind, device_key):
    names = device_names(device_kind)
    return {entry["index"]: names.get(entry[device_key]) for entry in pactl_list(kind)}


def wake_capture():
    for output in pactl_list("source-outputs"):
        if output["properties"].get("application.name") == "avatar-wake":
            return output["index"], device_names("sources").get(output["source"])
    return None


def move_wake_capture_to(source):
    if wake_capture() and wake_capture()[1] != source:
        pactl("move-source-output", str(wake_capture()[0]), source)


def wake_capture_on(source, timeout):
    def settled():
        capture = wake_capture()
        return capture is not None and capture[1] == source

    return wait_for(settled, timeout, interval=1.0)


def parent_process(process_identifier):
    try:
        return int(Path(f"/proc/{process_identifier}/stat").read_text().rsplit(")", 1)[1].split()[1])
    except (OSError, ValueError, IndexError):
        return None


def browser_streams(kind, application, browser_process):
    return {
        entry["index"]
        for entry in pactl_list(kind)
        if entry["properties"].get("application.name") == application and parent_process(entry["properties"].get("application.process.id")) == browser_process
    }


def chrome_inputs(browser_process):
    return browser_streams("source-outputs", CHROME_INPUT, browser_process)


def route_new_chrome_inputs_to_guest(browser_process, known):
    fresh = chrome_inputs(browser_process) - known
    for index in fresh:
        pactl("move-source-output", str(index), f"{GUEST_SINK}.monitor")
    return fresh


def chrome_outputs(browser_process):
    return browser_streams("sink-inputs", CHROME_OUTPUT, browser_process)


def route_new_chrome_outputs_off_call(browser_process, known):
    fresh = chrome_outputs(browser_process) - known
    for index in fresh:
        pactl("move-sink-input", str(index), GUEST_SINK)
    return fresh


def chrome_outputs_on_call(browser_process):
    devices = stream_devices("sink-inputs", "sinks", "sink")
    return {index for index in chrome_outputs(browser_process) if devices.get(index) == CALL_SINK}


def persist_rig(original, modules):
    CACHE.mkdir(parents=True, exist_ok=True)
    RIG_STATE.write_text(json.dumps({"defaults": original, "modules": modules}))


def put_rig_back(original, modules):
    run(["pactl", "set-default-sink", original["sink"]])
    run(["pactl", "set-default-source", original["source"]])
    for module in reversed(modules):
        run(["pactl", "unload-module", str(module)])
    RIG_STATE.unlink(missing_ok=True)


def recover_interrupted_rig():
    if RIG_STATE.exists():
        state = json.loads(RIG_STATE.read_text())
        put_rig_back(state["defaults"], state["modules"])
        report("recovered_interrupted_rig", True, state)


def load_module(modules, original, *arguments):
    modules.append(int(pactl("load-module", *arguments)))
    persist_rig(original, modules)


def load_null_sink(modules, original, name):
    load_module(modules, original, "module-null-sink", f"sink_name={name}", f"sink_properties=device.description={name.replace('_', '-')}")


def build_rig(modules, original):
    load_null_sink(modules, original, CALL_SINK)
    load_null_sink(modules, original, MICROPHONE_PIPE)
    load_null_sink(modules, original, GUEST_SINK)
    load_module(modules, original, "module-remap-source", f"master={MICROPHONE_PIPE}.monitor", f"source_name={MICROPHONE}", "source_properties=device.description=live-check-microphone")
    pactl("set-default-sink", CALL_SINK)
    pactl("set-default-source", MICROPHONE)


def streams_moved(sink_inputs_before):
    after = stream_devices("sink-inputs", "sinks", "sink")
    return {str(index): device for index, device in sink_inputs_before.items() if index in after and after[index] != device}


def verify_restoration(original, sink_inputs_before):
    after = defaults()
    modules = [line for line in pactl("list", "short", "modules").splitlines() if "live_check" in line]
    wake_back = wake_capture_on(original["source"], 15) or wake_capture() is None
    moved = streams_moved(sink_inputs_before)
    passed = after == original and not modules and bool(wake_back) and not moved
    report("restoration", passed, {"before": original, "after": after, "leftover_modules": modules, "wake_capture": wake_capture(), "moved_sink_inputs": moved})


@contextlib.contextmanager
def audio_rig():
    recover_interrupted_rig()
    original = defaults()
    sink_inputs_before = stream_devices("sink-inputs", "sinks", "sink")
    modules = []
    try:
        build_rig(modules, original)
        yield
    finally:
        put_rig_back(original, modules)
        move_wake_capture_to(original["source"])
        verify_restoration(original, sink_inputs_before)


def check_wake_follows_default_source():
    followed = bool(wake_capture_on(MICROPHONE, 15))
    if not followed and wake_capture():
        move_wake_capture_to(MICROPHONE)
    moved_manually = not followed and bool(wake_capture_on(MICROPHONE, 10))
    report("wake_capture_follows_default_source", followed or moved_manually, {"followed_default": followed, "moved_manually": moved_manually, "capture": wake_capture()})
