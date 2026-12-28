import { joinMeeting } from "/meeting-seat.js";
import { openMicrophone } from "/seat-microphone.js";
import { reportVoiceDelay } from "/voice-delay.js";

const MICROPHONE_RATE = 16000;
const VOICE_RATE = 24000;
const HUSH_MESSAGE = "hush";
const state = document.getElementById("state");
const noMeeting = {
  closed: new Promise(() => {}),
  setLevels() {},
  outputsByDisplayCopy: {},
  leave() {},
};

async function loadWorklets() {
  const response = await fetch("/seat-audio-worklets.js");
  return URL.createObjectURL(await response.blob());
}

const worklets = loadWorklets();

async function openAudioGraph(sampleRate) {
  const context = new AudioContext({ sampleRate });
  await context.audioWorklet.addModule(await worklets);
  await context.resume();
  return context;
}

function leaveSeat(microphone, graphs, meeting, voiceDelay) {
  for (const track of microphone.getTracks()) track.stop();
  voiceDelay.close();
  for (const graph of graphs) if (graph.state !== "closed") graph.close();
  meeting.leave();
  window.close();
}

async function takeSeat() {
  const inMeeting = new URLSearchParams(location.search).has("meeting");
  const [microphone, capture, playback] = await Promise.all([
    openMicrophone(navigator.mediaDevices, { pinned: inMeeting }),
    openAudioGraph(MICROPHONE_RATE),
    openAudioGraph(VOICE_RATE),
  ]);
  const frames = new AudioWorkletNode(capture, "microphone-frames");
  const voice = new AudioWorkletNode(playback, "voice-playback");
  const meeting = inMeeting
    ? await joinMeeting({ microphone, playback, voice, openAudioGraph })
    : noMeeting;
  const voiceDelay = reportVoiceDelay(voice, {
    viewer: playback,
    ...meeting.outputsByDisplayCopy,
  });
  const leave = () =>
    leaveSeat(microphone, [capture, playback], meeting, voiceDelay);
  const socket = new WebSocket(`ws://${location.host}/audio`);
  socket.binaryType = "arraybuffer";
  capture.createMediaStreamSource(microphone).connect(frames);
  voice.connect(playback.destination);
  frames.port.onmessage = (event) => {
    if (socket.readyState === WebSocket.OPEN) socket.send(event.data);
  };
  socket.onmessage = (event) => {
    if (typeof event.data !== "string")
      voice.port.postMessage(event.data, [event.data]);
    else if (event.data === HUSH_MESSAGE) voice.port.postMessage("clear");
    else meeting.setLevels(JSON.parse(event.data));
  };
  socket.onopen = () => {
    state.textContent = "The avatar hears and speaks through this machine";
  };
  socket.onclose = leave;
  meeting.closed.then(leave);
}

takeSeat().catch((error) => {
  const failure = `${error.name}: ${error.message}`;
  state.textContent = failure;
  fetch(`/failure?${encodeURIComponent(failure)}`);
});
