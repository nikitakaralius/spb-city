/** Снимает отпечатки предметов улиц и дворов. Кладёт в crates/city/tests/props.json. */
import { placeSquareFlowerbeds } from '../../client/src/engine/worker/landmarks/outer-landmarks.ts';
import { writeFileSync } from 'node:fs';
import { createYardFinder, createYardKit, drawYardsOnMap, furnishYards } from '../../client/src/engine/worker/places/courtyards.ts';
import { buildRailwayBridge } from '../../client/src/engine/worker/places/construction-works.ts';
import { createLooseKit, scatterLooseProps } from '../../client/src/engine/worker/props/loose-placement.ts';
import { createStreetKit, scatterStreetClutter } from '../../client/src/engine/worker/props/street-clutter.ts';
import { extendStreetKit } from '../../client/src/engine/worker/props/sidewalk-furniture/extend-street-kit.ts';
import { scatterSidewalkFurniture } from '../../client/src/engine/worker/props/sidewalk-furniture/scatter-sidewalk-furniture.ts';
import { buildCurbSnow, placeCafes } from '../../client/src/engine/worker/props/sidewalk-furniture.ts';
import { buildFences } from '../../client/src/engine/worker/props/fences.ts';
import { addWindowTrim } from '../../client/src/engine/worker/props/shop-windows.ts';
import { indexSegments, isNearMoikaRoad, placeStreetLamps } from '../../client/src/engine/worker/props/street-lamps.ts';
import { hash01 } from '../../client/src/engine/shared/city/grid.ts';
import { parkingSide } from '../../client/src/engine/shared/traffic/lanes.ts';
import { vectorLength } from '../../client/src/engine/shared/math/vector-length.ts';
import { addBox, facadeGrid } from '../../client/src/engine/worker/geometry/facades.ts';
import { collectObstacleCells } from '../../client/src/engine/worker/tiles/obstacle-cells.ts';
import { isOnBridgeApproach } from '../../client/src/engine/worker/landmarks/nevsky-bridge.ts';
import { buildingHits, isInPond, tileYardPlots } from '../../client/src/engine/worker/tiles/ground-mask.ts';
import { roadClear } from '../../client/src/engine/worker/tiles/street.ts';
import { roadSegmentsAt, SubTileMeshBuilder, TileMeshBuilder } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { buildShopSigns } from '../../client/src/engine/worker/props/shop-signs.ts';
import { addWindowLights } from '../../client/src/engine/worker/props/shop-lights.ts';
import { voLayer } from '../../client/src/engine/worker/facades/layer.ts';
import { addSiteFences } from '../../client/src/engine/worker/tiles/build-street-tile/site-fences.ts';
import { placeStreetProps } from '../../client/src/engine/worker/tiles/build-street-tile/street-props.ts';
import { createDice } from './lib/digest.ts';
import { FakeCanvas } from './lib/fake-canvas.ts';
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
/** клумбы сквера, аллеи на Петроградской и ковёр у Финляндского вокзала */
record('kit.square_flowerbeds', (digest) => {
  const drawn = openKit();
  for (const [x, y] of [[0, -10000], [300, -9800], [2000, 1500], [-500, 3000]]) placeSquareFlowerbeds(drawn.kit as never, x, y, 500);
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

/** Плитка, где всё, кроме дорог, выдумано: места заняты по случайным числам от точки. */
const openSpace = (tile: number) => {
  const nearRoad = indexSegments(roadSegmentsAt(tile));
  const occupied: number[][] = [];
  const chance = (x: number, y: number, cell: number, salt: number) => hash01(Math.floor(x / cell), Math.floor(y / cell) + salt);
  const free = (x: number, y: number, radius: number, margin = 0) =>
    !nearRoad(x, y, 0.25 + radius * 0.4) && !occupied.some((spot) => vectorLength(spot[0] - x, spot[1] - y) < spot[2] + radius) && chance(x, y, 2, 1) > 0.05 + margin * 0.1;
  return {
    nearRoad,
    occupied,
    free,
    claim: (x: number, y: number, radius: number, margin?: number) => free(x, y, radius, margin) && (occupied.push([x, y, radius]), true),
    lawn: (x: number, y: number) => chance(x, y, 30, 2) < 0.3,
    ray: (x: number, y: number, dirX: number, dirY: number, reach: number) => Math.min(reach, 1 + hash01(Math.floor(x * 3 + dirX * 50), Math.floor(y * 3 + dirY * 50)) * reach * 1.3),
    door: (x: number, y: number) => chance(x, y, 4, 3) < 0.2,
    hit: (x: number, y: number) => chance(x, y, 3, 4) < 0.04,
    cross: (x: number, y: number) => chance(x, y, 20, 5) < 0.05,
    obstructed: (x: number, y: number, radius: number) => chance(x, y, 2, 6) < 0.05 * radius,
  };
};
const parts = (tile: number) => {
  const [originX, originY] = originOf(tile);
  const space = openSpace(tile);
  const roads = (plan.roadsByTileWorkerCity.get(tile) ?? []).filter((road) => road.roadClass < 6);
  return { space, common: { roads, hash: hash01, originX, originY, tileSize: 500, ok: space.claim, road: (x: number, y: number) => space.nearRoad(x, y, 0) } };
};
const eachTile = (digest: Digest, run: (scene: ReturnType<typeof parts>, drawn: ReturnType<typeof openKit>) => void) => {
  for (const tile of TILES) {
    const drawn = openKit();
    run(parts(tile), drawn);
    printKit(digest, drawn);
  }
};
record('scatter.clutter', (digest) => eachTile(digest, ({ common }, { kit }) => scatterStreetClutter({ ...common, parkOf: parkingSide, propKit: kit as any })));
record('scatter.sidewalk', (digest) => eachTile(digest, ({ common, space }, { kit }) =>
  scatterSidewalkFurniture({ ...common, propKit: kit as any, lawn: space.lawn, isSquareRoad: (road) => /площадь|мост/i.test(plan.workerCity.names[road.nameIndex - 1] || '') })));
record('scatter.snow', (digest) => eachTile(digest, ({ common, space }, { snow }) => buildCurbSnow(snow, { ...common, hit: space.hit, cross: space.cross })));
record('scatter.cafes', (digest) => {
  for (let tile = 0; tile < 65 * 67; tile++) {
    const { common, space } = parts(tile);
    const drawn = openKit();
    const loose: number[] = [];
    placeCafes({ ...common, free: space.free, door: space.door, propKit: drawn.kit as any, looseProps: loose, occupiedSpots: space.occupied });
    if (space.occupied.length) {
      printKit(digest, drawn);
      digest.numbers(loose);
    }
  }
});
record('scatter.loose', (digest) => {
  for (const tile of TILES) {
    const { common, space } = parts(tile);
    const loose: number[] = [];
    const dice = createDice(tile);
    const spots = () => Array.from({ length: 12 }, () => [dice.between(0, 500), 0.1, -dice.between(0, 500), 0, 0, 0, 0, 0]).flat();
    const instances = { play: spots(), swing: spots() };
    scatterLooseProps({ ...common, looseProps: loose, instances, ray: space.ray })();
    digest.numbers(loose);
  }
});
record('yards', (digest) => {
  for (const [far, plots] of [[false, 0], [false, 30], [true, 0]] as const)
    eachTile(digest, ({ common, space }, { kit }) => {
      const dice = createDice(common.originX + 70000);
      const yardPlots = Array.from({ length: plots }, () => [common.originX + dice.between(0, 500), common.originY + dice.between(0, 500), dice.between(-4, 4), dice.between(3, 9), dice.between(3, 6), dice.unit()]);
      furnishYards({ ...common, far, yardPlots, propKit: kit as any, road: (x, y, radius) => space.nearRoad(x, y, radius), lawn: space.lawn, ray: space.ray, isObstructed: space.obstructed });
    });
});
record('fences', (digest) => {
  for (let tile = 0; tile < 65 * 67; tile++) {
    const [x, y] = originOf(tile);
    const mesh = new TileMeshBuilder();
    const segments: number[] = [];
    buildFences(mesh, x, y, 500, segments);
    digest.numbers(segments);
    printMesh(digest, mesh);
  }
});
record('roadGrid', (digest) => {
  const dice = createDice(93);
  for (const tile of TILES) {
    const [x, y] = originOf(tile);
    const nearRoad = indexSegments(roadSegmentsAt(tile));
    for (let i = 0; i < 2000; i++) digest.numbers(nearRoad(x + dice.between(0, 500), y + dice.between(0, 500), dice.between(0, 9)) ?? []);
  }
});

const findYards = (tile: number) => {
  const [originX, originY] = originOf(tile);
  const space = openSpace(tile);
  return createYardFinder({
    hash: hash01,
    tileSize: 500,
    hits: { hitsSquare: (_, x, y, half) => space.obstructed(x, y, half / 8), ray: (_, x, y, dirX, dirY, reach, minHeight) => space.ray(x + minHeight, y, dirX, dirY, reach) },
    inWat: (_, x, y) => isInPond(tile, x, y),
    far: (x, y) => { const distance = vectorLength(x + 250, y + 250); return distance > 4600 || distance < 1500; },
    free: () => (x, y, gap) => space.nearRoad(x, y, gap),
    busy: () => (x, y, radius) => space.obstructed(x, y, radius / 30),
  })(tile, originX, originY);
};
const YARD_TILES = Array.from({ length: 65 * 67 }, (_, tile) => tile).filter((tile) => findYards(tile).length);
record('yards.found', (digest) => {
  for (const tile of YARD_TILES) for (const yard of findYards(tile)) digest.numbers(yard);
});
record('yards.drawn', (digest) => {
  const canvas = new FakeCanvas(8, 8);
  const context = canvas.getContext('2d')!;
  for (const tile of YARD_TILES) drawYardsOnMap(context, findYards(tile), 'rgb(255,0,0)', 'rgb(0,0,255)');
  digest.numbers(context.getImageData(0, 0, 8, 8).data);
});
record('railwayBridge', (digest) => {
  for (let tile = 0; tile < 65 * 67; tile++) {
    const [originX, originY] = originOf(tile);
    const mesh = new TileMeshBuilder();
    buildRailwayBridge(mesh, addBox, { originX, originY, tileSize: 500, wet: (x, y) => isInPond(Math.floor((x + 15000) / 500) + Math.floor((y + 17000) / 500) * 65, x, y) });
    const built = mesh.out([]);
    if (built) digest.number(tile).numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
  }
});
record('siteFences', (digest) => {
  const buildings = plan.workerCity.buildings;
  for (let tile = 0; tile < 65 * 67; tile++) {
    const [originX, originY] = originOf(tile);
    const mesh = new SubTileMeshBuilder();
    addSiteFences({ solids: mesh, originX, originY, segments: roadSegmentsAt(tile), tile, first: buildings.firstInTile[tile], buildings });
    const built = mesh.out([]);
    if (built) digest.number(tile).numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
  }
});

record('facadeGrid', (digest) => {
  const dice = createDice(94);
  for (let i = 0; i < 20000; i++) {
    const grid = facadeGrid(dice.between(2, 90), dice.between(2, 70), dice.below(10), dice.unit(), i % 2 ? 0 : 1 + dice.below(7));
    digest.numbers([grid.floorCount, grid.floorHeight, grid.firstFloorY, grid.bayCount, grid.bayWidth, grid.seed]);
  }
});
record('windowTrim', (digest) => {
  const dice = createDice(95);
  for (let i = 0; i < 3000; i++) {
    const style = dice.below(2);
    const grid = facadeGrid(dice.between(4, 60), dice.between(6, 30), style, dice.unit());
    const facade = { facadeLength: 0, style, baseY: dice.between(0, 2), houseSeed: grid.seed, g: grid, col: [dice.between(20, 255), dice.between(20, 255), dice.between(20, 255)], shop: dice.below(2) };
    addWindowTrim(
      (kind, along, y, scaleX, color, scaleY = 1) => digest.text(kind).numbers([along, y, scaleX, color, scaleY]),
      { ...facade, ok: (along, floor, halfWidth) => (along * 7 + floor * 3 + halfWidth) % 10 > 1 },
    );
  }
});

record('buildingHits', (digest) => {
  const dice = createDice(96);
  for (const tile of TILES) {
    const [left, bottom] = originOf(tile);
    for (let i = 0; i < 1500; i++) {
      const [x, y, angle, half] = [left + dice.between(-20, 520), bottom + dice.between(-20, 520), dice.between(-4, 4), dice.between(0.1, 6)];
      digest.numbers([
        Number(buildingHits.in(tile, x, y)),
        Number(buildingHits.in(tile, x, y, 32)),
        Number(buildingHits.hitsSquare(tile, x, y, half)),
        Number(buildingHits.hitsAtOffsets(tile, x, y, angle, [[half * 2, half], [-half, 0]])),
        Number(isInPond(tile, x, y)),
        buildingHits.ray(tile, x, y, Math.cos(angle), Math.sin(angle), 30, half * 2),
      ]);
    }
  }
});
record('bridgeApproach', (digest) => {
  const dice = createDice(97);
  for (let i = 0; i < 5000; i++) digest.number(Number(isOnBridgeApproach(dice.between(4560, 5040), dice.between(-1520, -1180), dice.between(0, 3))));
});
record('moika', (digest) => {
  const dice = createDice(98);
  for (const tile of TILES) {
    const [left, bottom] = originOf(tile);
    const roads = plan.roadsByTileWorkerCity.get(tile) || [];
    for (let i = 0; i < 600; i++) digest.number(Number(isNearMoikaRoad(roads, left + dice.between(0, 500), bottom + dice.between(0, 500))));
  }
});
const lampsStarted = performance.now();
record('lamps', (digest) => {
  let count = 0;
  for (let tile = 0; tile < 4355; tile++) {
    // игра помнит соседей моста с первой построенной плитки, и фонари зависят от порядка загрузки; здесь каждая плитка первая
    for (const road of plan.roadsByTileWorkerCity.get(tile) || []) road.nearbySegments = undefined;
    const lamps = placeStreetLamps(tile);
    count += lamps.length / 5;
    digest.numbers(lamps);
  }
  console.log(`фонарей: ${count}, мс: ${Math.round(performance.now() - lampsStarted)}`);
});

// какие фасады обмерены, здесь условно: сами фасады сверяют отдельно
voLayer.owner = (_, id, __, edge = 0) => ((id * 31 + edge / 2) % 9 ? null : ({} as never));
let texts: string[] = [];
let drawing: any;
/** Холст плитки: отпечаток каждой начинается заново, написанное запоминается. */
globalThis.OffscreenCanvas = class {
  width = 1;
  getContext() {
    return new Proxy(this, {
      set: (canvas, name, value) => {
        if (name == 'textBaseline') drawing = new FakeCanvas(1, 1).getContext('2d');
        drawing[name] = value;
        return true;
      },
      get: (canvas, name) => {
        if (name == 'canvas') return canvas;
        if (!drawing || name == 'setTransform' || name == 'clearRect') return () => {};
        if (name == 'fillText') return (text: string, ...at: number[]) => (texts.push(text), drawing.fillText(text, ...at));
        return drawing[name];
      },
    });
  }
} as never;
drawing = {};
const signTiles = [...TILES, ...Array.from({ length: 200 }, (_, i) => 900 + i * 13)];
for (const [name, tiles] of [['signs.center', TILES], ['signs.city', signTiles]] as const) {
  record(name, (digest) => {
    let boards = 0;
    for (const tile of tiles) {
      texts = [];
      const [left, bottom] = originOf(tile);
      const signs: any = buildShopSigns(tile, left, bottom, []);
      if (!signs.facadeLights) { digest.text('нет домов'); continue; }
      digest.numbers(signs.facadeLights).text(texts.join('|'));
      const lights: number[] = [...signs.facadeLights];
      if (signs.sign) {
        boards += signs.sign.positions.length / 16;
        digest.numbers(signs.sign.positions).numbers(signs.sign.normals).numbers(signs.sign.colors).numbers(signs.sign.uvs).numbers(signs.sign.indices);
        digest.number(signs.signImageHeight).numbers(signs.simg.slice(0, 24));
      }
      for (const road of plan.roadsByTileWorkerCity.get(tile) || []) road.nearbySegments = undefined;
      addWindowLights(tile, lights, left, bottom);
      digest.numbers(lights.slice(signs.facadeLights.length));
    }
    console.log(`${name}: досок ${boards}`);
  });
}

record('yards.real', (digest) => {
  for (let tile = 0; tile < 65 * 67; tile++) digest.numbers(tileYardPlots(tile, ...(originOf(tile) as [number, number])).flat());
});
record('street_props', (digest) => {
  for (const tile of [...TILES, ...Array.from({ length: 100 }, (_, i) => 700 + i * 29)]) {
    const [originX, originY] = originOf(tile);
    const dice = createDice(tile);
    const spots = (count: number) => Array.from({ length: count }, () => [dice.between(0, 500), 0, -dice.between(0, 500), 0, 0, 0, 0, 0]).flat();
    const [porch, trafficLight, stop, mdoor] = [spots(30), spots(20), spots(5), spots(3)];
    const cars = Array.from({ length: 40 }, () => [dice.between(0, 500), -dice.between(0, 500), 0, 0]).flat();
    const drawn = openKit();
    const looseProps: number[] = [];
    Object.assign(drawn.kit, createLooseKit(looseProps as never, originX, originY));
    for (const road of plan.roadsByTileWorkerCity.get(tile) || []) road.nearbySegments = undefined;
    placeStreetProps({
      instances: { porch, trafficLight, stop, mdoor } as never, originX, originY, tile, cars,
      segments: roadSegmentsAt(tile),
      propKit: drawn.kit as never,
      looseProps: looseProps as never,
      roads: (plan.roadsByTileWorkerCity.get(tile) || []).filter((road) => road.roadClass < 6),
      isOnLawn: (x, y) => hash01(Math.floor(x / 30), Math.floor(y / 30) + 2) < 0.3,
      snowMesh: drawn.snow,
    });
    digest.numbers(looseProps);
    printKit(digest, drawn);
  }
});

writeFileSync(new URL('../crates/city/tests/props.json', import.meta.url), JSON.stringify(prints, null, 2) + '\n');
if (YARD_TILES.length < 20) throw new Error('дворов слишком мало для сверки');
console.log(`отпечатков: ${Object.keys(prints).length}, плиток с дворами: ${YARD_TILES.length}`);
