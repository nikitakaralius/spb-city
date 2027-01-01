import assert from 'node:assert/strict';
import { test } from 'node:test';

import type { City } from '../../src/engine/shared/city/decode.ts';
import type { Road } from '../../src/engine/shared/city/decode/roads-and-water.ts';
import type { TrafficSignals } from '../../src/engine/shared/traffic/signals.ts';
import type { TramList } from '../../src/engine/page/traffic/cars.ts';
import type { StandingCar, TrafficCar } from '../../src/engine/page/traffic/cars/car-record.ts';
import type { CarPath } from '../../src/engine/page/traffic/cars/path-geometry.ts';
import type { NodeIndex } from '../../src/engine/page/traffic/cars/road-nodes.ts';
import type { Sky } from '../../src/engine/page/render/time-of-day.ts';
import { createCarTraffic, nodeKey } from '../../src/engine/page/traffic/cars.ts';

const mainRoad = (index: number, ...points: number[]) => ({ index, points, w: 14, roadClass: 1, isOneWay: 0, laneCount: 4, nm: 0 }) as unknown as Road;
const sideRoad = (index: number, ...points: number[]) => ({ index, points, w: 7, roadClass: 3, isOneWay: 0, laneCount: 2, nm: 0 }) as unknown as Road;

/** светофоры перекрёстка; phase ставит один на главной улице */
type CrossroadsSignals = Pick<TrafficSignals, 'list' | 'at'> & { phase?: number };

/** Перекрёсток главной улицы с запада на восток и переулка с юга на север, новые машины сами не появляются. */
const createCrossroads = ({ signals = { list: [], at: new Map() }, parkedCars = [] }: { signals?: CrossroadsSignals; parkedCars?: StandingCar[] } = {}) => {
  const main = mainRoad(0, -300, 0, 0, 0, 300, 0);
  const side = sideRoad(1, 0, -300, 0, 0, 0, 300);
  const roadsByNode: NodeIndex = new Map();
  for (const road of [main, side])
    for (let point = 0; point < road.points.length / 2; point++) {
      const key = nodeKey(road.points[point * 2], road.points[point * 2 + 1]);
      roadsByNode.set(key, [...(roadsByNode.get(key) ?? []), [road, point]]);
    }
  if (signals.phase !== undefined) signals.at.set(main, [[1, 0, 1, 12, 12, signals.phase]]);
  const cars: TrafficCar[] = [];
  let time = 0;
  const traffic = createCarTraffic({
    city: { streetNodes: [], R: [main, side], names: [], tram: [] } as unknown as City,
    trafficSignals: signals,
    nodeIx: roadsByNode,
    cars,
    people: [],
    still: parkedCars,
    player: { x: 0, y: 0, eyeHeight: 100, yaw: 0, g: 0 },
    trams: () => [] as unknown as TramList,
    tramPassengers: () => null,
    getConditions: () => ({ night: 0 }) as Sky,
    time: () => time,
    walk: () => false,
    shut: () => false,
    densityFactor: () => 1,
    roads: () => [],
    kind: () => 0,
  });
  const laneFrom = (road: Road, laneIndex = 0) => traffic.lane(traffic.arcOf(traffic.edges(road)[0], 1), laneIndex);
  const addCar = (road: Road, s: number, speed: number) => {
    const car = traffic.add(laneFrom(road), s, { colorSeed: 0.5 });
    // Прямо через перекрёсток, чтобы маршрут не зависел от случая.
    car.next = (lane: CarPath) => (lane.a.to.x === 0 && lane.a.to.y === 0 ? [traffic.arcOf(traffic.edges(road)[1], 1), 0] : null);
    car.speed = speed;
    cars.push(car);
    return car;
  };
  const run = (seconds: number) => {
    for (let step = 0; step < Math.round(seconds * 40); step++) {
      time += 0.025;
      traffic.step(0.025);
    }
  };
  return { main, side, traffic, laneFrom, addCar, run };
};

