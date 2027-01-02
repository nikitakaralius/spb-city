/** Переводит сжатые строки генератора из client/ в файлы, которые берёт ящик city: crates/city/data. */
import { writeFileSync } from 'node:fs';
import { packedMetroDataPacked } from '../../client/src/engine/page/traffic/metro.data.ts';
import { packedGroundAreasPacked } from '../../client/src/engine/worker/landmarks/outer-landmarks.data.ts';
import { encodedTileDataPacked } from '../../client/src/engine/worker/tiles/tile-data.data.ts';

const save = (name: string, text: string) => writeFileSync(new URL(`../crates/city/data/${name}`, import.meta.url), text);

save('districts.txt', packedMetroDataPacked);
save('extra-lots.txt', encodedTileDataPacked);
save('ground-areas.txt', packedGroundAreasPacked);
