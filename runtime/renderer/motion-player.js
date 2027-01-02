const MOTIONS_PATH = "/motions";
const FADE_SECONDS = 0.35;
const IDLE_SECONDS = { shortest: 12, longest: 30 };
const ROTATION_SCALE = 32767;
const HIPS_SCALE = 4000;
const HIPS_RADIUS = 0.09;
const HEAD_RADIUS = 0.1;
export const ARM_BONE = /(Shoulder|UpperArm|LowerArm|Hand)$/;
const UPPER_BODY = /^(spine|chest|upperChest|neck|head|(left|right)(Shoulder|UpperArm|LowerArm|Hand))$/;
const LOWER_BODY_BONES = ["hips"].concat(
  ["left", "right"].flatMap((side) =>
    ["UpperLeg", "LowerLeg", "Foot", "Toes"].map((limb) => side + limb),
  ),
);
const BODY_BONES = [
  ...LOWER_BODY_BONES,
  "spine",
  "chest",
  "upperChest",
  "neck",
  "head",
  ...["left", "right"].flatMap((side) =>
    ["Shoulder", "UpperArm", "LowerArm", "Hand"].map((limb) => side + limb),
  ),
];
const FINGER_CURLS = {
  Index: [0.25, 0.35, 0.2],
  Middle: [0.35, 0.45, 0.25],
  Ring: [0.42, 0.5, 0.3],
  Little: [0.5, 0.55, 0.3],
};
const JOINTS = ["Proximal", "Intermediate", "Distal"];
const THUMB_CURLS = {
  ThumbMetacarpal: 0.15,
  ThumbProximal: 0.2,
  ThumbDistal: 0.2,
};

const HAND_SHAPES = {
  point: (finger) => (finger === "Index" ? 0 : finger === "Thumb" ? 3 : 2.8),
  thumb: (finger) => (finger === "Thumb" ? -0.5 : 3),
};

function relaxedFingers() {
  return ["left", "right"].flatMap((side) => {
    const inward = side === "left" ? -1 : 1;
    const fingers = Object.entries(FINGER_CURLS).flatMap(([finger, curls]) =>
      JOINTS.map((joint, at) => ({
        name: `${side}${finger}${joint}`,
        side,
        finger,
        angle: [0, 0, inward * curls[at]],
      })),
    );
    const thumb = Object.entries(THUMB_CURLS).map(([joint, curl]) => ({
      name: `${side}${joint}`,
      side,
      finger: "Thumb",
      angle: [0, -inward * curl, 0],
    }));
    return [...fingers, ...thumb];
  });
}

async function fetchJson(file) {
  const response = await fetch(`${MOTIONS_PATH}/${file}`);
  if (!response.ok)
    throw new Error(`Motion file ${file}: HTTP ${response.status}`);
  return response.json();
}

function decodeIntegers(encoded) {
  const bytes = Uint8Array.from(atob(encoded), (char) => char.charCodeAt(0));
  return new Int16Array(bytes.buffer);
}

function decodeClip(entry, { frames, bones, rotations, hips }) {
  return {
    ...entry,
    frames,
    rows: new Map(bones.map((bone, row) => [bone, row])),
    rotations: decodeIntegers(rotations),
    hips: hips ? decodeIntegers(hips) : null,
  };
}

function frameAt({ clip, startedAt }, timestamp) {
  const played = Math.max(0, (timestamp - startedAt) / 1000) / clip.seconds;
  const position = clip.loop
    ? (played % 1) * clip.frames
    : Math.min(1, played) * (clip.frames - 1);
  const before = Math.floor(position);
  return {
    before: before % clip.frames,
    after: clip.loop
      ? (before + 1) % clip.frames
      : Math.min(before + 1, clip.frames - 1),
    share: position - before,
  };
}

function rotationAt(clip, row, frame) {
  const start = (row * clip.frames + frame) * 3;
  const [x, y, z] = [0, 1, 2].map(
    (axis) => clip.rotations[start + axis] / ROTATION_SCALE,
  );
  return [x, y, z, Math.sqrt(Math.max(0, 1 - x * x - y * y - z * z))];
}

function hipsOffset(entry, timestamp) {
  const { clip } = entry;
  const { before, after, share } = frameAt(entry, timestamp);
  return [0, 1, 2].map((axis) => {
    const from = clip.hips[before * 3 + axis];
    const to = clip.hips[after * 3 + axis];
    return (from + (to - from) * share) / HIPS_SCALE;
  });
}

const mix = (from, to, share) => from + (to - from) * share;

class Layer {
  constructor(accepts) {
    this.accepts = accepts;
    this.entries = [];
    this.target = null;
  }