const rounded = (...values: number[]) => values.map((value) => Number(value.toFixed(3)) + 0);

test('BuildLane_BeforeCrossing_LeavesRoomForTurn', () => {
  // Arrange
  const { main, side, laneFrom } = createCrossroads();

  // Act
  const [mainLane, sideLane] = [laneFrom(main), laneFrom(side)];

  // Assert
  assert.deepEqual(
    [mainLane, sideLane].map((lane) => rounded(lane.len, ...lane.packedPoints.slice(-4))),
    [
      [291.3, -7.7, -5.2, 0, 291.3],
      [287.8, 1.9, -11.2, 0, 287.8],
    ],
  );
});

test('ConnectLanes_RightTurn_SlowsCarDown', () => {
  // Arrange
  const { main, side, traffic, laneFrom } = createCrossroads();
  const rightTurn = traffic.lane(traffic.arcOf(traffic.edges(side)[0], -1), 0);

  // Act
  const connector = traffic.connectLanes(laneFrom(main), rightTurn);

  // Assert
  assert.deepEqual(rounded(connector.len, connector.turn!, connector.turnRadius!), [10.628, -1.571, 5.298]);
  assert.deepEqual(
    connector.speedLimits.map((limit) => rounded(...limit)),
    [
      [7.406, 3.491],
      [6.775, 3.509],
      [8.035, 3.512],
      [6.135, 3.569],
      [8.666, 3.57],
      [9.958, 3.787],
      [4.805, 3.812],
    ],
  );
});

test('Step_RedLight_CrawlsToLineUntilGreen', () => {
  // Arrange
  const { main, addCar, run } = createCrossroads({ signals: { list: [], at: new Map(), phase: 0 } });
  const car = addCar(main, 200, 12);

  // Act
  run(16);
  const waiting = rounded(car.x, car.speed);
  run(5);

  // Assert
  assert.deepEqual(waiting, [-17.135, 3.453]);
  assert.deepEqual(rounded(car.x, car.speed), [17.597, 11.164]);
});

test('Step_TwoCarsAtCrossing_SideRoadYieldsToMain', () => {
  // Arrange
  const { main, side, addCar, run } = createCrossroads();
  const mainCar = addCar(main, 240, 10);
  const sideCar = addCar(side, 262, 7);

  // Act
  run(3);

  // Assert
  assert.deepEqual([sideCar.waitReason, sideCar.yieldsTo === mainCar], ['busy', true]);
  assert.deepEqual(rounded(mainCar.x, mainCar.speed, sideCar.y, sideCar.speed), [-24.708, 12.457, -17.069, 4.016]);
});

test('Step_ParkedCarInLane_GoesAroundAndReturns', () => {
  // Arrange
  const parkedCars: StandingCar[] = [];
  const { main, addCar, run } = createCrossroads({ parkedCars });
  const car = addCar(main, 100, 8);
  parkedCars.push({ x: car.x + 35, y: car.y - 1.7, yaw: car.yaw, z: 0 } as StandingCar);

  // Act
  run(2.5);
  const aside = rounded(car.x, car.sideShift);
  run(5);

  // Assert
  assert.deepEqual(aside, [-174.638, -0.6]);
  assert.deepEqual(rounded(car.x, car.sideShift), [-112.007, 0]);
});

test('Step_ParkedCarBlocksLane_WaitsBehindIt', () => {
  // Arrange
  const parkedCars: StandingCar[] = [];
  const { main, addCar, run } = createCrossroads({ parkedCars });
  const car = addCar(main, 100, 8);
  const parked = { x: car.x + 35, y: car.y - 0.6, yaw: car.yaw, z: 0 } as StandingCar;
  parkedCars.push(parked);

  // Act
  run(7.5);

  // Assert
  assert.ok(car.x < parked.x - 4 && car.speed < 0.5, `${car.x} ${car.speed}`);
  assert.equal(Math.abs(car.sideShift), 0);
});
