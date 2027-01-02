/**
 * Снимает поток машин, трамваи, кортеж и суда старой игры шаг за шагом, с одним зерном случая.
 * Отпечатки каждой секунды кладёт в crates/world/tests/traffic.json, сами числа в reference/traffic-steps.json.
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';

let state = 0;
const random = () => {
  state = (state + 0x6d2b79f5) >>> 0;
  let value = Math.imul(state ^ (state >>> 15), state | 1);
  value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
  return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
};
// модули запоминают Math.random при загрузке, поэтому подмена раньше их
Math.random = random;
performance.now = () => 0;

const { decodeCity } = await import('../../client/src/engine/shared/city/decode.ts');
const { buildTrafficSignals } = await import('../../client/src/engine/shared/traffic/signals.ts');
const { createCarTraffic, nodeKey } = await import('../../client/src/engine/page/traffic/cars.ts');
const { createMotorcade } = await import('../../client/src/engine/page/traffic/motorcade.ts');
const { createShipTraffic } = await import('../../client/src/engine/page/traffic/ships.ts');
const { createTrams } = await import('../../client/src/engine/page/traffic/trams.ts');
const { trafficLightState } = await import('../../client/src/engine/page/traffic/signals.ts');
const { createDigest } = await import('./lib/digest.ts');

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));

/** функции улицы живут в модуле, который тянет за собой всю страницу: берём их текстом */
const streetSource = readFileSync(new URL('src/engine/page/traffic/street-traffic.ts', client), 'utf8');
const takeFunction = (name: string, next: string) => {
  const from = streetSource.indexOf(`export const ${name}`);
  const code = stripTypeScriptTypes(streetSource.slice(from, streetSource.indexOf(next, from)).replace('export ', ''));
  return code;
};
const randomCarModel = new Function(`${takeFunction('randomCarModel', 'export const movingCars')}; return randomCarModel;`)() as (random: number) => number;

const scenes = [
  { name: 'Невский', at: [700.8, -424.2], yaw: 106 * (Math.PI / 180), seed: 11, seconds: 60, night: 0, win: 0, wet: 0, motorcade: 0 },
  { name: 'Лиговский ночью', at: [1900, -900], yaw: 0.4, seed: 23, seconds: 60, night: 0.8, win: 0, wet: 0.3, motorcade: 0 },
  { name: 'Васильевский зимой', at: [-1500, 300], yaw: 3, seed: 37, seconds: 60, night: 0, win: 1, wet: 0, motorcade: 0 },
  { name: 'Кортеж на Невском', at: [700.8, -424.2], yaw: 106 * (Math.PI / 180), seed: 41, seconds: 90, night: 0, win: 0, wet: 0, motorcade: 12 },
  { name: 'Кортеж на Московском', at: [200, -4200], yaw: 0.2, seed: 59, seconds: 90, night: 0, win: 0, wet: 0, motorcade: 10 },
];

const STEP = 1 / 30;
/** ноль со знаком минус в машинах ничего не значит */
const plain = (rows: number[][]) => rows.flat().map((value) => (value ?? 0) + 0);
const flag = (value: unknown) => +!!value;

/** вода с островами и мостом, обе стороны считают её одинаково */
const isWater = (x: number, y: number) => Math.abs(y - 60 * Math.sin(x / 400)) < 190 && (x % 700) ** 2 + (y - 40) ** 2 > 2500;
const isBridge = (x: number) => Math.abs(x - 350) < 12;

const prints: Record<string, unknown> = {};
const values: Record<string, unknown> = {};

const city0 = decodeCity(pack.slice(), true);
const signals0 = buildTrafficSignals(city0);
prints['светофоры'] = [signals0.list.length, signals0.at.size];

