/** Снимает отпечатки езды, высот, разметки и знаков. Кладёт в crates/shared/tests/driving.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { buildBridgeCeiling } from '../../client/src/engine/shared/city/road-fixes.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { dynamics } from '../../client/src/engine/shared/driving/drive.ts';
import type { DrivenCar } from '../../client/src/engine/shared/driving/drive.ts';
import { followRoad, roadSurface } from '../../client/src/engine/shared/driving/road-surface.ts';
import { vehicles } from '../../client/src/engine/shared/driving/vehicles.ts';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { roadControls } from '../../client/src/engine/shared/driving/road-controls.ts';
import { roadLines } from '../../client/src/engine/shared/driving/road-lines.ts';
import { roadObstacles } from '../../client/src/engine/shared/driving/road-obstacles.ts';
import { roadPosts } from '../../client/src/engine/shared/driving/road-posts.ts';
import type { PostGroup, PostSite } from '../../client/src/engine/shared/driving/road-posts.ts';
import { installRoadSigns, roadArrow } from '../../client/src/engine/shared/driving/road-render-signs.ts';
import { createRoadRenderer } from '../../client/src/engine/shared/driving/road-render.ts';
import type { RoadLayer } from '../../client/src/engine/shared/driving/road-render.ts';
import { roadStrips } from '../../client/src/engine/shared/driving/road-strips.ts';
import { bucketByGrid } from '../../client/src/engine/worker/tiles/grid-index.ts';
import { createDice, createDigest } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, true);

const prints: Record<string, string> = {};
type Digest = ReturnType<typeof createDigest>;
const record = (name: string, run: (digest: Digest) => void) => {
  const digest = createDigest();
  run(digest);
  prints[name] = digest.hex;
};
const flag = (value: unknown) => +!!value;

for (const profile of [undefined, ...vehicles]) {
  record(`drive.${profile?.id ?? 'stock'}`, (digest) => {
    const dice = createDice(71);
    for (let trip = 0; trip < 12; trip++) {
      const drive = dynamics.createDrive();
      const car = { a: 0, speed: 0, sideSpeed: 0, w: 0, steerAngle: 0, forwardAcceleration: 0, throttle: 0, gear: 1, rpm: 900, vehicleProfile: profile } as DrivenCar;
      for (let leg = 0; leg < 40; leg++) {
        const axis = [1, 1, 1, 0.5, 0, -1][dice.below(6)];
        const steering = [0, 0, 1, -1, 0.4, -0.7][dice.below(6)];
        const handbrake = dice.below(7) === 0;
        const clutch = dice.below(7) === 0;
        const shift = dice.below(4) === 0;
        const grip = [1, 1, 0.78, 0.58][dice.below(4)];
        const slope = [0, 0, 0.1, -0.15][dice.below(4)];
        const frames = 5 + dice.below(120);
        for (let frame = 0; frame < frames; frame++) {
          const pedals = dynamics.pedals(car, axis, { KeyS: axis <= 0 && shift, ShiftLeft: shift }, leg % 5 !== 0);
          drive.step(car, [1 / 60, 0.004, 0.03, 0.011][dice.below(4)], { ...pedals, throttle: pedals.throttle * (profile?.power ?? 1), steering, handbrake, clutch, grip, slope });
          digest.numbers([car.a, car.speed, car.sideSpeed, car.w, car.steerAngle, car.rpm, car.gear, car.shiftTime, car.throttle, car.isBraking, car.isHandbrakeOn, car.forwardAcceleration, car.sideAcceleration!]);
          const { slipRear, slipFront, spin, angle, pitch, roll, kick } = drive.state;
          digest.numbers([slipRear, slipFront, spin, angle, pitch, roll, kick]);
        }
        for (const event of drive.state.events.splice(0)) digest.numbers([flag(event.kind === 'up'), event.from, event.to, event.rpm, event.throttle]);
      }
    }
  });
}

const raised = { startBank: [-20, 0], endBank: [20, 0], bridgeLength: 40, leafStart: 15, leafEnd: 25 };
const palace = city.roads.filter((road) => road.nameIndex === city.names.indexOf('Дворцовый мост') + 1).toSorted((a, b) => b.points.length - a.points.length)[0];
raised.startBank = [palace.points[0], palace.points[1]];
raised.endBank = [palace.points.at(-2)!, palace.points.at(-1)!];
raised.bridgeLength = Math.hypot(raised.endBank[0] - raised.startBank[0], raised.endBank[1] - raised.startBank[1]);
raised.leafStart = raised.bridgeLength * 0.4;
raised.leafEnd = raised.bridgeLength * 0.6;
const isWater = (x: number, y: number) => (Math.floor(x) + Math.floor(y)) % 3 === 0;
const ground = roadSurface(city, buildBridgeCeiling(city.roads)!);
const lifted = city.roads.filter((road) => road.isBridge || road.z);

record('surface', (digest) => {
  const dice = createDice(5);
  for (let i = 0; i < 300000; i++) {
    const road = i % 20 ? lifted[dice.below(lifted.length)] : palace;
    const at = dice.below(road.points.length / 2);
    const x = road.points[2 * at] + dice.between(-12, 12);
    const y = road.points[2 * at + 1] + dice.between(-12, 12);
    const level = (road.z?.[at] ?? 0) + dice.between(-0.6, 0.9);
    digest.number(ground(x, y, level, isWater, i % 2 ? raised : null) ?? -1000);
  }
});

record('follow', (digest) => {
  const dice = createDice(6);
  for (let i = 0; i < 40000; i++) {
    const road = lifted[dice.below(lifted.length)];
    const at = dice.below(road.points.length / 2);
    const car = { x: road.points[2 * at] + dice.between(-3, 3), y: road.points[2 * at + 1] + dice.between(-3, 3), a: dice.between(-4, 4), g: (road.z?.[at] ?? 0) + dice.between(0, 0.3), slopePitch: 9, slopeRoll: 9 };
    followRoad(car, vehicles[i % vehicles.length], (x, y, level) => ground(x, y, level, isWater));
    digest.numbers([car.g, car.slopePitch, car.slopeRoll]);
  }
});


const tiles = bucketByGrid(city.roads, (road) => road.points, 30);
const rails = bucketByGrid(city.tram, (line) => line, 30);
const painter = createRoadRenderer(roadArrow, roadLines(), roadStrips());
const controls = roadControls();
const posts = roadPosts();
const obstacles = roadObstacles();
painter.prepareTracks!(tiles, rails);
painter.prepareDeck!({ a: raised.startBank, b: raised.endBank, half: 11, runout: 7 }, palace);

const visits = new Map<string, number>();
for (const road of city.roads) {
  if (road.roadClass > 4) continue;
  for (let i = 0; i < road.points.length; i += 2) {
    const key = `${road.points[i]},${road.points[i + 1]}`;
    visits.set(key, (visits.get(key) ?? 0) + 1);
  }
}
const isJunction = (x: number, y: number) => visits.get(`${x},${y}`)! > 2;
const ROLES = ['center', 'sharedDouble', 'sharedSingle', 'lane', 'edge', 'approach', 'change'];
const describeSite = (digest: Digest, { key, x, y, height, yaw, phase }: PostSite) => digest.text(key).numbers([x, y, height, yaw, phase]);

const marks: Record<string, Digest> = { dash: createDigest(), solid: createDigest(), arrow: createDigest(), crossing: createDigest(), posts: createDigest(), placed: createDigest() };
const counts: Record<string, number> = { dash: 0, solid: 0, arrow: 0, crossing: 0, posts: 0, placed: 0 };
for (const tile of [...tiles.keys()].toSorted((a, b) => a - b)) {
  const roads = tiles.get(tile)!;
  const groups: PostGroup[] = [];
  const isInTile = (x: number, y: number) => tileIndexAt(x, y) === tile;
  const layer: RoadLayer = {
    roads,
    junction: isJunction,
    crossings: controls.gaps(roads),
    tracks: (rails.get(tile) ?? []).map((line) => [line, tile % 2 ? null : Array.from(line.subarray(0, line.length / 2), (_, i) => (i % 9) * 0.5)]),
    blocked: (x, y, height) => height > 0.3 || controls.onRoad(roads, x, y, height),
    emit(key, x, y, height, yaw, phase, options) {
      const site = { key, x, y, height, yaw, phase };
      if (!options.length) groups.push({ ...site, options });
      options.push(site);
      return false;
    },
    curb: tile % 3 ? undefined : (x, y, height, dx, dy, pad, half) => [-half + 0.1 * (x - Math.floor(x)) + pad * 0.01, half - 0.2 * (dx + dy) - height],
    paint(points, road, kind, across, yellow, anchor) {
      const name = kind ?? 'arrow';
      counts[name]++;
      const digest = marks[name].number(road.index).numbers(points.flat());
      if (across) digest.numbers(across).numbers([flag(yellow), ...(anchor as number[])]);
      else if (kind) digest.number(ROLES.indexOf(anchor as string));
    },
  };
  controls.draw(layer);
  painter.tile(layer);
  for (const { options } of groups) {
    marks.posts.number(options.length);
    for (const site of options) describeSite(marks.posts, site);
    counts.posts++;
  }
  posts.select(groups, isInTile, (site) => Math.floor(site.x * 7) % 5 !== 0, (site) => {
    describeSite(marks.placed, site);
    counts.placed++;
  });
}
for (const [name, digest] of Object.entries(marks)) prints[`marks.${name}`] = `${digest.hex} ${counts[name]}`;

record('layout', (digest) => {
  for (const road of city.roads) {
    const layout = painter.layout(road);
    digest.number(painter.dividerMode(road)).number(flag(road.clipDashes)).numbers(layout ? [layout.lanes, layout.width, layout.bits] : []);
  }
});

record('faces', (digest) => {
  for (const road of city.roads) for (const [x, y] of road.controls?.signals ?? []) digest.numbers([flag(controls.faces(road, x, y, 1)), flag(controls.faces(road, x + 0.3, y, -1)), flag(controls.faces(road, x + 9, y, -1))]);
});

const models: Record<string, ReturnType<typeof buildPropGeometry>> = {};
installRoadSigns(models, buildPropGeometry, roadArrow);
record('signs', (digest) => {
  for (const [name, geometry] of Object.entries(models)) {
    digest.text(name);
    for (const attribute of Object.values(geometry.attributes)) digest.numbers((attribute as { array: ArrayLike<number> }).array);
    digest.numbers(geometry.index!.array);
  }
});

record('sidewalk', (digest) => {
  const dice = createDice(8);
  for (let round = 0; round < 40; round++) {
    const size = 12;
    const positions = new Int16Array(size * size * 4);
    for (let i = 0; i < size * size; i++) {
      const isRim = (at: number) => at === 0 || at === size - 1;
      const along = (at: number) => (isRim(at) ? (at ? 10000 : 0) : Math.round((at * 10000) / (size - 1) + dice.between(-300, 300)));
      positions.set([along(i % size), 0, -along(Math.floor(i / size)), dice.below(12) ? 1 : 4], i * 4);
    }
    const indices: number[] = [];
    for (let row = 0; row < size - 1; row++) for (let column = 0; column < size - 1; column++) {
      const a = row * size + column;
      if (dice.below(5)) indices.push(a, a + 1, a + size + 1, a, a + size + 1, a + size);
    }
    const sidewalk = posts.sidewalk(positions, indices, 20);
    for (let i = 0; i < 300; i++) {
      const [x, y, angle] = [dice.between(0, 500), dice.between(0, 500), dice.between(-4, 4)];
      digest.number(flag(sidewalk(x, y))).numbers(sidewalk.span(x, y, Math.cos(angle), Math.sin(angle), dice.between(1, 4), dice.between(2, 20), 500));
    }
  }
});

record('fences', (digest) => {
  const dice = createDice(9);
  const paths: number[][] = [];
  for (let i = 0; i < 4000; i++) {
    const road = city.roads[dice.below(city.roads.length)];
    const offset = dice.between(0, road.w);
    const path = [dice.below(8) ? 1 : 2, dice.below(8) ? 0.8 : 1.5];
    for (let j = 0; j < road.points.length; j += 2) path.push(road.points[j] + offset + dice.between(-1, 1), road.points[j + 1] + dice.between(-1, 1));
    paths.push(path);
  }
  for (const path of obstacles.fences(paths, tileIndexAt, tiles)) digest.numbers(path);
});

record('corridor', (digest) => {
  const dice = createDice(10);
  for (const tile of [...tiles.keys()].toSorted((a, b) => a - b).filter((_, i) => i % 9 === 0)) {
    const { overlaps } = obstacles.corridor(tiles.get(tile)!);
    const [east, north] = [CITY_MIN_X + (tile % TILE_COLUMNS) * 500, CITY_MIN_Y + Math.floor(tile / TILE_COLUMNS) * 500];
    for (let i = 0; i < 200; i++) {
      const [x, y] = [east + dice.between(0, 500), north + dice.between(0, 500)];
      digest.numbers([flag(overlaps(x, y)), flag(overlaps(x, y, dice.between(-4, 4), dice.between(0, 3), dice.between(0, 2)))]);
      const inst = { stop: [x - east, dice.between(0, 1), north - y, dice.between(-4, 4), 0, 0, 0, 0], bench: [x - east, 0.1, north - y, dice.between(-4, 4), 0, 0, 0, 0] };
      const loose = [dice.below(15), x, y, 0, 0];
      obstacles.detail(inst, loose, overlaps, east, north);
      digest.numbers([inst.stop.length, inst.bench.length, loose.length]);
    }
  }
});

writeFileSync(new URL('../crates/shared/tests/driving.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
