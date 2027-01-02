/** Переводит большие таблицы карты из client/ в файлы, которые берёт ящик shared: crates/shared/data. */
import { writeFileSync } from 'node:fs';
import { buildingOverrides, buildingPassages, paintedBuildings, removedWaterRings, roofBaseBuildings } from '../../client/src/engine/shared/city/binary-format.ts';
import { packedFountainsPacked } from '../../client/src/engine/shared/city/fountains.data.ts';
import { packedRoadProfilesPacked } from '../../client/src/engine/shared/city/road-profiles.data.ts';

const save = (name: string, text: string) => writeFileSync(new URL(`../crates/shared/data/${name}`, import.meta.url), text);
const rows = (list: unknown[]) => `[\n${list.map((row) => `  ${JSON.stringify(row)}`).join(',\n')}\n]`;

const tables = { roofBaseBuildings, paintedBuildings, buildingOverrides, buildingPassages, removedWaterRings: [...removedWaterRings].map((ring) => ring.split(',').map(Number)) };
save('building-fixes.json', `{\n${Object.entries(tables).map(([name, list]) => `"${name}": ${rows(list)}`).join(',\n')}\n}\n`);
save('fountains.txt', packedFountainsPacked);
save('road-profiles.txt', packedRoadProfilesPacked);
