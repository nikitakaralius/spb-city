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
const { createVehicleRenderer } = await import('../../client/src/engine/page/traffic/vehicle-render.ts');
const { buildPropGeometry } = await import('../../client/src/engine/page/props/build-shape.ts');
const { buildCarModels } = await import('../../client/src/engine/page/traffic/car-paint.ts');
const { registerServiceCars } = await import('../../client/src/engine/page/traffic/car-models.ts');
const { registerShips } = await import('../../client/src/engine/page/traffic/ships.ts');
const { registerTransit, overheadWireAnchor, isWideRoad } = await import('../../client/src/engine/page/traffic/transit-models.ts');
const { sea } = await import('../../client/src/engine/page/water/waves.ts');
const { createDigest } = await import('./lib/digest.ts');

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));

/** функции улицы живут в модуле, который тянет за собой всю страницу: берём их текстом */
const streetSource = readFileSync(new URL('src/engine/page/traffic/street-traffic.ts', client), 'utf8');
/** next: что идёт следом; без него функция последняя в файле */
const takeFunction = (name: string, next?: string) => {
  const from = streetSource.indexOf(`export const ${name}`);
  const code = stripTypeScriptTypes(streetSource.slice(from, next && streetSource.indexOf(next, from)).replace('export ', ''));
  return code;
};
const packColorAndWheelRoll = new Function(`${takeFunction('packColorAndWheelRoll')}; return packColorAndWheelRoll;`)() as (car: any) => number;
const onRails = (city: any) =>
  new Function(
    'vectorLength', 'clamp', 'tileStreamingState',
    `let tramRailsByCell; ${takeFunction('isOnTramRails', 'let crossingsByCell')}; return isOnTramRails;`,
  )((x: number, y: number) => Math.sqrt(x * x + y * y), (value: number, low: number, high: number) => Math.min(high, Math.max(low, value)), { city });
const randomCarModel = new Function(`${takeFunction('randomCarModel', 'export const movingCars')}; return randomCarModel;`)() as (random: number) => number;

const scenes = [
  { name: 'Невский', at: [700.8, -424.2], yaw: 106 * (Math.PI / 180), seed: 11, seconds: 60, night: 0, win: 0, wet: 0, motorcade: 0, quality: 2, weak: 0, rows: 1080 },
  { name: 'Лиговский ночью', at: [1900, -900], yaw: 0.4, seed: 23, seconds: 60, night: 0.8, win: 0, wet: 0.3, motorcade: 0, quality: 1, weak: 0, rows: 0 },
  { name: 'Васильевский зимой', at: [-1500, 300], yaw: 3, seed: 37, seconds: 60, night: 0, win: 1, wet: 0, motorcade: 0, quality: 0, weak: 1, rows: 0 },
  { name: 'Кортеж на Невском', at: [700.8, -424.2], yaw: 106 * (Math.PI / 180), seed: 41, seconds: 90, night: 0, win: 0, wet: 0, motorcade: 12, quality: 2, weak: 0, rows: 1500 },
  { name: 'Кортеж на Московском', at: [200, -4200], yaw: 0.2, seed: 59, seconds: 90, night: 0, win: 0, wet: 0, motorcade: 10, quality: 0, weak: 0, rows: 0 },
];

const STEP = 1 / 30;
/** ноль со знаком минус в машинах ничего не значит */
const plain = (rows: number[][]) => rows.flat().map((value) => (value ?? 0) + 0);
const flag = (value: unknown) => +!!value;

/** вода с островами и мостом, обе стороны считают её одинаково */
const isWater = (x: number, y: number) => Math.abs(y - 60 * Math.sin(x / 400)) < 190 && (x % 700) ** 2 + (y - 40) ** 2 > 2500;
const isBridge = (x: number) => Math.abs(x - 350) < 12;

const models: any = {};
buildCarModels(models, buildPropGeometry);
registerServiceCars(models, buildPropGeometry);
registerTransit(models, buildPropGeometry);
registerShips(models, buildPropGeometry);

