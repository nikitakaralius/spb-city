import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import type { Road } from '../src/engine/shared/city/decode/roads-and-water.ts';
import type { Vec2 } from '../src/engine/shared/math/vec3.ts';

interface Point {
  x: number;
  y: number;
}

type Segment = ReturnType<typeof segmentsOf>[number];

/** место у дороги: сколько метров от начала отрезка и с какой стороны */
interface RoadSpot extends Point {
  along: number;
  side: number;
  segment: Segment;
}

interface Arena {
  name: string;
  kind: string;
  center: number[];
  radius: number;
  spots: Point[];
  cars: (Point & { yaw: number })[];
  scooters: (Point & { yaw: number })[];
}

const { decodeCity } = await import('../src/engine/shared/city/decode.ts');
const { projectLonLat, tileIndexAt } = await import('../src/engine/shared/city/grid.ts');
const { createBuildingHitTest } = await import('../src/engine/page/city/queries.ts');

const CENTER: [name: string, lon: number, lat: number][] = [
  ['Сенная площадь', 30.3185, 59.9275],
  ['Невский и Казанский', 30.326, 59.9345],
  ['Литейный проспект', 30.3485, 59.9395],
  ['Петроградская сторона', 30.3095, 59.9635],
  ['Васильевский остров', 30.278, 59.9425],
  ['Коломна', 30.29, 59.9225],
  ['Владимирская площадь', 30.348, 59.9275],
  ['Исаакиевская площадь', 30.307, 59.931],
];
const DISTRICTS: [name: string, lon: number, lat: number][] = [
  ['Комендантская площадь', 30.259, 60.008],
  ['Проспект Просвещения', 30.334, 60.0515],
  ['Мурино', 30.432, 60.0585],
  ['Приморская', 30.219, 59.9445],
  ['Московская площадь', 30.322, 59.8515],
  ['Купчино', 30.391, 59.844],
  ['Кудрово', 30.504, 59.9],
];
/** Бой вплотную: название, место, радиус. Точка места лежит внутри стен, от неё считается, куда можно дойти. */
const TIGHT: [name: string, lon: number, lat: number, radius: number][] = [
  ['Петропавловская крепость', 30.3165, 59.9502, 210],
  ['Апраксин двор', 30.329, 59.9305, 200],
  ['Новая Голландия', 30.2885, 59.9295, 180],
  ['Красный треугольник', 30.279, 59.9095, 210],
  ['Кресты', 30.366, 59.955, 200],
];
const RADIUS = 600;
const SPOTS = { inner: 28, all: 56 };
const INNER = RADIUS * 0.6;
const CARS = 32;
const SCOOTERS = { open: 64, tight: 10, fromSpots: 4 };
const LEAST = { spots: 40, inner: 20, land: 0.8 };
const GROUND = 0.15;
const MAIN_ROAD = 3;
const STEP = 6;
const WALL_NEAR = 30;
const CAR = { length: 2.6, width: 1.1, gap: 1.2, fromCorner: 14 };

const read = (path: string) => readFileSync(new URL(`../${path}`, import.meta.url));
const city = decodeCity(new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])), false);
const inHouse = createBuildingHitTest(city.buildings);

/** То же правило, что у isWaterAt в движке: он тянет за собой всю страницу, поэтому здесь своё. */
const isWaterAt = (x: number, y: number) => {
  let inside = false;
  for (const { outline: p } of city.waterByTile.get(tileIndexAt(x, y)) ?? [])
    for (let i = 0, last = p.length - 2; i < p.length; last = i, i += 2)
      if (p[i + 1] > y !== p[last + 1] > y && x < ((p[last] - p[i]) * (y - p[i + 1])) / (p[last + 1] - p[i + 1]) + p[i]) inside = !inside;
  return inside;
};

const turns = (count: number) => Array.from({ length: count }, (_, i) => (i / count) * Math.PI * 2);
const around = (x: number, y: number, radius: number, count = 12) => turns(count).map((turn) => [x + Math.sin(turn) * radius, y + Math.cos(turn) * radius]);
const isFree = (x: number, y: number) => !inHouse(x, y) && !isWaterAt(x, y);