  show(clip) {
    if (this.target?.clip === clip && clip.loop) return;
    this.target = { clip, startedAt: null, weight: 0 };
    this.entries.push(this.target);
  }

  hide() {
    this.target = null;
  }

  advance(timestamp, delta) {
    const step = delta / FADE_SECONDS;
    for (const entry of this.entries) {
      entry.startedAt ??= timestamp;
      entry.weight =
        entry === this.target
          ? Math.min(1, entry.weight + step)
          : Math.max(0, entry.weight - step);
    }
    this.entries = this.entries.filter(
      (entry) => entry === this.target || entry.weight > 0,
    );
  }

  weight() {
    const total = this.entries.reduce((sum, entry) => sum + entry.weight, 0);
    return Math.min(1, total);
  }

  rotation(bone, timestamp, sampled, blended) {
    if (!this.accepts(bone)) return 0;
    let total = 0;
    for (const entry of this.entries) {
      const row = entry.clip.rows.get(bone);
      if (row === undefined || entry.weight === 0) continue;
      const { before, after, share } = frameAt(entry, timestamp);
      sampled.from.fromArray(rotationAt(entry.clip, row, before));
      sampled.to.fromArray(rotationAt(entry.clip, row, after));
      sampled.from.slerp(sampled.to, share);
      total += entry.weight;
      if (total === entry.weight) blended.copy(sampled.from);
      else blended.slerp(sampled.from, entry.weight / total);
    }
    return Math.min(1, total);
  }

  rootMotion(timestamp) {
    const full = this.entries.filter(
      (entry) => entry.clip.hips && entry.weight > 0,
    );
    const total = full.reduce((sum, entry) => sum + entry.weight, 0);
    const offset = [0, 0, 0];
    let ground = 0;
    for (const entry of full) {
      const share = entry.weight / total;
      hipsOffset(entry, timestamp).forEach((value, axis) => {
        offset[axis] += value * share;
      });
      ground += entry.clip.ground ? share : 0;
    }
    return { offset, ground, weight: Math.min(1, total) };
  }
}

export class MotionPlayer {
  constructor({ boneByName, mirrored, random = Math.random }) {
    this.random = random;
    this.mirrored = mirrored;
    this.bones = new Map(
      BODY_BONES.map((name) => [name, boneByName(name)]).filter(
        ([, node]) => node,
      ),
    );
    this.fingers = relaxedFingers()
      .map((joint) => ({ ...joint, node: boneByName(joint.name) }))
      .filter(({ node }) => node);
    this.measureRestPose();
    const spare = this.bones.get("hips").quaternion;
    this.sampled = { from: spare.clone(), to: spare.clone() };
    this.blended = spare.clone();
    this.rest = spare.clone().identity();
    this.idle = new Layer(() => true);
    this.talk = new Layer(
      (bone) => bone !== "head" && UPPER_BODY.test(bone),
    );
    this.action = new Layer(() => true);
    this.entries = [];
    this.clips = new Map();
    this.requested = null;
    this.nextIdleTime = 0;
    this.nextTalkTime = 0;
    this.ready = fetchJson("index.json").then((entries) => {
      this.entries = entries;
    });
    this.ready.catch((error) => console.error(error));
  }

  measureRestPose() {
    const hips = this.bones.get("hips");
    this.restHips = hips.position.clone();
    this.worldPoint = hips.position.clone();
    this.supports = [
      ["leftFoot", null],
      ["rightFoot", null],
      ["leftToes", null],
      ["rightToes", null],
      ["hips", HIPS_RADIUS],
      ["head", HEAD_RADIUS],
    ]
      .filter(([name]) => this.bones.has(name))
      .map(([name, radius]) => {
        const node = this.bones.get(name);
        return {
          node,
          resting: radius !== null,
          clearance: radius ?? this.heightOf(node),
        };
      });
    this.legLength =
      this.heightOf(hips) - this.heightOf(this.bones.get("leftFoot"));
  }

  heightOf(node) {
    return node.getWorldPosition(this.worldPoint).y;
  }

  names() {
    return this.entries.map((entry) => entry.name);
  }

  load(name) {
    const entry = this.entries.find((candidate) => candidate.name === name);
    if (!entry) throw new Error(`Unknown motion: ${name}`);
    if (!this.clips.has(name))
      this.clips.set(
        name,
        fetchJson(`${name}.json`).then((data) => decodeClip(entry, data)),
      );
    return this.clips.get(name);
  }

