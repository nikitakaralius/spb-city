/** Отдельные узлы Web Audio, которыми пользуется игра. */
interface Graph {
  steps: number;
  build: (context: OfflineAudioContext) => (step: number) => void;
}

const noise = (context: BaseAudioContext, channels: number, seconds: number, decay = 0) => {
  const buffer = context.createBuffer(channels, seconds * context.sampleRate, context.sampleRate);
  for (let channel = 0; channel < channels; channel++) {
    const samples = buffer.getChannelData(channel);
    for (let i = 0; i < samples.length; i++) samples[i] = (Math.random() * 2 - 1) * (decay ? Math.exp((-i / samples.length) * decay) : 0.5);
  }
  return buffer;
};

const source = (context: BaseAudioContext, buffer: AudioBuffer) => Object.assign(context.createBufferSource(), { buffer });

const gainOf = (context: BaseAudioContext, value: number) => {
  const gain = context.createGain();
  gain.gain.value = value;
  return gain;
};

const compressor = (settings: Record<string, number>): Graph => ({
  steps: 180,
  build(context) {
    const press = context.createDynamicsCompressor();
    for (const [name, value] of Object.entries(settings)) press[name as 'ratio'].value = value;
    const tone = context.createOscillator();
    const gain = gainOf(context, 0);
    tone.connect(gain).connect(press).connect(context.destination);
    tone.start();
    [0.01, 0.1, 0.5, 1, 3, 0.05].forEach((level, i) => gain.gain.setValueAtTime(level, i * 0.5));
    return () => {};
  },
});

/** Один и тот же приказ каждый шаг, как делает игра каждый кадр. */
const orders = (pick: (nodes: { tape: AudioBufferSourceNode; tone: OscillatorNode; filter: BiquadFilterNode; gain: GainNode; side: StereoPannerNode }) => AudioParam, [low, high, time]: number[]): Graph => ({
  steps: 90,
  build(context) {
    const tape = Object.assign(source(context, noise(context, 1, 1)), { loop: true });
    const tone = context.createOscillator();
    const filter = context.createBiquadFilter();
    const gain = gainOf(context, 1);
    const side = context.createStereoPanner();
    tape.connect(filter).connect(gain).connect(side).connect(context.destination);
    tone.connect(gain);
    tape.start();
    tone.start();
    const param = pick({ tape, tone, filter, gain, side });
    return (step) => param.setTargetAtTime(step < 45 ? high : low, context.currentTime, time);
  },
});

/** Звук начинается не сразу: компрессор ждёт в тишине. */
const waiting = (step: number): Graph => ({
  steps: 40,
  build(context) {
    const press = context.createDynamicsCompressor();
    const bus = gainOf(context, 0.8);
    return (now) => {
      if (!now) {
        press.threshold.value = -16;
        press.ratio.value = 5;
        bus.connect(press).connect(context.destination);
      }
      if (now !== step) return;
      const tone = context.createOscillator();
      tone.connect(bus);
      tone.start();
    };
  },
});

const FILTERS: [BiquadFilterType, number, number, number][] = [
  ['lowpass', 900, 1, 0],
  ['lowpass', 2300, 0, 0],
  ['lowpass', 1900, 0.5, 0],
  ['highpass', 1800, 0.3, 0],
  ['bandpass', 340, 0.6, 0],
  ['highshelf', 250, 1, 5],
];

