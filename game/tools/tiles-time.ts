/**
 * Время сборки плиток старым воркером в Node: `node tools/tiles-time.ts [кругов]`. Пара к примеру tile_time из ящика city.
 * Холст пустой: рисование не считается, меряется только расчёт.
 * Сначала девяносто пять других плиток центра на холодном коде, потом первый круг по плиткам эталонов и повторы:
 * повтор быстрее первого раза, потому что старый код запоминает посчитанное.
 */
import { readFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';

import { bundleWorker } from '../../client/scripts/bundle.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';

const client = new URL('../../client/', import.meta.url);
const read = (file: string) => readFileSync(new URL(file, client));
const TILES = [2362, 2427, 2428, 2429, 2492, ...Array.from({ length: 16 }, (_, index) => 97 + index * 401)];

/** Ничего не рисует, точки отдаёт всегда одни и те же, нулевые. */
class IdleCanvas {
  declare context: object;
  declare width: number;
  constructor(width: number, height: number) {
    Object.assign(this, { width, height });
    const methods: Record<string, unknown> = {
      canvas: this,
      measureText: (text: string) => ({ width: text.length * 10 }),
      // воркер освобождает точки сам, поэтому каждый раз новые
      getImageData: (x: number, y: number, width: number, height: number) => ({ data: new Uint8ClampedArray(width * height * 4), width, height }),
    };
    const gradient = { addColorStop() {} };
    for (const name of ['setTransform', 'clearRect', 'fillRect', 'strokeRect', 'beginPath', 'closePath', 'moveTo', 'lineTo', 'arc', 'ellipse', 'rect', 'roundRect', 'fill',
      'stroke', 'save', 'restore', 'translate', 'rotate', 'scale', 'clip', 'fillText', 'strokeText', 'setLineDash', 'quadraticCurveTo', 'bezierCurveTo', 'drawImage', 'putImageData',
      'createLinearGradient', 'createRadialGradient']) methods[name] = () => gradient;
    this.context = methods;
  }
  getContext() {
    return this.context;
  }
}

const answers: Record<string, unknown>[] = [];
const receive = (message: Record<string, unknown>) => {
  if (message.error) throw new Error(String(message.error));
  answers.push(message);
};
const settle = async () => {
  while (!answers.length) await new Promise((next) => setTimeout(next, 1));
  return answers.pop()!;
};
const code = (await bundleWorker(client)).toString('utf8');
const send = new Function('postMessage', 'OffscreenCanvas', 'self', `let onmessage;${code};return (data) => onmessage({ data });`)(receive, IdleCanvas, globalThis);

const raw = new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])).buffer;
const city = { ...JSON.parse(read('tests/engine/requests/city.json').toString()), raw, sub: packedMetroData };
const started = performance.now();
send(city);
await settle();
console.log(`город готов за ${(performance.now() - started).toFixed(0)} мс`);

const neighbours = Array.from({ length: 100 }, (_, i) => 2428 + (Math.floor(i / 10) - 5) * 65 + (i % 10) - 5).filter((tile) => !TILES.includes(tile));
const warmUp = performance.now();
for (const tileIndex of neighbours)
  for (const kind of [0, 1]) {
    send({ tileIndex, kind });
    await settle();
  }
console.log(`плиток центра ${neighbours.length}, оба вида: ${(performance.now() - warmUp).toFixed(0)} мс`);

const median = (values: number[]) => [...values].sort((a, b) => a - b)[values.length >> 1];
const rounds = Number(process.argv[2] || 7);
const times: number[][][] = [0, 1].map(() => TILES.map(() => []));
for (let round = 0; round <= rounds; round++)
  for (const [place, tileIndex] of TILES.entries())
    for (const kind of [0, 1]) {
      const start = performance.now();
      send({ tileIndex, kind });
      await settle();
      times[kind][place].push(performance.now() - start);
    }
for (const kind of [0, 1]) {
  const first = times[kind].map(([time]) => time);
  const warm = times[kind].map((list) => median(list.slice(1)));
  const show = (values: number[]) => values.map((value) => value.toFixed(1)).join(' ');
  const mean = (values: number[]) => (values.reduce((sum, value) => sum + value, 0) / values.length).toFixed(2);
  console.log(`вид ${kind}, первый раз: центр ${mean(first.slice(0, 5))} мс, весь город ${mean(first.slice(5))} мс\n  ${show(first)}`);
  console.log(`вид ${kind}, медиана ${rounds} кругов: центр ${mean(warm.slice(0, 5))} мс, весь город ${mean(warm.slice(5))} мс\n  ${show(warm)}`);
}
