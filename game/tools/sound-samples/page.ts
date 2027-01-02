/** Прежний звук игры, посчитанный в память: те же события, что в tests/scenes.json, на случайных числах с заданным началом. */
import { createCarSound } from '../../../client/src/car/sound.ts';
import { createCitySound } from '../../../client/src/engine/page/audio/city-sound.ts';
import { createAirSound } from '../../../client/src/battle/air/sound.ts';
import { createCrashSound } from '../../../client/src/car/crash-sound.ts';
import { createGunSound } from '../../../client/src/weapon/gun-sound.ts';
import { createPlayer } from '../../../client/src/music/player.ts';
import { createScooterSound } from '../../../client/src/battle/scooters/sound.ts';
import { chooseForBattle, piecesAhead } from '../../../client/src/music/score.ts';
import { effects } from '../../../client/src/jet/effects.ts';
import { graphs } from './graphs.ts';

type Call = [name: string, ...args: any[]];
interface Scene {
  steps: number;
  events: [step: number, ...call: Call][];
  every?: [from: number, to: number, stride: number, ...call: Call][];
}

const RATE = 48000;
const STEP = 1024;
const MOTOR_SEED = 77;
/** То же, что shared::random::SeededRandom. */
const createRandom = (seed: number) => {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = Math.imul(state ^ (state >>> 15), state | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
};
const pause = () => new Promise((resolve) => realTimeout(resolve, 0));
const realTimeout = window.setTimeout.bind(window);
const realFetch = window.fetch.bind(window);

const pack = (buffer: AudioBuffer) =>
  [0, 1].map((channel) => {
    const bytes = new Uint8Array(buffer.getChannelData(channel).buffer);
    let text = '';
    for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
    return btoa(text);
  });

/** Записи приходят по одной и только между шагами, поэтому порядок всегда один. */
const holdLoads = (context: OfflineAudioContext) => {
  const waiting: (() => Promise<void>)[] = [];
  const decode = context.decodeAudioData.bind(context);
  let decoding: Promise<unknown> = Promise.resolve();
  context.decodeAudioData = (data: ArrayBuffer) => (decoding = decode(data)) as Promise<AudioBuffer>;
  window.fetch = (url) =>
    new Promise((resolve) => {
      waiting.push(async () => {
        const answer = await realFetch(url);
        resolve(new Response(await answer.arrayBuffer(), { status: answer.status }));
        await pause();
        await pause();
        await decoding.catch(() => {});
        await pause();
      });
    });
  return async () => {
    while (waiting.length) await waiting.shift()!();
  };
};

const holdTimers = () => {
  const timers: { at: number; run: () => void }[] = [];
  let clock = 0;
  window.setTimeout = ((run: () => void, wait = 0) => timers.push({ at: clock + wait, run })) as unknown as typeof setTimeout;
  return (now: number) => {
    clock = now;
    const due = timers.filter(({ at }) => at <= now).sort((a, b) => a.at - b.at);
    for (const timer of due) timers.splice(timers.indexOf(timer), 1);
    for (const { run } of due) run();
  };
};

const createTown = () => {
  const city = createCitySound() as any;
  let gun: any, car: any, crash: any, air: any, scooter: any, jet: any, player: any;
  let time = [0, 0];
  Date.prototype.getHours = () => time[0];
  Date.prototype.getMinutes = () => time[1];
  const calls: Record<string, (...args: any[]) => void> = {
    place: (yard, street, open, hall) => city.place({ yard, street, open, hall }),
    hit: city.hit, ouch: city.ouch, bump: city.bump, whizz: city.whizz, boom: city.boom, thunder: city.thunder, cannon: city.cannon, step: city.step, siren: city.siren,
    tram: (distance, pan) => city.tramBell({ x: 0, y: 0, distance }, () => pan),
    chime: () => city.sub1('chime'),
    doors: () => city.sub1('doors'),
    metro: (noise) => city.sub(noise),
    nometro: () => city.sub(null),
    pass: () => city.metro(),
    duck: city.duck,
    volume: (level) => city.setVolume(level),
    update(boat, speed, fort, hours, minutes) {
      time = [hours, minutes];
      city.update({ boat, speed, fort, noon() {} }, 0);
    },
    surround: city.surround,
    drive: city.drive,
    gun: (step, weapon, loudness, pan, tone, delay) => gun.play(step, weapon, loudness, pan, tone, delay),
    carStart: () => car.start(),
    carShift: (kind) => car.shift({ kind }),
    handbrake: () => car.handbrake(),
    carStop: () => car.stop(),
    car: (heard) => car.update(heard),
    crash: (power, nearness, side) => crash.hit(power, { nearness, side }),
    skid: (level) => crash.skid(level),
    plane: (mix, dt) => air.motor(mix, dt),
    wind: (mix, dt) => air.wind(mix, dt),
    scooter: (mix, dt) => scooter.own(mix, dt),
    jet: (mix, dt) => jet(mix, dt),
    battle(phase, stage, since, until, now, out) {
      const facts = { phase, zone: stage && { stage, since, until }, now, out } as any;
      const { play, room } = chooseForBattle(facts);
      player.step(play, piecesAhead(facts), room > 0);
    },
  };
  return {
    start(names: Set<string>) {
      city.start();
      const game = { citySound: city } as any;
      if (names.has('gun')) gun = createGunSound(city.audioContext, city.gunOuts);
      if (names.has('car')) car = createCarSound(city.audioContext, city.out);
      if (names.has('crash')) crash = createCrashSound(city.audioContext, city.out);
      if (names.has('plane')) air = createAirSound(game);
      if (names.has('scooter')) scooter = createScooterSound(game);
      if (names.has('jet')) jet = createJet(game);
      if (names.has('battle')) player = createPlayer(() => city);
    },
    call: ([name, ...args]: Call) => calls[name](...args),
  };
};

/** Мотор истребителя спрятан за самолётами вокруг: ставим один так, чтобы вышли нужные громкость, высота и сторона. */
const createJet = (game: any) => {
  const player = (game.player = { x: 0, y: 0, eyeHeight: 0, yaw: 0 });
  const { step } = effects(game, {} as any);
  return (mix: { level: number; tone: number; pan: number } | null, dt: number) => {
    if (!mix) return step([], false, dt);
    const distance = 600 * (1 - Math.sqrt(mix.level / 0.62));
    const [dx, dy] = [mix.pan * distance, Math.sqrt(1 - mix.pan ** 2) * distance];
    const wanted = -((mix.tone / 570 - 1) / 0.32);
    const yaw = Math.PI / 2 - Math.atan2(dy, dx) + Math.acos(wanted);
    step([{ x: player.x + dx, y: player.y + dy, height: 0, yaw, boost: false } as any], false, dt);
  };
};

const render = async (steps: number, prepare: (context: OfflineAudioContext) => Promise<(step: number) => unknown> | ((step: number) => unknown)) => {
  const context = new OfflineAudioContext(2, steps * STEP, RATE);
  // игра при запуске сама зовёт resume, и счёт уходил бы вперёд, пока пульт ещё собирается
  const resume = context.resume.bind(context);
  context.resume = async () => {};
  const act = await prepare(context);
  for (let step = 0; step < steps; step++) {
    context.suspend((step * STEP) / RATE).then(async () => {
      try {
        await act(step);
      } catch (error) {
        console.error(error);
      }
      resume();
    });
  }
  return pack(await context.startRendering());
};

export const names = Object.keys(graphs);

export const takeGraph = (name: string) => render(graphs[name].steps, (context) => {
  Math.random = createRandom(1);
  return graphs[name].build(context);
});

/** Новый звук из crates/sound/examples/page.rs: сам читает сцену и сам просит те же записи. */
declare const wasm_bindgen: { Stage: new (context: BaseAudioContext, scene: string) => { step(step: number): void } };

const createRustTown = (context: BaseAudioContext, scene: Scene) => {
  let stage: InstanceType<typeof wasm_bindgen.Stage>;
  return (step: number) => {
    if (!step) stage = new wasm_bindgen.Stage(context, JSON.stringify(scene));
    stage.step(step);
  };
};

export const take = (scene: Scene, isRust = false) =>
  render(scene.steps, async (context) => {
    const seeded = URL.createObjectURL(new Blob([`const seed = ${MOTOR_SEED}; Math.random = (${createRandom})(seed);`], { type: 'text/javascript' }));
    await context.audioWorklet.addModule(seeded);
    Math.random = createRandom(1);
    (window as any).AudioContext = function () {
      return context;
    };
    localStorage.clear();
    const settle = holdLoads(context);
    const tick = holdTimers();
    if (isRust) {
      const act = createRustTown(context, scene);
      return async (step) => {
        await settle();
        tick((step * STEP * 1000) / RATE);
        act(step);
      };
    }
    const town = createTown();
    const calls: Call[][] = Array.from({ length: scene.steps }, () => []);
    for (const [step, ...call] of scene.events) calls[step].push(call);
    for (const [from, to, stride, ...call] of scene.every ?? []) for (let step = from; step < to; step += stride) calls[step].push(call);
    return async (step) => {
      await settle();
      tick((step * STEP * 1000) / RATE);
      if (!step) town.start(new Set(calls.flat().map(([name]) => name)));
      for (const call of calls[step]) town.call(call);
    };
  });