for (const scene of scenes) {
  state = scene.seed;
  const city = decodeCity(pack.slice(), true);
  const signals = buildTrafficSignals(city);
  const roadsByNode = new Map();
  for (const road of city.roads) {
    if (road.roadClass > 4) continue;
    for (let point = 0; point < road.points.length / 2; point++) {
      const key = nodeKey(road.points[point * 2], road.points[point * 2 + 1]);
      if (!roadsByNode.has(key)) roadsByNode.set(key, []);
      roadsByNode.get(key).push([road, point]);
    }
  }
  const [startX, startY] = scene.at;
  const roads = city.roads.filter((road) => {
    if (road.roadClass > 3 || road.points.length < 4) return false;
    for (let i = 0; i < road.points.length; i += 2) {
      if (Math.abs(road.points[i] - startX) < 700 && Math.abs(road.points[i + 1] - startY) < 700) return true;
    }
    return false;
  });
  const player = { x: startX, y: startY, eyeHeight: 2, yaw: scene.yaw, g: 0 };
  const cars: any[] = [];
  const people: any[] = Array.from({ length: 24 }, (_, i) => ({
    x: startX + ((i * 37) % 240) - 120,
    y: startY + ((i * 53) % 200) - 100,
    z: 0,
    yaw: i * 0.7,
    speed: 1.2,
    isOnRoad: flag(i % 3 === 0),
    waitTime: i % 3 === 1 ? 1 : 0,
  }));
  const standing: any[] = roads.slice(0, 40).map((road, i) => ({
    x: road.points[0] + 3,
    y: road.points[1] + 2,
    z: 0,
    yaw: i * 0.3,
    kind: 0,
    colorSeed: 0.5,
    lit: 0,
    on: flag(i % 5 !== 0),
  }));
  const playerCar = { x: startX + 60, y: startY + 30, g: 0, a: scene.yaw, speed: 5, sideSpeed: 0.3 };
  let time = scene.seed * 1.7;
  const trams = createTrams(city);
  trams.signals = signals.list;
  trams.lightStateOf = (phase: number) => trafficLightState(time, phase);
  const isShut = (road: any) => !!road.nameIndex && city.names[road.nameIndex - 1] == 'Дворцовый мост';
  const news: number[] = [];
  let siren: number[] = [];
  let isAnnounced = 0;
  let motorcade: ReturnType<typeof createMotorcade>;
  const traffic = createCarTraffic({
    city,
    trafficSignals: signals,
    nodeIx: roadsByNode,
    cars,
    people,
    still: standing,
    player,
    trams: () => trams,
    tramPassengers: () => null,
    getConditions: () => ({ night: scene.night, win: scene.win, wet: scene.wet }) as any,
    time: () => time,
    walk: () => !scene.motorcade,
    playerCar: () => (scene.motorcade ? playerCar : null),
    shut: isShut,
    densityFactor: () => 1,
    roads: () => roads,
    kind: randomCarModel,
    beforeSpawn: (dt: number) => motorcade.step(dt),
  });
  motorcade = createMotorcade({
    traffic,
    city,
    cars,
    player,
    isOnTramTrack: new Function(
      'vectorLength', 'clamp', 'tileStreamingState',
      `let tramRailsByCell; ${takeFunction('isOnTramRails', 'let crossingsByCell')}; return isOnTramRails;`,
    )((x: number, y: number) => Math.sqrt(x * x + y * y), (value: number, low: number, high: number) => Math.min(high, Math.max(low, value)), { city }),
    shut: isShut,
    roads: () => roads,
    ok: () => false,
    say: () => (isAnnounced = 1),
    siren: (car: any, distance: number) => (siren = [car ? car.x : 0, distance]),
  });
  trams.findBlockDistance = traffic.block;
  trams.free = traffic.free;
  const seconds: string[] = [];
  const raw: unknown[] = [];
  for (let step = 1; step <= scene.seconds * 30; step++) {
    time += STEP;
    player.x += Math.sin(player.yaw) * 1.5 * STEP;
    player.y += Math.cos(player.yaw) * 1.5 * STEP;
    player.yaw += 0.1 * STEP;
    for (const person of people) {
      if (!person.isOnRoad) continue;
      person.x += Math.sin(person.yaw) * person.speed * STEP;
      person.y += Math.cos(person.yaw) * person.speed * STEP;
    }
    playerCar.x += Math.sin(playerCar.a) * 2 * STEP;
    playerCar.y += Math.cos(playerCar.a) * 2 * STEP;
    if (scene.motorcade && step === scene.motorcade * 30) news.push(flag(motorcade.start(1)));
    trams.step(STEP, player, flag(!scene.motorcade) as any, (x, y) => 2 + Math.sin(x / 90) * Math.cos(y / 70) * 0.5, (tram, doors) => news.push(0, flag(doors)));
    siren = [];
    isAnnounced = 0;
    traffic.step(STEP);
    if (siren.length) news.push(...siren, isAnnounced);
    const isSecond = step % 30 === 0;
    if (isSecond || step < 30) {
      const row = {
        step,
        want: traffic.want,
        news: news.splice(0),
        cars: cars.map((car) => [car.kind, flag(car.bus), car.colorSeed, car.x, car.y, car.z, car.yaw, car.pitch, car.speed, car.sideShift]),
        trams: [...(trams as any)].map((tram) => [tram.x, tram.y, tram.z, tram.headingX, tram.headingY, tram.speed, tram.wait, tram.pathDistance, tram.stopDistance]),
      };
      const digest = createDigest().numbers([row.want]).numbers(row.news).numbers(plain(row.cars)).numbers(plain(row.trams));
      seconds.push(digest.hex);
      raw.push(row);
    }
  }
  prints[scene.name] = seconds;
  values[scene.name] = raw;
  console.log(scene.name, cars.length, (trams as any).length, JSON.stringify((raw.at(-1) as any).news.length));
}

for (const [name, at, isIcy] of [['суда', [200, 0], false], ['суда во льду', [-900, 60], true]] as const) {
  state = 7;
  const ships = createShipTraffic(isWater, isBridge) as any;
  ships.ice = flag(isIcy);
  for (const [x, y, kind] of [[-40, 190, 2], [-120, 185, 1], [210, 250, 1], [420, 320, 0], [-700, 250, 3], [900, -180, 5]]) ships.berth(x, y, kind);
  const player = { x: at[0], y: at[1] };
  const seconds: string[] = [];
  const raw: unknown[] = [];
  const list = (ships: any[]) => ships.map((ship) => [ship.kind, ship.x, ship.y, ship.heading, ship.speed, ship.colorSeed, ship.roll ?? 0]);
  for (let step = 1; step <= 120 * 30; step++) {
    player.x += 2 * STEP;
    ships.step(STEP, player);
    if (step % 30 === 0) {
      const row = { step, ships: list([...ships]), moored: list(ships.moor) };
      seconds.push(createDigest().numbers(plain(row.ships)).numbers(plain(row.moored)).hex);
      raw.push(row);
    }
  }
  prints[name] = seconds;
  values[name] = raw;
  console.log(name, ships.length, ships.moor.length);
}

const models = Array.from({ length: 2000 }, (_, i) => randomCarModel(i / 2000));
prints['модели'] = createDigest().numbers(models).hex;

const game = new URL('../', import.meta.url);
mkdirSync(new URL('reference/', game), { recursive: true });
writeFileSync(new URL('reference/traffic-steps.json', game), JSON.stringify(values));
writeFileSync(new URL('crates/world/tests/traffic.json', game), `${JSON.stringify(prints, null, 1)}\n`);
