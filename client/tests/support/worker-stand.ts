import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';

import { startWorker } from '../../scripts/worker-in-node.ts';
import type { WorkerAnswer } from '../../scripts/worker-in-node.ts';

const root = new URL('../../', import.meta.url);

const digest = (value: unknown) => {
  const hash = createHash('md5');
  const walk = (item: unknown) => {
    if (ArrayBuffer.isView(item)) {
      hash.update(`${item.constructor.name}${(item as Uint8Array).length}`).update(new Uint8Array(item.buffer, item.byteOffset, item.byteLength));
    } else if (item && typeof item === 'object') {
      for (const key of Object.keys(item).sort()) {
        hash.update(key);
        walk((item as Record<string, unknown>)[key]);
      }
    } else hash.update(String(item));
  };
  walk(value);
  return hash.digest('hex').slice(0, 12);
};

/** Воркер движка, который отдаёт не ответы, а их отпечатки. */
export const createWorkerStand = async () => {
  const { send, settle } = await startWorker(root);
  return {
    send,
    settle: async (isDone: (answers: WorkerAnswer[]) => boolean) =>
      (await settle(isDone)).map((answer) => Object.fromEntries(Object.entries(answer).map(([key, value]) => [key, digest(value)]))),
  };
};

/** Карта и правила движения одним куском, как в собранной игре. */
export const readCity = () => new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, root))))).buffer;