const segmentsOf = (road: Road) =>
  Array.from({ length: road.points.length / 2 - 1 }, (_, i) => {
    const [x, y, toX, toY] = road.points.slice(i * 2, i * 2 + 4);
    const length = Math.hypot(toX - x, toY - y);
    return { road, x, y, length, ux: (toX - x) / length, uy: (toY - y) / length, low: !road.isBridge && Math.max(road.z?.[i] ?? 0, road.z?.[i + 1] ?? 0) < 0.1 };
  }).filter(({ length }) => length > 0.5);

const distanceTo = ({ x, y, ux, uy, length }: Segment, px: number, py: number) => {
  const along = Math.min(length, Math.max(0, (px - x) * ux + (py - y) * uy));
  return Math.hypot(x + ux * along - px, y + uy * along - py);
};

/** Дальние друг от друга места: каждое следующее дальше всего от уже выбранных. */
const spread = <Spot extends Point>(candidates: Spot[], count: number, [x, y]: number[], ready: Spot[] = []) => {
  const apart = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);
  const rest = candidates.map((spot) => ({ spot, away: Math.min(1e6 - apart(spot, { x, y }), ...ready.map((one) => apart(spot, one))) }));
  const chosen = [...ready];
  while (chosen.length < count && rest.length) {
    const best = rest.reduce((a, b) => (b.away > a.away ? b : a));
    chosen.push(best.spot);
    for (const one of rest) one.away = Math.min(one.away, apart(one.spot, best.spot));
  }
  return chosen;
};

const isAwayFrom = (others: Point[]) => ({ x, y }: Point) => others.every((other) => Math.hypot(x - other.x, y - other.y) > SCOOTERS.fromSpots);

const alongRoads = (segments: Segment[], offset: number, center: number[], edge: number, isGood: (spot: RoadSpot) => boolean) =>
  segments.flatMap((segment) => {
    const { road, x, y, ux, uy, length } = segment;
    const count = Math.floor(length / STEP);
    return [1, -1].flatMap((side) =>
      Array.from({ length: count }, (_, i) => {
        const along = (i + 0.5) * (length / count);
        const aside = (road.w / 2 + offset) * side;
        return { x: x + ux * along + uy * aside, y: y + uy * along - ux * aside, along, side, segment };
      }).filter((spot) => Math.hypot(spot.x - center[0], spot.y - center[1]) < edge && isGood(spot)),
    );
  });

/** Закутки за заборами. В данных города заборов нет, поэтому проверено в самой игре. */
const FENCED = [[-97, 1154], [-2144, -3206], [-2092, -3206]];
const FENCED_NEAR = 25;
const CLOSE = { step: 2, room: 3, spots: 48, least: 30 };

/** Места внутри стен, куда можно дойти от середины, не переходя воду. */
const createTight = ([name, lon, lat, radius]: [name: string, lon: number, lat: number, radius: number]) => {
  const center = projectLonLat(lon, lat).map(Math.round);
  const { step } = CLOSE;
  const side = Math.floor(radius / step);
  const placeOf = (column: number, row: number) => [center[0] + column * step, center[1] + row * step];
  const isOpen = (column: number, row: number) => Math.hypot(column, row) * step < radius && isFree(...(placeOf(column, row) as Vec2));
  const seen = new Set();
  const pieces: number[][][] = [];
  for (let start = -side; start <= side; start++)
    for (let row = -side; row <= side; row++) {
      if (seen.has(`${start},${row}`) || !isOpen(start, row)) continue;
      const piece = [[start, row]];
      seen.add(`${start},${row}`);
      for (const [column, line] of piece)
        for (const [right, up] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const next = [column + right, line + up];
          if (seen.has(`${next}`) || !isOpen(...(next as Vec2))) continue;
          seen.add(`${next}`);
          piece.push(next);
        }
      pieces.push(piece);
    }
  const largest = pieces.reduce((best, piece) => (piece.length > best.length ? piece : best));
  const wide = largest.map(([column, row]) => placeOf(column, row)).filter(([x, y]) => Math.hypot(x - center[0], y - center[1]) < radius - 15 && around(x, y, CLOSE.room, 8).every((place) => isFree(...(place as Vec2))) && FENCED.every(([toX, toY]) => Math.hypot(x - toX, y - toY) > FENCED_NEAR));
  const places = wide.map(([x, y]) => ({ x, y }));
  const inner = places.filter(({ x, y }) => Math.hypot(x - center[0], y - center[1]) < radius * 0.6);
  const spots = spread(places, CLOSE.spots, center, spread(inner, CLOSE.spots / 2, center));
  const share = Math.round((largest.length / ((Math.PI * radius ** 2) / step ** 2)) * 100);
  console.log(`${name}: центр ${center}, радиус ${radius}, свободно и связано ${share}%, мест ${spots.length}`);
  if (spots.length < CLOSE.least) throw new Error(`${name}: арена не годится`);
  const scooters = spread(places.filter(isAwayFrom(spots)), SCOOTERS.tight, center).map((place, i) => ({ ...place, yaw: i % Math.PI }));
  return { name, kind: 'Tight', center, radius, spots, cars: [], scooters };
};

