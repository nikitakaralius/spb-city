import { readFileSync } from 'node:fs';
import { before, test } from 'node:test';

import { packedMetroData } from '../../src/engine/page/traffic/metro.ts';
import { matchesGolden } from '../support/golden.ts';
import { createWorkerStand, readCity } from '../support/worker-stand.ts';

const readRequest = (name: string) => JSON.parse(readFileSync(new URL(`requests/${name}.json`, import.meta.url), 'utf8'));
const centre = [2362, 2427, 2428, 2429, 2492];
const everywhere = Array.from({ length: 16 }, (_, index) => 97 + index * 401);

let worker: Awaited<ReturnType<typeof createWorkerStand>>;

before(async () => {
  worker = await createWorkerStand();
  worker.send({ ...readRequest('city'), raw: readCity(), sub: packedMetroData });
  await worker.settle((answers) => answers.length > 0);
});

for (const [name, tiles] of [['centre', centre], ['everywhere', everywhere]] as [string, number[]][])
  test(`BuildTiles_${name}_MatchesGolden`, async () => {
    // Act
    for (const tileIndex of tiles) for (const kind of [0, 1]) worker.send({ tileIndex, kind });
    const answers = await worker.settle((all) => all.length >= tiles.length * 2);

    // Assert
    matchesGolden(`engine/tiles-${name}`, answers);
  });

test('BuildLandmarks_AroundCentre_MatchesGolden', async () => {
  // Act
  worker.send({ landmarkRequest: { ...readRequest('landmarks'), sub: packedMetroData } });
  const answers = await worker.settle((all) => all.some((answer) => 'end' in answer));

  // Assert
  matchesGolden('engine/landmarks', answers);
});

test('DrawAtlases_ForDesktop_MatchesGolden', async () => {
  // Act
  worker.send({ foliageAtlasSize: 2048 });
  const answers = await worker.settle((all) => all.length > 0);

  // Assert
  matchesGolden('engine/atlases', answers);
});