/** отрисовка без видеокарты: сетки заменены одними числами копий */
const createDrawing = (rails: (x: number, y: number) => boolean, { weak, rows, win }: { weak: number; rows: number; win: number }) => {
  const stub = (capacity: number) => ({
    visible: false,
    material: { uniforms: { uO: { value: { set() {} } }, uFx: { value: 1 } } },
    userData: { originUniform: { value: { set() {} } } } as any,
    geometry: {
      instanceCount: 0,
      attributes: { iA: { array: new Float32Array(capacity * 12), data: { clearUpdateRanges() {}, addUpdateRange() {} } } },
      setAttribute() {},
      setIndex() {},
    },
  });
  const camera: any = { x: 0, y: 0, yaw: 0, eyeHeight: 2 };
  const lights = stub(260);
  const renderer = createVehicleRenderer({
    propGeometries: models,
    far: true,
    weak: () => !!weak,
    rows: rows ? () => rows : 0,
    addInstances: (_geometry: any, capacity: number) => stub(capacity),
    lightsMesh: lights,
    player: camera,
    isOnTramTrack: rails,
    kind: randomCarModel,
    roll: packColorAndWheelRoll,
    winter: () => win,
  } as any);
  let sparks = 77;
  return {
    camera,
    /** у искр свой случай, чтобы рисование не меняло улицу */
    draw(...args: any[]) {
      const street = state;
      state = sparks;
      (renderer.draw as any)(...args);
      sparks = state;
      state = street;
    },
    row: (step: number) => {
      const copies = (mesh: any) => [mesh.geometry.instanceCount, ...mesh.geometry.attributes.iA.array.subarray(0, mesh.geometry.instanceCount * 12)];
      return { step, pools: (renderer.meshes as any[]).flatMap(copies).map((value) => value + 0), lamps: copies(lights).map((value) => value + 0) };
    },
  };
};
/** отпечаток секунды вбирает все её кадры */
let second = createDigest();
const addFrame = (row: { pools: number[]; lamps: number[] }) => second.numbers(row.pools).numbers(row.lamps);
const takeSecond = () => {
  const print = second.hex;
  second = createDigest();
  return print;
};

/** стоянки вокруг места: плитки по 500 м */
const parkedAround = ([atX, atY]: number[]) =>
  [0, 1, 2, 3].map((tile) => [
    atX - 500 + (tile % 2) * 500,
    atY - 500 + (tile >> 1) * 500,
    Float32Array.from({ length: 1200 }, (_, i) => {
      const car = i >> 2;
      return [(car * 37 + tile * 11) % 500, -((car * 53) % 500), car * 0.7, ((car * 0.618) % 1) + (car % 2)][i % 4];
    }),
  ]);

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
    kind: i % 7 === 3 ? undefined : i % 14,
    colorSeed: (i * 0.37) % 1,
    lit: i % 4 ? 0 : 7,
    on: flag(i % 5 !== 0),
    ...(i % 6 === 1 && { bodySway: [0.02 * i, 0, -0.01 * i, 0, 0.004 * i, 0] }),
    ...(i % 9 === 2 && { big: 1.1, long: 1.2, wide: 1.05 }),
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
    isOnTramTrack: onRails(city),
    shut: isShut,
    roads: () => roads,
    ok: () => false,
    say: () => (isAnnounced = 1),
    siren: (car: any, distance: number) => (siren = [car ? car.x : 0, distance]),
  });
  trams.findBlockDistance = traffic.block;
  trams.free = traffic.free;
  let sparkCount = 0;
  const drawing = createDrawing(onRails(city), scene);
  const parked = parkedAround(scene.at);
  const ownCar: any = { kind: 26, colorSeed: 0.3, turnSignalTimer: 9 };
  const drawn: string[] = [];
  const rawDrawn: unknown[] = [];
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
    const { camera } = drawing;
    // середину сцены смотрят с высоты
    const isHigh = step > scene.seconds * 12 && step < scene.seconds * 18;
    Object.assign(camera, { x: player.x, y: player.y, yaw: player.yaw, eyeHeight: isHigh ? 75 + (step % 400) * 0.1 : 2 });
    const isFlooded = step > scene.seconds * 30 - 90;
    const isDry = step <= scene.seconds * 30 - 45;
    const lag = isFlooded ? 0 : (step % 3) * 0.01;
    const places = cars.map((car) => [car.x, car.y]);
    for (const car of cars) {
      if (!lag || !(car.speed > 0.1)) continue;
      car.x += Math.sin(car.yaw) * car.speed * lag;
      car.y += Math.cos(car.yaw) * car.speed * lag;
    }
    Object.assign(ownCar, { x: playerCar.x, y: playerCar.y, z: 0.1, yaw: playerCar.a, speed: 2, steerAngle: 0.2, brakeLight: step % 200 > 100 ? 1 : 0, turnSignal: 2, turnSignalTimer: 9 });
    drawing.draw(
      STEP,
      isFlooded ? [] : scene.motorcade ? [...cars, ownCar] : cars,
      isFlooded ? (isDry ? [...cars, ...standing] : []) : standing,
      () => (isDry ? parked : []),
      scene.quality,
      Math.floor(step / 400) + (isDry ? 0 : 0.5),
      isDry ? trams : [],
      (trams as any)[0],
      null,
      0,
    );
    cars.forEach((car, i) => ([car.x, car.y] = places[i]));
    const look = drawing.row(step);
    sparkCount += look.lamps.filter((value, i) => i && i % 12 === 0 && value === 1).length;
    addFrame(look);
    if (isSecond) {
      drawn.push(takeSecond());
      rawDrawn.push(look);
    }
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
  prints[`рисование: ${scene.name}`] = drawn;
  values[`рисование: ${scene.name}`] = rawDrawn;
  values[scene.name] = raw;
  console.log(scene.name, cars.length, (trams as any).length, `кадров с искрами ${sparkCount}`);
}