const createArena = (kind: string) => ([name, lon, lat]: [name: string, lon: number, lat: number]) => {
  const wallsAt = kind === 'District' ? [10, 20, WALL_NEAR, 45, 60, 80] : [10, 20, WALL_NEAR];
  const center = projectLonLat(lon, lat).map(Math.round);
  const near = city.roads.flatMap(segmentsOf).filter((segment) => distanceTo(segment, ...(center as Vec2)) < RADIUS + 50);
  const streets = near.filter(({ road, low }) => low && road.nameIndex && road.roadClass <= MAIN_ROAD && road.w >= 5);
  const raised = near.filter(({ low }) => !low);
  const awayFromBridges = ({ x, y }: Point) => raised.every((segment) => distanceTo(segment, x, y) > segment.road.w / 2 + 12);

  const isPavement = (spot: RoadSpot) =>
    isFree(spot.x, spot.y) &&
    around(spot.x, spot.y, 1.2, 8).every((place) => isFree(...(place as Vec2))) &&
    around(spot.x, spot.y, 6).every((place) => !isWaterAt(...(place as Vec2))) &&
    awayFromBridges(spot) &&
    streets.every((segment) => distanceTo(segment, spot.x, spot.y) > segment.road.w / 2 + 0.5) &&
    wallsAt.some((radius) => around(spot.x, spot.y, radius).filter((place) => inHouse(...(place as Vec2))).length >= 3);

  const headingOf = ({ side, segment: { ux, uy } }: RoadSpot) => Math.atan2(ux * side, uy * side);
  const goesRight = ({ side, segment: { road } }: RoadSpot) => {
    const only = road.rules?.direction || (road.isOneWay ? 1 : 0);
    return !only || only === side;
  };
  const isParking = (spot: RoadSpot) => {
    const { segment, along, side } = spot;
    if (segment.road.w < 7 || !goesRight(spot) || along < CAR.fromCorner || segment.length - along < CAR.fromCorner) return false;
    const [ux, uy] = [segment.ux * side, segment.uy * side];
    const body = [-1, 0, 1].flatMap((forward) =>
      [-1, 1].map((right) => [
        spot.x + ux * forward * CAR.length + uy * right * CAR.width,
        spot.y + uy * forward * CAR.length - ux * right * CAR.width,
      ]));
    return (
      body.every((place) => isFree(...(place as Vec2))) &&
      awayFromBridges(spot) &&
      near.every((other) => other.road === segment.road || distanceTo(other, spot.x, spot.y) > other.road.w / 2 + 3)
    );
  };

  const pavements = alongRoads(streets, 1.6, center, RADIUS - 40, isPavement);
  const isInner = ({ x, y }: Point) => Math.hypot(x - center[0], y - center[1]) < INNER;
  const spots = spread(pavements, SPOTS.all, center, spread(pavements.filter(isInner), SPOTS.inner, center));
  const cars = spread(alongRoads(streets, -CAR.gap, center, RADIUS - 60, isParking), CARS, center).map((spot) => ({ ...spot, yaw: headingOf(spot) }));

  const scooters = spread(pavements.filter(isAwayFrom([...spots, ...cars])), SCOOTERS.open, center).map((spot) => ({ ...spot, yaw: headingOf(spot) }));

  const grid = Array.from({ length: 121 * 121 }, (_, i) => [((i % 121) - 60) * 10, (Math.floor(i / 121) - 60) * 10]).filter(([x, y]) => Math.hypot(x, y) <= RADIUS);
  const land = grid.filter(([x, y]) => !isWaterAt(center[0] + x, center[1] + y)).length / grid.length;
  const inner = spots.filter(isInner).length;
  const apart = (list: Point[]) => Math.min(...list.flatMap((a, i: number) => list.slice(i + 1).map((b) => Math.hypot(a.x - b.x, a.y - b.y))));
  const streetOf = ({ segment }: RoadSpot) => city.names[segment.road.nameIndex - 1];
  console.log(`${name}: центр ${center}, суши ${Math.round(land * 100)}%, мест ${spots.length} (через ${Math.round(apart(spots))} м), ближе к центру ${inner}, машин ${cars.length} (через ${Math.round(apart(cars))} м), самокатов ${scooters.length} (через ${Math.round(apart(scooters))} м)`);
  console.log(`  ${[...new Set([...spots, ...cars].map(streetOf))].join(', ')}`);
  if (land < LEAST.land || spots.length < LEAST.spots || inner < LEAST.inner || cars.length < CARS || scooters.length < SCOOTERS.open) throw new Error(`${name}: арена не годится`);
  return { name, kind, center, radius: RADIUS, spots, cars, scooters };
};

