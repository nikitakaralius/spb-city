import { ROUTE_SECONDS, shotAt } from '../src/bench/route.ts';
import { MOODS } from './moods.ts';
import type { PausedGame } from './game.ts';
import type { Mood } from './moods.ts';
import type { Probe } from './renderer.ts';

const POINTS = 3;
const ROUNDS = 5;
/** Один прогон держим около этого времени, мс: короче врёт таймер, длиннее скучно. */
const RUN = 120;
const TIMES = { least: 3, most: 60 };

export type Way = 'game' | 'probe' | 'culled';

export interface Run {
  total: number;
  work: number;
  triangles: number;
}

export type Means = Record<Way, Run>;
export type Result = Means & { title: string };

const median = (values: number[]) => values.toSorted((a, b) => a - b)[values.length >> 1]!;
const mean = (values: number[]) => values.reduce((sum, value) => sum + value, 0) / values.length;
const timesFor = (cost: number) => Math.round(Math.min(TIMES.most, Math.max(TIMES.least, RUN / cost)));

const pick = (runs: Run[], choose: (values: number[]) => number): Run => ({
  total: choose(runs.map(({ total }) => total)),
  work: choose(runs.map(({ work }) => work)),
  triangles: choose(runs.map(({ triangles }) => triangles)),
});
const pickEach = (all: Means[], choose: (values: number[]) => number): Means => ({
  game: pick(all.map(({ game }) => game), choose),
  probe: pick(all.map(({ probe }) => probe), choose),
  culled: pick(all.map(({ culled }) => culled), choose),
});

export const average = (all: Means[]) => pickEach(all, mean);

/** Одна точка: игра и пробник рисуют её по очереди. Порядок чередуется, чтобы нагрев не помогал никому. */
const measure = async (probe: Probe, game: PausedGame, seconds: number, tiles: string[]): Promise<Means> => {
  const shot = shotAt(seconds);
  const eye = await game.stand(shot, tiles);
  const { width, height } = game.size;
  probe.resize(width, height);

  const draw = (isCulling: boolean) => async (times: number): Promise<Run> => {
    probe.cull(isCulling);
    await probe.finish();
    const start = performance.now();
    const [, all = 0] = probe.repeat(shot.x, shot.y, eye, shot.yaw, shot.pitch, 'scene', times);
    const sent = performance.now();
    await probe.finish();
    const done = performance.now();
    return { total: (done - start) / times, work: (sent - start) / times, triangles: isCulling ? await probe.survivors() : all };
  };
  const ways: Record<Way, (times: number) => Run | Promise<Run>> = { game: game.repeat, probe: draw(false), culled: draw(true) };
  const names: Way[] = ['game', 'probe', 'culled'];
  const times = { game: 0, probe: 0, culled: 0 };
  for (const name of names) {
    await ways[name](TIMES.least);
    times[name] = timesFor((await ways[name](TIMES.least)).total);
  }
  const rounds: Means[] = [];
  for (let round = 0; round < ROUNDS; round++) {
    const runs: Partial<Means> = {};
    for (const name of round % 2 ? names.toReversed() : names) {
      runs[name] = await ways[name](times[name]);
      await new Promise((done) => setTimeout(done));
    }
    rounds.push(runs as Means);
  }
  game.resume();
  return pickEach(rounds, median);
};

/** Одни и те же точки Невского в каждую погоду. */
export const runBench = async (probe: Probe, game: PausedGame, say: (text: string) => void): Promise<Result[]> => {
  const tiles = probe.tiles();
  const results: Result[] = [];
  const measureMood = async (mood: Mood) => {
    await game.setMood(mood);
    probe.mood(mood.name);
    const points: Means[] = [];
    for (let point = 0; point < POINTS; point++) points.push(await measure(probe, game, (ROUTE_SECONDS * (point + 0.5)) / POINTS, tiles));
    return { title: mood.title, ...average(points) };
  };
  for (const [i, mood] of MOODS.entries()) {
    say(`${mood.title}, ${i + 1} из ${MOODS.length}. Не сворачивай и не трогай`);
    results.push(await measureMood(mood));
  }
  return results;
};
