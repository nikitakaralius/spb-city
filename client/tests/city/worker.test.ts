import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { packedMetroData } from '../../src/engine/page/traffic/metro.ts';
import { createWorkerStand, readCity } from '../support/worker-stand.ts';

const read = (file: string) => readFileSync(new URL('../../' + file, import.meta.url));

test('Bundled city worker preserves the island corner and its street layer', { timeout: 60000 }, async () => {
  const worker = await createWorkerStand();
  worker.send({ ...JSON.parse(read('tests/engine/requests/city.json') as unknown as string), raw: readCity(), sub: packedMetroData });
  await worker.settle((answers) => answers.length > 0);
  // A stock turret on the preceding edge used to add eight overlapping walls per corner.
  // Reference digests come from the validated island model, before the engine migration.
  for (const kind of [0, 1]) worker.send({ tileIndex: 2235, kind });
  const [buildings, street] = await worker.settle((answers) => answers.length === 2);
  assert.equal(buildings.wallCount, 'a088ea2078cd');
  assert.equal(buildings.walls, 'd336184777ea');
  assert.equal(buildings.roof, '0d5097bf6779');
  assert.equal(street.ground, 'cf167400370f');
  assert.equal(street.decals, '9f9e9667c51a');
  assert.equal(street.inst, '63dbfe207c74');
});