const float = (value: number) => {
  const text = value.toFixed(2).replace(/0$/, '');
  return text === '-0.0' ? '0.0' : text;
};
const list = (items: string[]) => items.map((item) => `${item},`).join('\n');
const standing = (places: Arena['cars']) => list(places.map(({ x, y, yaw }) => `(${float(x)}, ${float(y)}, ${float(GROUND)}, ${float(yaw)})`));
const rust = (arenas: Arena[]) => `// Создано из данных города командой node client/scripts/arenas.ts, руками не править. После неё нужна npm run bake.
#![allow(clippy::approx_constant)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Center,
    District,
    /// Маленькое место внутри стен, без машин.
    Tight,
}

/// Место боя. y растёт на север, курс считается от севера по часовой стрелке.
pub struct Arena {
    pub name: &'static str,
    pub kind: Kind,
    /// Карта места для ботов, её читает battle/bots/field.rs.
    pub field: &'static [u8],
    pub center: (f32, f32),
    /// Радиус первого круга.
    pub radius: f32,
    /// Точки, где можно встать и куда сходится круг.
    pub spots: &'static [(f32, f32)],
    /// Машины у обочины: x, y, высота, курс.
    pub cars: &'static [(f32, f32, f32, f32)],
    /// Самокаты на тротуарах, так же.
    pub scooters: &'static [(f32, f32, f32, f32)],
}

pub const ARENAS: &[Arena] = &[
${list(arenas.map(({ name, kind, center, radius, spots, cars, scooters }, i) => `Arena {
name: "${name}",
kind: Kind::${kind},
field: include_bytes!("../fields/${String(i).padStart(2, '0')}.bin"),
center: (${center.map(float)}),
radius: ${float(radius)},
spots: &[${list(spots.map(({ x, y }) => `(${float(x)}, ${float(y)})`))}],
cars: &[${standing(cars)}],
scooters: &[${standing(scooters)}],
}`))}
];
`;

const path = fileURLToPath(new URL('../../server/src/arenas.rs', import.meta.url));
writeFileSync(path, rust([...CENTER.map(createArena('Center')), ...DISTRICTS.map(createArena('District')), ...TIGHT.map(createTight)]));
execFileSync('rustfmt', ['--edition', '2024', '--config-path', fileURLToPath(new URL('../../server/', import.meta.url)), path]);
