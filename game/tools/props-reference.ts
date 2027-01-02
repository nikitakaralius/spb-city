/** Снимает отпечатки предметов улиц и дворов. Кладёт в crates/city/tests/props.json. */
import { writeFileSync } from 'node:fs';
import { createYardKit } from '../../client/src/engine/worker/places/courtyards.ts';
import { createLooseKit } from '../../client/src/engine/worker/props/loose-placement.ts';
import { createStreetKit } from '../../client/src/engine/worker/props/street-clutter.ts';
import { extendStreetKit } from '../../client/src/engine/worker/props/sidewalk-furniture/extend-street-kit.ts';
import { addBox } from '../../client/src/engine/worker/geometry/facades.ts';
import { collectObstacleCells } from '../../client/src/engine/worker/tiles/obstacle-cells.ts';
import { roadClear } from '../../client/src/engine/worker/tiles/street.ts';
import { SubTileMeshBuilder, TileMeshBuilder } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { createDice } from './lib/digest.ts';
import { createPrints } from './lib/prints.ts';
import { openWorkerCity } from './lib/worker-city.ts';

const plan = await openWorkerCity();
const { record, prints } = createPrints();
type Digest = Parameters<Parameters<typeof record>[1]>[0];
/** Центр, Невский, спальный район, Васильевский остров, Петроградская, окраина. */
const TILES = [2242, 2243, 2308, 2178, 2374, 2241, 2115, 1660, 3102, 2697];
const originOf = (tile: number) => [-15000 + (tile % 65) * 500, -17000 + Math.floor(tile / 65) * 500];

const openKit = () => {
  const solids = new SubTileMeshBuilder();
  const snow = new TileMeshBuilder();
  const decals = new TileMeshBuilder();
  const base = extendStreetKit(solids, addBox, snow, decals, createStreetKit(solids, addBox, snow));
  return { solids, snow, decals, kit: Object.assign(base, createYardKit(solids, addBox, base)) };
};
const printMesh = (digest: Digest, mesh: TileMeshBuilder) => {
  const built = mesh.out([]);
  if (!built) return void digest.text('пусто');
  digest.numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
  if (built.blockStarts) digest.number(built.b!).numbers(built.blockStarts).number(built.top!);
};
const printKit = (digest: Digest, { solids, snow, decals, kit }: ReturnType<typeof openKit>) => {
  for (const mesh of [solids, snow, decals]) printMesh(digest, mesh);
  digest.numbers(kit.seats ?? []).numbers(kit.vases ?? []);
};

const PROPS = [
  'litterBin', 'sign', 'advertColumn', 'lit', 'cab', 'parkingMeter', 'kick', 'bins', 'cafe', 'bikes', 'chain', 'vase', 'bed', 'bowl', 'ball', 'planter',
  'kiosk', 'clock', 'vent', 'roadworks', 'aframe', 'post', 'tyres', 'swan', 'rug', 'wash', 'domino', 'shells', 'booth', 'doves', 'hoop',
];
const COUNTED: Record<string, number> = { cafe: 2, chain: 5, shells: 3 };
PROPS.forEach((name, number) => record(`kit.${name}`, (digest) => {
  const dice = createDice(100 + number);
  const drawn = openKit();
  for (let i = 0; i < 40; i++) {
    const spot = [dice.between(0, 500), dice.between(0, 500), dice.between(0, 0.3), dice.between(-4, 4), dice.unit()] as const;
    const count = name in COUNTED ? [COUNTED[name] + dice.below(3)] : [];
    (drawn.kit as any)[name](...spot, ...count);
  }
  printKit(digest, drawn);
}));
record('kit.ground', (digest) => {
  const dice = createDice(90);
  const drawn = openKit();
  for (let i = 0; i < 40; i++) {
    const at = () => [dice.between(0, 500), dice.between(0, 500), dice.between(0, 0.3)] as const;
    drawn.kit.heap(...at(), dice.between(-4, 4), dice.unit(), dice.between(3, 10));
    drawn.kit.steam(...at(), dice.unit());
    drawn.kit.carpet(...at(), dice.between(-4, 4), dice.between(3, 12), dice.between(2, 6));
  }
  printKit(digest, drawn);
});
record('kit.loose', (digest) => {
  const dice = createDice(91);
  const loose: number[] = [];
  const kit = createLooseKit(loose, -1500, 2500);
  for (let i = 0; i < 400; i++) {
    const spot = [dice.between(0, 500), dice.between(0, 500), 0, dice.between(-4, 4), dice.unit()] as const;
    if (i % 2) kit.kick(...spot);
    else kit.litterBin(...spot);
  }
  digest.numbers(loose);
});
const GUARDED = ['bins', 'chain', 'bikes', 'roadworks', 'kiosk', 'cafe', 'wash', 'rug', 'tyres', 'bed', 'domino', 'shells', 'booth', 'planter'];
record('kit.lanes', (digest) => {
  const dice = createDice(92);
  for (const tile of TILES) {
    const [x, y] = originOf(tile);
    const roads = (plan.roadsByTileWorkerCity.get(tile) ?? []).filter((road) => road.roadClass < 6);
    const drawn = openKit();
    roadClear.props(drawn.kit as any, drawn.solids as any, collectObstacleCells as any, roadClear.corridor(roads).overlaps, x, y);
    for (let i = 0; i < 120; i++) {
      const road = roads[dice.below(roads.length)];
      const point = dice.below(road.points.length / 2) * 2;
      const spot = [road.points[point] - x + dice.between(-14, 14), road.points[point + 1] - y + dice.between(-14, 14)];
      const name = GUARDED[i % GUARDED.length];
      const args = [...spot, 0.16, dice.between(-4, 4), dice.unit()];
      if (spot.some((v) => v < 2 || v > 498)) continue;
      (drawn.kit as any)[name](...args, ...(name in COUNTED ? [COUNTED[name]] : []));
    }
    printKit(digest, drawn);
  }
});

writeFileSync(new URL('../crates/city/tests/props.json', import.meta.url), JSON.stringify(prints, null, 2) + '\n');
console.log(`отпечатков: ${Object.keys(prints).length}`);