export const graphs: Record<string, Graph> = {
  pressCity: compressor({ threshold: -16, ratio: 5 }),
  pressCrash: compressor({ threshold: -9, knee: 4, ratio: 12, attack: 0.001, release: 0.12 }),
  ...Object.fromEntries([1, 2, 4, 10].map((step) => [`waiting${step}`, waiting(step)])),
  ordersRate: orders(({ tape }) => tape.playbackRate, [0.7, 1.4, 0.12]),
  ordersTone: orders(({ tone }) => tone.frequency, [120, 700, 0.08]),
  ordersFilter: orders(({ filter }) => filter.frequency, [300, 4000, 0.2]),
  ordersGain: orders(({ gain }) => gain.gain, [0, 0.6, 0.06]),
  ordersSide: orders(({ side }) => side.pan, [-0.5, 0.8, 0.1]),
  filters: {
    steps: 180,
    build(context) {
      const input = Object.assign(source(context, noise(context, 1, 1)), { loop: true });
      FILTERS.forEach(([type, frequency, q, boost], i) => {
        const filter = Object.assign(context.createBiquadFilter(), { type });
        filter.frequency.value = frequency;
        filter.Q.value = q;
        filter.gain.value = boost;
        filter.frequency.setTargetAtTime(frequency * 2, i * 0.6 + 0.3, 0.05);
        const gain = gainOf(context, 0);
        gain.gain.setValueAtTime(1, i * 0.6);
        gain.gain.setValueAtTime(0, (i + 1) * 0.6);
        input.connect(filter).connect(gain).connect(context.destination);
      });
      input.start();
      return () => {};
    },
  },
  waves: {
    steps: 200,
    build(context) {
      (['sine', 'triangle', 'sawtooth', 'square'] as const).forEach((type, i) => {
        const tone = Object.assign(context.createOscillator(), { type });
        const gain = gainOf(context, 0.5);
        tone.frequency.setValueAtTime(70, i);
        tone.frequency.exponentialRampToValueAtTime(3000, i + 0.5);
        tone.frequency.setValueAtTime(330, i + 0.6);
        const wobble = context.createOscillator();
        wobble.frequency.value = 6;
        wobble.connect(gainOf(context, 0)).connect(tone.frequency);
        const depth = gainOf(context, 120);
        wobble.connect(depth).connect(tone.frequency);
        tone.connect(gain).connect(context.destination);
        tone.start(i);
        wobble.start(i + 0.6);
        tone.stop(i + 0.95);
      });
      return () => {};
    },
  },
  room: {
    steps: 200,
    build(context) {
      const answer = noise(context, 2, 1.3, 5);
      const room = context.createConvolver();
      room.buffer = answer;
      const click = source(context, noise(context, 1, 0.05));
      const shaper = context.createWaveShaper();
      shaper.curve = Float32Array.from({ length: 4097 }, (_, i) => Math.tanh((i / 2048 - 1) * 3));
      click.connect(room).connect(shaper).connect(context.destination);
      click.start(0.1);
      const mono = context.createStereoPanner();
      mono.pan.value = -0.6;
      mono.pan.setTargetAtTime(0.8, 2.2, 0.1);
      const first = source(context, noise(context, 1, 0.5));
      first.connect(mono).connect(context.destination);
      first.start(2);
      const wide = context.createStereoPanner();
      wide.pan.value = 0.4;
      wide.pan.setTargetAtTime(-0.7, 3.2, 0.1);
      const second = source(context, noise(context, 2, 0.8));
      second.connect(wide).connect(context.destination);
      second.start(3);
      return () => {};
    },
  },
  loop: {
    steps: 200,
    build(context) {
      const tape = Object.assign(source(context, noise(context, 1, 1)), { loop: true, loopStart: 0.1, loopEnd: 0.71 });
      tape.playbackRate.setTargetAtTime(1.37, 1, 0.2);
      tape.playbackRate.setTargetAtTime(0.55, 2, 0.2);
      const gain = gainOf(context, 0);
      gain.gain.setTargetAtTime(0.8, 0, 0.3);
      tape.connect(gain).connect(context.destination);
      tape.start(0, 0.33);
      tape.stop(3.5);
      const once = source(context, noise(context, 2, 0.6));
      once.playbackRate.value = 0.93;
      once.connect(context.destination);
      once.start(3.60001, 0.05, 0.3);
      return () => {};
    },
  },
};