  play(name) {
    if (name === "stop") return this.stop();
    const loading = this.load(name);
    this.requested = name;
    loading
      .then((clip) => {
        if (this.requested === name) this.action.show(clip);
      })
      .catch((error) => console.error(error));
    return undefined;
  }

  stop() {
    this.requested = null;
    this.action.hide();
  }

  pickFrom(kind, layer) {
    const current = layer.target?.clip.name;
    const choices = this.entries.filter(
      (entry) => entry.kind === kind && entry.name !== current,
    );
    if (!choices.length) return;
    const { name } = choices[Math.floor(this.random() * choices.length)];
    const pending = this.load(name);
    pending
      .then((clip) => layer.wanted === name && layer.show(clip))
      .catch((error) => console.error(error));
    layer.wanted = name;
  }

  chooseIdle(timestamp) {
    if (timestamp < this.nextIdleTime || !this.entries.length) return;
    this.pickFrom("idle", this.idle);
    const { shortest, longest } = IDLE_SECONDS;
    this.nextIdleTime =
      timestamp + (shortest + this.random() * (longest - shortest)) * 1000;
  }

  chooseTalk(timestamp, speaking) {
    if (!speaking) {
      this.talk.wanted = null;
      this.talk.hide();
      this.nextTalkTime = 0;
      return;
    }
    if (timestamp < this.nextTalkTime || !this.entries.length) return;
    this.pickFrom("talking", this.talk);
    this.nextTalkTime = timestamp + 3000 + this.random() * 3000;
  }

  finishOneShot(timestamp) {
    const playing = this.action.target;
    if (!playing || playing.clip.loop || playing.startedAt === null) return;
    const remaining =
      playing.clip.seconds - (timestamp - playing.startedAt) / 1000;
    if (remaining <= FADE_SECONDS) this.stop();
  }

  schedule(timestamp, { automatic, speaking }) {
    if (automatic) this.chooseIdle(timestamp);
    else {
      this.idle.wanted = null;
      this.idle.hide();
      this.nextIdleTime = 0;
    }
    this.chooseTalk(timestamp, automatic && speaking && !this.requested);
    this.finishOneShot(timestamp);
  }

  update(timestamp, delta, state) {
    this.timestamp = timestamp;
    this.schedule(timestamp, state);
    const layers = [this.idle, this.talk, this.action];
    for (const layer of layers) layer.advance(timestamp, delta);
    const coverage = new Map();
    for (const [bone, node] of this.bones) {
      node.quaternion.identity();
      let covered = 0;
      for (const layer of layers) {
        const weight = layer.rotation(
          bone,
          timestamp,
          this.sampled,
          this.blended,
        );
        if (!weight) continue;
        if (this.mirrored) this.mirror(this.blended);
        if (covered) node.quaternion.slerp(this.blended, weight);
        else node.quaternion.copy(this.blended);
        covered = mix(covered, 1, weight);
      }
      if (covered && !ARM_BONE.test(bone))
        node.quaternion.slerp(this.rest, 1 - covered);
      coverage.set(bone, covered);
    }
    this.curlFingers();
    return coverage;
  }

  mirror(quaternion) {
    quaternion.set(-quaternion.x, quaternion.y, -quaternion.z, quaternion.w);
  }

  curlFingers() {
    const flip = this.mirrored ? -1 : 1;
    const shaped = this.action.target;
    for (const { node, side, finger, angle } of this.fingers) {
      const shape = shaped?.clip.hands?.[side];
      const scale = shape
        ? mix(1, HAND_SHAPES[shape](finger), shaped.weight)
        : 1;
      const [x, y, z] = angle;
      node.rotation.set(x * scale * flip, y * scale, z * scale * flip);
    }
  }

  settle(lift) {
    const hips = this.bones.get("hips");
    const idle = this.idle.rootMotion(this.timestamp);
    const action = this.action.rootMotion(this.timestamp);
    const offset = idle.offset.map((value, axis) =>
      mix(value * idle.weight, action.offset[axis], action.weight),
    );
    const ground = mix(idle.ground * idle.weight, action.ground, action.weight);
    hips.position.set(
      this.restHips.x + offset[0] * this.legLength,
      this.restHips.y + offset[1] * this.legLength,
      this.restHips.z + offset[2] * this.legLength,
    );
    if (ground) {
      hips.updateWorldMatrix(true, true);
      const seated = this.action.target?.clip.ground === "seat";
      const sunk = Math.min(
        ...this.supports
          .filter(({ resting }) => resting || !seated)
          .map(({ node, clearance }) => this.heightOf(node) - clearance),
      );
      hips.position.y -= sunk * ground;
    }
    hips.position.y += lift;
  }
}
