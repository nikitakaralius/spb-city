/**
 * Полные ответы старого воркера плиток: для поиска расхождений, сами отпечатки лежат в client/tests/golden/engine.
 * Кладёт в game/reference/tiles по два файла на ответ: <задание>-<плитка>-<вид>.json с деревом полей и .bin с массивами.
 * С --time вместо этого меряет время сборки каждой плитки и печатает его.
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';

import { startWorker } from '../../client/scripts/worker-in-node.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';

const client = new URL('../../client/', import.meta.url);
const folder = new URL('../reference/tiles/', import.meta.url);
const read = (file: string) => readFileSync(new URL(file, client));

/** те же плитки и в том же порядке, что в client/tests/engine/worker.test.ts и client/tests/city/worker.test.ts */
const TASKS = {
  golden: [2362, 2427, 2428, 2429, 2492, ...Array.from({ length: 16 }, (_, index) => 97 + index * 401)],
  island: [2235],
};

const openWorker = async () => {
  const worker = await startWorker(client);
  const raw = new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])).buffer;
  worker.send({ ...JSON.parse(read('tests/engine/requests/city.json').toString()), raw, sub: packedMetroData });
  await worker.settle((answers) => answers.length > 0);
  return worker;
};

const pack = (answer: unknown) => {
  const parts: Uint8Array[] = [];
  let size = 0;
  const walk = (item: unknown): unknown => {
    if (ArrayBuffer.isView(item)) {
      const bytes = new Uint8Array(item.buffer, item.byteOffset, item.byteLength);
      const entry = { array: item.constructor.name, length: (item as Uint8Array).length, at: size, size: bytes.length };
      parts.push(bytes);
      size += bytes.length;
      return entry;
    }
    if (item && typeof item === 'object') return { fields: Object.keys(item).sort().map((key) => [key, walk((item as Record<string, unknown>)[key])]) };
    return { text: String(item) };
  };
  return { tree: walk(answer), bytes: Buffer.concat(parts) };
};

const isTiming = process.argv.includes('--time');
if (!isTiming) mkdirSync(folder, { recursive: true });
for (const [task, tiles] of Object.entries(TASKS)) {
  const worker = await openWorker();
  // первый круг только прогревает
  for (const isWarm of isTiming ? [false, true] : [true])
    for (const tileIndex of tiles)
      for (const kind of [0, 1]) {
        const start = performance.now();
        worker.send({ tileIndex, kind });
        const time = performance.now() - start;
        const [answer] = await worker.settle((answers) => answers.length > 0);
        if (isTiming) {
          if (isWarm) console.log(`${tileIndex} ${kind} ${time.toFixed(2)}`);
          continue;
        }
        const { tree, bytes } = pack(answer);
        writeFileSync(new URL(`${task}-${tileIndex}-${kind}.json`, folder), JSON.stringify(tree));
        writeFileSync(new URL(`${task}-${tileIndex}-${kind}.bin`, folder), bytes);
      }
}