for (const [name, at, isIcy] of [['суда', [200, 0], false], ['суда во льду', [-900, 60], true]] as const) {
  state = 7;
  const ships = createShipTraffic(isWater, isBridge) as any;
  ships.ice = flag(isIcy);
  for (const [x, y, kind] of [[-40, 190, 2], [-120, 185, 1], [210, 250, 1], [420, 320, 0], [-700, 250, 3], [900, -180, 5]]) ships.berth(x, y, kind);
  const player = { x: at[0], y: at[1] };
  const drawing = createDrawing(() => false, { weak: 0, rows: isIcy ? 0 : 1080, win: flag(isIcy) });
  const drawn: string[] = [];
  const rawDrawn: unknown[] = [];
  const seconds: string[] = [];
  const raw: unknown[] = [];
  const list = (ships: any[]) => ships.map((ship) => [ship.kind, ship.x, ship.y, ship.heading, ship.speed, ship.colorSeed, ship.roll ?? 0]);
  for (let step = 1; step <= 120 * 30; step++) {
    player.x += 2 * STEP;
    ships.step(STEP, player);
    sea.time = step * STEP;
    Object.assign(drawing.camera, { ...player, yaw: 1, eyeHeight: 3 });
    drawing.draw(STEP, [], [], () => [], 1, 0, [], null, ships, 0.3);
    const look = drawing.row(step);
    addFrame(look);
    if (step % 30 === 0) {
      drawn.push(takeSecond());
      rawDrawn.push(look);
      const row = { step, ships: list([...ships]), moored: list(ships.moor) };
      seconds.push(createDigest().numbers(plain(row.ships)).numbers(plain(row.moored)).hex);
      raw.push(row);
    }
  }
  prints[name] = seconds;
  prints[`рисование: ${name}`] = drawn;
  values[`рисование: ${name}`] = rawDrawn;
  values[name] = raw;
  console.log(name, ships.length, ships.moor.length);
}

