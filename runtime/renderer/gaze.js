const GAZE_FOLLOW_RATE = 7;
const HEAD_FOLLOW_YAW = 0.45;
const HEAD_FOLLOW_PITCH = 0.35;
const SACCADE = { typical: 0.006, reach: 0.03, vertical: 0.6 };
const FIXATION = { median: 900, spread: 0.6, shortest: 250, longest: 4000 };
const AVERSION = {
  everyShortest: 2500,
  everyLongest: 7000,
  shortest: 400,
  longest: 1200,
  yaw: 0.28,
  pitch: 0.14,
};

const POINTER = { holdMilliseconds: 4000, reachYaw: 0.8, reachPitch: 0.5 };

const softLimit = (value, reach) => reach * Math.tanh(value / reach);

const between = (shortest, longest, random) =>
  shortest + random() * (longest - shortest);

function saccadeOffset(random) {
  const size = Math.min(
    SACCADE.reach,
    -SACCADE.typical * Math.log(1 - random()),
  );
  const direction = random() * Math.PI * 2;
  return [
    Math.cos(direction) * size,
    Math.sin(direction) * size * SACCADE.vertical,
  ];
}

function fixationMilliseconds(random) {
  const normal =
    Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random());
  const milliseconds = FIXATION.median * Math.exp(normal * FIXATION.spread);
  return Math.min(
    FIXATION.longest,
    Math.max(FIXATION.shortest, milliseconds),
  );
}

export const GAZE_TARGETS = {
  camera: [0, 0],
  left: [-0.8, 0],
  right: [0.8, 0],
  up: [0, 0.5],
  down: [0, -0.5],
  away: [0.7, 0.3],
};

export class Gaze {
  constructor(target, origin) {
    this.target = target;
    this.origin = origin;
    this.goal = GAZE_TARGETS.camera;
    this.saccade = [0, 0];
    this.nextSaccadeTime = 0;
    this.position = [0, 0];
    this.aversion = [0, 0];
    this.nextAversionTime = null;
    this.aversionEndTime = 0;
    this.pointer = null;
    this.pointerMoved = false;
    this.pointerEndTime = 0;
  }

  look(name) {
    if (!Object.hasOwn(GAZE_TARGETS, name))
      throw new Error(`Unknown gaze target: ${name}`);
    this.goal = GAZE_TARGETS[name];
  }

  follow(x, y) {
    this.pointer = [
      softLimit(x, POINTER.reachYaw),
      softLimit(y, POINTER.reachPitch),
    ];
    this.pointerMoved = true;
  }

  aim(timestamp) {
    if (this.pointerMoved)
      this.pointerEndTime = timestamp + POINTER.holdMilliseconds;
    this.pointerMoved = false;
    if (timestamp >= this.pointerEndTime) this.pointer = null;
    return this.pointer ?? this.goal;
  }

  updateAversion(timestamp, speaking, random) {
    if (!speaking || this.goal !== GAZE_TARGETS.camera) {
      this.aversion = [0, 0];
      this.nextAversionTime = null;
      return;
    }
    const { everyShortest, everyLongest, shortest, longest } = AVERSION;
    this.nextAversionTime ??=
      timestamp + between(everyShortest, everyLongest, random);
    if (timestamp >= this.aversionEndTime) this.aversion = [0, 0];
    if (timestamp < this.nextAversionTime) return;
    this.aversion = [
      (random() < 0.5 ? -1 : 1) * between(0.5, 1, random) * AVERSION.yaw,
      between(-0.5, 1, random) * AVERSION.pitch,
    ];
    this.aversionEndTime = timestamp + between(shortest, longest, random);
    this.nextAversionTime =
      this.aversionEndTime + between(everyShortest, everyLongest, random);
  }

  update(timestamp, delta, speaking = false, random = Math.random) {
    if (timestamp >= this.nextSaccadeTime) {
      this.saccade = saccadeOffset(random);
      this.nextSaccadeTime = timestamp + fixationMilliseconds(random);
    }
    this.updateAversion(timestamp, speaking, random);
    const aim = this.aim(timestamp);
    const share = 1 - Math.exp(-GAZE_FOLLOW_RATE * delta);
    this.position = this.position.map(
      (value, axis) =>
        value +
        (aim[axis] + this.saccade[axis] + this.aversion[axis] - value) *
          share,
    );
    this.target.position.set(
      this.origin.x + this.position[0],
      this.origin.y + this.position[1],
      this.origin.z,
    );
  }

  headTurn() {
    return {
      yaw: this.position[0] * HEAD_FOLLOW_YAW,
      pitch: this.position[1] * HEAD_FOLLOW_PITCH,
    };
  }
}
