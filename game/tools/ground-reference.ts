/** Снимает отпечатки высот земли, воды, стен, домов и опор: node --import ./client/scripts/wgsl-hook.ts game/tools/ground-reference.ts */
import { readFileSync, writeFileSync } from 'node:fs';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { CITY_MIN_X, CITY_MIN_Y, tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { standIn } from './lib/stand-ins.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, false);

const nothing = () => {};
const player = { x: 0, y: 0, yaw: 0, g: 0, eyeHeight: 1.87 };
const detailTiles = new Map();
const streetTrafficState = { trams: [] as unknown[] };
const boarded: number[] = [];
const salonPosition = [0, 0];
const tileStreamingState = { city };
standIn('city/ground-height.ts', {
  '../boot/page-context.ts': { queryElement: nothing },
  '../tiles/tile-streaming.ts': { tileStreamingState },
  '../player/placement.ts': { placePlayer: nothing, placementState: {}, player, setPlayerMode: nothing },
  '../ui/hud.ts': { showToast: nothing },
  '../render/street-lights.ts': { streetLightsState: {}, towerLightSpots: [] },
  '../places/river-festival.ts': { launchShip: nothing, riverFestivalState: {} },
});
standIn('player/collision.ts', {
  '../../../game.ts': { hooks: { crash: { block: nothing } } },
  '../people/tram-passengers.ts': { TRAM_DOOR_Z: [-3.3, 1.9] },
  '../tiles/tile-streaming.ts': { detailTiles, tileStreamingState },
  '../traffic/street-traffic.ts': { streetTrafficState },
  './placement.ts': { player },
  '../water/flood.ts': { floodState: { waterLevel: -2.2 } },
  './tram-mode.ts': { boardTram: (tram: { index: number }) => boarded.push(tram.index), salonPosition },
});
const { tilesAlongRoad } = await import('../../client/src/engine/page/boot/startup/road-tiles.ts');
const ground = await import('../../client/src/engine/page/city/ground-height.ts');
const collision = await import('../../client/src/engine/page/player/collision.ts');
const { createPierIndex } = await import('../../client/src/engine/page/city/bridge-piers.ts');
const { createWaterObstacleTest } = await import('../../client/src/engine/page/city/water-obstacles.ts');
const { collectCurbSegments } = await import('../../client/src/engine/page/city/road-fixes.ts');

for (const road of city.roads) {
  for (const tile of tilesAlongRoad(road.points)) {
    for (const [index, isHere] of [[ground.roadsByTile, true], [ground.elevatedRoadsByTile, road.isBridge || road.z]] as const) {
      if (!isHere) continue;
      if (!index.has(tile)) index.set(tile, []);
      index.get(tile)!.push(road);
    }
  }
}
const isInsidePier = createPierIndex(city);
const isBlocked = createWaterObstacleTest({ city, roads: (tile) => ground.roadsByTile.get(tile), skip: new Set(['Дворцовый мост']), wet: ground.isWaterAt });

const prints: Record<string, string> = {};
const counts: Record<string, number> = {};
const record = (name: string, run: (digest: ReturnType<typeof createDigest>) => number | void) => {
  const digest = createDigest();
  const count = run(digest);
  prints[name] = digest.hex;
  if (count) counts[name] = count;
};
const flag = (value: unknown) => +!!value;

/** точки там, где игра: у дорог, у воды и просто по карте, немного за краем */
const dice = createDice(91);
const points: number[][] = [];
const roads = city.roads;
const bridges = roads.filter((road) => road.isBridge || road.z);
const shores = [...city.waterByTile.values()].flat();
for (let i = 0; i < 60000; i++) {
  const near = (source: ArrayLike<number>, reach: number) => {
    const at = dice.below(source.length / 2) * 2;
    return [source[at] + dice.between(-reach, reach), source[at + 1] + dice.between(-reach, reach)];
  };
  const kind = i % 4;
  points.push(
    kind == 0 ? near(roads[dice.below(roads.length)].points, 25)
      : kind == 1 ? near(bridges[dice.below(bridges.length)].points, 12)
        : kind == 2 ? near(shores[dice.below(shores.length)].outline, 30)
          : [dice.between(CITY_MIN_X - 300, -CITY_MIN_X + 3000), dice.between(CITY_MIN_Y - 300, -CITY_MIN_Y + 300)],
  );
}

record('water', (digest) => {
  let wet = 0;
  for (const [x, y] of points) {
    const isWater = flag(ground.isWaterAt(x, y));
    wet += isWater;
    digest.number(isWater);
  }
  return wet;
});
const levels = [1.9, 6, 30];
const palaceBridge = { startBank: [-507, 342.5], endBank: [-353, 134.5], bridgeLength: Math.hypot(154, 208), leafStart: 101, leafEnd: 157 };
for (const raise of [0, 0.5]) {
  Object.assign(ground.groundHeightState, { palaceBridge, bridgeRaise: raise });
  const near = raise ? Array.from({ length: 4000 }, () => [dice.between(-520, -340), dice.between(120, 360)]) : points;
  const suffix = raise ? '-raised' : '';
  record(`height${suffix}`, (digest) => {
    for (const [i, [x, y]] of near.entries()) digest.number(ground.groundHeightAt(x, y, levels[i % 3]) ?? -99);
  });
  record(`deck${suffix}`, (digest) => {
    for (const [i, [x, y]] of near.entries()) digest.number(ground.roadDeckHeightAt(x, y, levels[i % 3]));
  });
  record(`road-height${suffix}`, (digest) => {
    for (const [i, [x, y]] of near.entries()) digest.number(ground.vehicleGroundAt(x, y, levels[i % 3]) ?? -99);
  });
}
ground.groundHeightState.bridgeRaise = 0;
record('another-road', (digest) => {
  let found = 0;
  for (const [x, y] of points) {
    const own = bridges[dice.below(bridges.length)];
    const angle = dice.between(0, 6);
    const isFound = flag(ground.isOnAnotherRoad(own, x, y, dice.between(-0.5, 8), Math.cos(angle), Math.sin(angle)));
    found += isFound;
    digest.number(isFound);
  }
  return found;
});
record('roads-near', (digest) => {
  for (const [x, y] of points.slice(0, 4000)) {
    for (const radius of [0, 1]) digest.numbers([...ground.roadsNear(x, y, radius)].map((road) => city.roads.indexOf(road)));
  }
});
record('street-names', (digest) => {
  for (const [x, y] of points.slice(0, 6000)) digest.text(ground.streetNameAt(x, y));
});
record('addresses', (digest) => {
  let found = 0;
  for (const [x, y] of points.slice(0, 6000)) {
    player.yaw = dice.between(-3, 3);
    const address = ground.addressInFront(x, y);
    found += flag(address);
    for (const part of address || ['', '']) digest.text(part);
  }
  return found;
});
record('piers', (digest) => {
  for (const pier of isInsidePier.all) digest.numbers(pier);
  let inside = 0;
  for (const [x, y] of points) inside += flag(isInsidePier(x, y));
  digest.number(inside);
  return inside;
});
record('water-obstacles', (digest) => {
  let blocked = 0;
  for (const tile of city.waterByTile.keys()) for (const obstacle of isBlocked.list!(tile)) digest.numbers(obstacle);
  for (const [x, y] of points) {
    for (const onlyPiers of [0, 1]) {
      const isHit = flag(isBlocked(x, y, onlyPiers));
      blocked += isHit;
      digest.number(isHit);
    }
  }
  return blocked;
});
record('inside-buildings', (digest) => {
  let inside = 0;
  for (const [x, y] of points) {
    const isInside = flag(collision.isInsideBuilding(x, y));
    inside += isInside;
    digest.number(isInside);
  }
  return inside;
});
record('curbs', (digest) => {
  const curbs = collectCurbSegments(city);
  for (const curb of curbs) digest.numbers(curb);
  return curbs.length;
});

/** выдуманный памятник и ограды: сами памятники соберёт другой ящик */
const square = (x: number, y: number, r: number, extra: number[]) =>
  [[-r, -r, r, -r], [r, -r, r, r], [r, r, -r, r], [-r, r, -r, -r]].map(([a, b, c, d]) => [x + a, y + b, x + c, y + d, ...extra]);
const landmarks = [...square(52, -60, 11, []), ...square(90, -60, 5, [3]), ...square(70, -90, 5, [30, 6]), ...collectCurbSegments(city)];
collision.collisionState.landmarkSegments = landmarks;
collision.collisionState.landmarkOutlines = landmarks.slice(0, 12);
const centre = tileIndexAt(588, -425);
collision.yardSegmentsByTile.set(centre, [560, -450, 600, -450, 1.1, 600, -450, 600, -400, 2.3]);
record('landmarks', (digest) => {
  for (let i = 0; i < 3000; i++) digest.number(flag(collision.isInsideLandmark(dice.between(30, 110), dice.between(-110, -40))));
});
const centreTiles = [-2, -1, 0, 1, 2].flatMap((row) => [-2, -1, 0, 1, 2].map((column) => centre + row * 65 + column));
record('walls', (digest) => {
  let count = 0;
  for (const tile of centreTiles) {
    for (const segment of collision.wallSegmentsOf(tile)) {
      digest.numbers([...segment.slice(0, 4), segment[4] ?? Infinity, segment[5] ?? -Infinity, flag(segment.isFence)]);
      count++;
    }
  }
  return count;
});
record('pushes', (digest) => {
  let moved = 0;
  for (let i = 0; i < 20000; i++) {
    const isNearFence = i % 5 == 0;
    const x = isNearFence ? dice.between(555, 605) : dice.between(0, 1100);
    const y = isNearFence ? dice.between(-455, -395) : dice.between(-900, 100);
    player.g = i % 7 == 0 ? 4 : 0;
    const feet = i % 3 == 0 ? dice.between(0, 2.5) : -Infinity;
    const [toX, toY, isLow] = collision.pushOutOfWalls(x, y, dice.between(0.25, 1.2), feet);
    moved += flag(toX != x || toY != y);
    digest.numbers([toX, toY, flag(isLow)]);
  }
  return moved;
});
record('trams', (digest) => {
  for (let i = 0; i < 5000; i++) {
    const heading = dice.between(-3, 3);
    const tram = { index: 0, sections: [[0, 0, heading], [Math.sin(heading) * 14, Math.cos(heading) * 14, heading + 0.1]], distance: dice.between(0, 45), z: 0.1, doorOpenness: dice.unit() * 1.5 };
    streetTrafficState.trams = [tram, { ...tram, index: 1, sections: [[8, 3, 1], [20, 9, 1.1]] }];
    player.eyeHeight = i % 9 == 0 ? 6 : 1.9;
    boarded.length = 0;
    const [x, y] = collision.collideWithTrams(dice.between(-9, 9), dice.between(-20, 20));
    digest.numbers(boarded.length ? [boarded[0], ...salonPosition] : [x, y]);
  }
});
player.eyeHeight = 1.9;
record('parked', (digest) => {
  const park = new Float32Array(40).map((_, i) => (i % 4 == 2 ? dice.between(-3, 3) : dice.between(0, 30)));
  detailTiles.set(centre, { origin: [500, -500], park });
  digest.numbers(park);
  for (let i = 0; i < 20000; i++) {
    const before = [dice.between(500, 530), dice.between(-530, -500)];
    const after = before.map((v) => v + dice.between(-1.5, 1.5));
    detailTiles.set(tileIndexAt(after[0], after[1]), { origin: [500, -500], park });
    digest.numbers(collision.collideWithParkedCars(before[0], before[1], after[0], after[1]));
  }
});
writeFileSync(new URL('../crates/world/tests/physics/ground.json', import.meta.url), `${JSON.stringify({ prints, counts }, null, 1)}\n`);
console.log(counts);
