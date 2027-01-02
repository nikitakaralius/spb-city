/** Поднимает в Node тот же город, что и воркер плиток старой игры, с той же просьбой, что в тестах `client/tests/engine/requests/city.json`. */
import { readFileSync } from 'node:fs';
import { packedMetroData } from '../../../client/src/engine/page/traffic/metro.ts';
import { workerCityState } from '../../../client/src/engine/worker/tiles/worker-city.ts';

const client = new URL('../../../client/', import.meta.url);
const read = (file: string) => readFileSync(new URL(file, client));

export const openWorkerCity = async () => {
  const replies: unknown[] = [];
  Object.assign(globalThis, { self: globalThis, onmessage: null, postMessage: (reply: unknown) => replies.push(reply) });
  await import('../../../client/src/engine/worker/boot/worker.ts');
  const raw = new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])).buffer;
  const request = JSON.parse(read('tests/engine/requests/city.json').toString());
  (globalThis.onmessage as unknown as (event: { data: unknown }) => void)({ data: { ...request, raw, sub: packedMetroData } });
  if (!replies.some((reply) => (reply as { ready?: number }).ready)) throw new Error('город не разложился');
  return workerCityState;
};