// троллейбус под проводами и трамвай: искры на ровном ходу
{
  const longest = (road: any) =>
    Array.from({ length: road.points.length / 2 - 1 }, (_, i) => [Math.hypot(road.points[2 * i + 2] - road.points[2 * i], road.points[2 * i + 3] - road.points[2 * i + 1]), i])
      .sort((a, b) => b[0] - a[0])[0];
  const wide = city0.roads.filter((road: any) => isWideRoad(road) && !road.isOneWay);
  const road: any = wide.sort((a, b) => longest(b)[0] - longest(a)[0])[0];
  const [length, at] = longest(road);
  const [x, y, toX, toY] = road.points.slice(2 * at, 2 * at + 4);
  const [dx, dy] = [(toX - x) / length, (toY - y) / length];
  const offset = road.w / 2 - 3.4;
  const yaw = Math.atan2(dx, dy);
  const drawing = createDrawing(() => false, { weak: 0, rows: 1080, win: 0 });
  const bus: any = { bus: 1, id: 5, r: road, yaw, z: 0.5, speed: 7, colorSeed: 0.2 };
  const tram: any = { z: 0.2, speed: 8, colorSeed: 0.4 };
  const seconds: string[] = [];
  const raw: unknown[] = [];
  let sparkCount = 0;
  for (let step = 1; step <= 1200; step++) {
    const way = (step * STEP * 7) % length;
    Object.assign(bus, { x: x + dx * way + dy * offset, y: y + dy * way - dx * offset });
    tram.pathDistance = step * STEP * 8;
    Object.assign(tram, { x: x + 20, y: y + 10 + (tram.pathDistance % 150) });
    tram.sections = [[tram.x, tram.y, 0], [tram.x, tram.y - 14, 0.1]];
    Object.assign(drawing.camera, { x: bus.x - 10, y: bus.y, yaw: 0, eyeHeight: 2 });
    drawing.draw(STEP, [bus], [], () => [], 2, 0, [tram], null, null, 0);
    const look = drawing.row(step);
    sparkCount += look.lamps.filter((value, i) => i && i % 12 === 0 && value === 1).length;
    addFrame(look);
    if (step % 30 === 0) {
      seconds.push(takeSecond());
      raw.push(look);
    }
  }
  prints['искры'] = { road: road.index ?? city0.roads.indexOf(road), segment: at, seconds };
  values['искры'] = raw;
  console.log('искры', road.index, city0.roads.indexOf(road), length, `кадров с искрами ${sparkCount}`);

  // провода рядом с дорогами
  const wires: number[] = [];
  let count = 0;
  for (let i = 0; i < 20000; i++) {
    const near: any = city0.roads[(i * 7919) % city0.roads.length];
    const point = (i * 31) % (near.points.length / 2);
    const out = [0, 0, 0, 0, 0];
    const wire = overheadWireAnchor(near, near.points[2 * point] + ((i * 1.37) % 24) - 12, near.points[2 * point + 1] + ((i * 2.11) % 24) - 12, 0, out);
    count += wire ? 1 : 0;
    wires.push(...(wire || [-1]));
  }
  prints['провода'] = createDigest().numbers(plain([wires])).hex;
  console.log('провода', count);
}

// светофоры у переходов и дороги под ногами
{
  const between = (from: string, to: string) =>
    stripTypeScriptTypes(streetSource.slice(streetSource.indexOf(from), streetSource.indexOf(to)).replaceAll('export ', ''));
  const center = { x: 700, y: -400 };
  const near = city0.roads.filter((road: any) => {
    for (let i = 0; i < road.points.length; i += 2) {
      if (Math.abs(road.points[i] - center.x) < 900 && Math.abs(road.points[i + 1] - center.y) < 900) return true;
    }
    return false;
  });
  const street = new Function(
    'streetTrafficState', 'roadsNear', 'player',
    `${between('let crossingsByCell', '/** машина игрока, как её рисуют')}
     ${between('const isNearSegment', '/** вызывает кортеж рядом')}
     return { signalToCross, updateRoadsNear, roadDirectionAt };`,
  )({ trafficSignals: signals0 }, () => near, center);
  const drivable = street.updateRoadsNear();
  const numbers: number[] = [drivable.length];
  let crossings = 0;
  let directions = 0;
  for (let i = 0; i < 20000; i++) {
    const signal: any = signals0.list[(i * 7919) % signals0.list.length];
    const turn = i * 0.37;
    const crossed: any = street.signalToCross(signal[0] + ((i * 1.37) % 36) - 18, signal[1] + ((i * 2.11) % 36) - 18, Math.sin(turn), Math.cos(turn));
    numbers.push(...(crossed ? [crossed[0], crossed[1]] : [-1]));
    crossings += flag(crossed);
    const direction = street.roadDirectionAt(center.x - 800 + ((i * 13.7) % 1600), center.y - 800 + ((i * 29.3) % 1600));
    numbers.push(...(direction || [-1]));
    directions += flag(direction);
  }
  prints['улица'] = createDigest().numbers(plain([numbers])).hex;
  console.log('улица', drivable.length, crossings, directions);
}

const randomModels = Array.from({ length: 2000 }, (_, i) => randomCarModel(i / 2000));
prints['модели'] = createDigest().numbers(randomModels).hex;

const game = new URL('../', import.meta.url);
mkdirSync(new URL('reference/', game), { recursive: true });
writeFileSync(new URL('reference/traffic-steps.json', game), JSON.stringify(values));
writeFileSync(new URL('crates/world/tests/traffic.json', game), `${JSON.stringify(prints, null, 1)}\n`);
