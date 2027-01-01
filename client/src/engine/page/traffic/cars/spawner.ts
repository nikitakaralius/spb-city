import { raceSpawner } from './race-spawner.ts';
import { roadNet } from '../../../shared/driving/roads.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { clamp } from '../../../shared/math/scalar.ts';
import { MAX_CARS, carWeight, createSpawnSampler, crowdFactor } from '../density.ts';
import { carSpeedByClass } from './car-record.ts';
import { samplePath } from './path-geometry.ts';
import type { CarPath } from './path-geometry.ts';
import type { TrafficCar } from './car-record.ts';
import type { Road } from '../../../shared/city/decode/roads-and-water.ts';
import type { LaneOf, TrafficState, TrafficWorld } from '../cars.ts';
import type { RoadGraph } from './road-graph.ts';
import type { Flag } from '../../../shared/math/scalar.ts';

const { sin, cos, min, max, abs, random, sqrt } = Math;

const CAR_RADIUS = 430;

export type AddCar = (lane: CarPath, s: number, options?: Partial<TrafficCar>) => TrafficCar;

/** ближайшая к точке отметка полосы, не у самых её краёв */
const nearestLanePosition = (lane: CarPath, x: number, y: number) => {
  let bestDistance = 1000000000;
  let s = 0;
  for (let i = 0; i < lane.samples.length; i++) {
    const sample = lane.samples[i];
    const distance = vectorLength(sample[0] - x, sample[1] - y);
    if (distance < bestDistance) {
      bestDistance = distance;
      s = (i / (lane.samples.length - 1)) * lane.len;
    }
  }
  return clamp(s, 2.5, lane.len - 3);
};

/** модель и цвет новой машины: изредка маршрутка или редкая модель */
const chooseCarOptions = (road: Road, isBus: Flag) => {
  const colorSeed = random();
  const options: Partial<TrafficCar> = {
    colorSeed,
  };
  if (isBus) {
    options.bus = 3.5;
  } else {
    const modelRoll = random();
    if (road.roadClass && road.roadClass < 3 && modelRoll < 0.035) {
      options.kind = 4;
      options.colorSeed = colorSeed < 0.6 ? 0.05 : 0.97;
    } else if (road.roadClass && road.roadClass < 4 && modelRoll < 0.05) {
      options.kind = 12;
      options.colorSeed = 0.7 + colorSeed * 0.2;
    } else if (modelRoll > 0.985) {
      options.kind = 5 + ((random() * 3) | 0);
      options.colorSeed = 0.3 * colorSeed;
    }
  }
  return options;
};

/** свободно ли место: машина не появится в другой машине, трамвае, стоящей машине или перед носом у едущей */
const isSpotClear = (world: TrafficWorld, spot: number[], isBus: Flag) => {
  const { cars } = world;
  const driver = !world.pilots && world.playerCar?.();
  if (driver && Math.abs((driver.g || 0) - spot[2]) < 3 &&
      vectorLength(driver.x - spot[0], driver.y - spot[1]) < 18 + vectorLength(driver.speed, driver.sideSpeed || 0) * 1.5) return false;
  for (const other of cars) {
    if (
      vectorLength(other.x - spot[0], other.y - spot[1]) < (isBus && other.bus ? 19 : isBus || other.bus ? 15 : 9) &&
      abs(other.z - spot[2]) < 3
    ) {
      return false;
    }
  }
  for (const tram of world.trams()) {
    if (
      tram.sections &&
      tram.sections.some((section: number[]) => {
        const dx = section[0] - spot[0];
        const dy = section[1] - spot[1];
        const ahead = dx * spot[3] + dy * spot[4];
        return vectorLength(dx, dy) < 13 || (ahead > 0 && ahead < 45 && abs(dx * spot[4] - dy * spot[3]) < 3);
      })
    ) {
      return false;
    }
  }
  const aheadInLane = (x: number, y: number) => {
    const dx = x - spot[0];
    const dy = y - spot[1];
    return abs(dx * spot[4] - dy * spot[3]) < 3 ? dx * spot[3] + dy * spot[4] : 1000;
  };
  for (const parked of world.parkedCars) {
    if (world.pilots && 'remote' in parked && parked.remote) continue;
    if (parked.on !== 0 && abs(aheadInLane(parked.x, parked.y) - 14) < 22) {
      return false;
    }
  }
  for (const other of cars) {
    const gap = aheadInLane(other.x, other.y);
    if (gap < 0 && gap > -(10 + other.halfLength + other.speed * 2.6) && sin(other.yaw) * spot[3] + cos(other.yaw) * spot[4] > 0.6) {
      return false;
    }
  }
  return true;
};

/** скорость, с которой новая машина успеет остановиться перед концом полосы, стоп-линией и соседом */
const safeStartSpeed = (cars: TrafficCar[], car: TrafficCar, lane: CarPath, s: number, road: Road) => {
  let speed = min(carSpeedByClass[road.roadClass] * 0.75, sqrt(4 * max(0, lane.len - s - 4)));
  for (const [stopS] of lane.stopLines) {
    if (stopS > s) {
      speed = min(speed, sqrt(4 * max(0, stopS - s - car.halfLength - 1)));
    }
  }
  for (const other of cars) {
    if (other.currentPath === lane && other.at > s) {
      speed = min(speed, sqrt(other.speed * other.speed + 4 * max(0, other.at - s - other.halfLength - car.halfLength - 2)));
    }
  }
  return speed;
};

export interface SpawnerParts {
  traffic: TrafficState;
  world: TrafficWorld;
  graph: RoadGraph;
  laneOf: LaneOf;
  addCar: AddCar;
}

/** появление и удаление машин вокруг игрока */
export function createSpawner({ traffic, world, graph, laneOf, addCar }: SpawnerParts) {
  const { city, cars, player } = world;
  const { roadEdges, arcOf, isDeadEndArc } = graph;
  const sampleSpawnField = createSpawnSampler(CAR_RADIUS - 20, (road: Road) => carWeight(city, road), 190);

  /** видит ли игрок место: оно впереди него либо он высоко над улицей */
  const isVisible = (x: number, y: number, distance: number) => {
    const dx = x - player.x;
    const dy = y - player.y;
    return dx * sin(player.yaw) + dy * cos(player.yaw) > distance * 0.4 || (player.eyeHeight > 60 && distance < 260);
  };

  /** возвращает число появившихся машин: 1 или 0 */
  const trySpawnCar = () => {
    const pick = traffic.spawnField!.pick();
    if (!pick) {
      return 0;
    }
    const [road, segmentIndex, , x, y] = pick;
    if (world.isRoadShut(road) || road.roadClass > 3) {
      return 0;
    }
    const distance = vectorLength(x - player.x, y - player.y);
    if (distance < (traffic.isWarm ? (isVisible(x, y, distance) ? 300 : 75) : 5)) {
      return 0;
    }
    const edge = roadEdges(road).find((candidate) => segmentIndex >= candidate.a && segmentIndex < candidate.b);
    if (!edge || edge.len < 16) {
      return 0;
    }
    const preferred = random() < 0.5 ? 1 : -1;
    const arc = roadNet.directions(road, preferred).map((d) => arcOf(edge, d)).find((a) => !isDeadEndArc(a));
    if (!arc) return 0;
    let laneIndex = (random() * arc.laneCount) | 0;
    const isBus = road.roadClass && road.roadClass < 3 && road.w > 8 && random() < 0.11;
    if (isBus) {
      laneIndex = 0;
    }
    const lane = laneOf(arc, roadNet.lane(arc, laneIndex, isBus));
    if (lane.cluster || lane.len < 8 || cars.some((other: TrafficCar) => other.convoyPlace !== undefined && vectorLength(other.x - x, other.y - y) < 40)) {
      return 0;
    }
    const s = nearestLanePosition(lane, x, y);
    if (!isSpotClear(world, samplePath(lane, s), isBus)) {
      return 0;
    }
    const car = addCar(lane, s, chooseCarOptions(road, isBus));
    car.speed = safeStartSpeed(cars, car, lane, s, road);
    cars.push(car);
    return 1;
  };

  /** пересчитывает, сколько машин нужно вокруг игрока */
  let fleet: ReturnType<typeof raceSpawner> | undefined;
  const updateDemand = (dt: number) => {
    if (traffic.race) return;
    const roads = world.roadsNearPlayer();
    traffic.spawnField = sampleSpawnField(dt, roads, player.x, player.y);
    traffic.wantedCars = traffic.spawnField
      ? traffic.flow.target(MAX_CARS, traffic.spawnField.total * crowdFactor('car', traffic.weather) * world.densityFactor(), cars)
      : 0;
  };

  /** добавляет недостающие машины, не дольше полутора миллисекунд за шаг */
  const spawnMissingCars = () => {
    if (traffic.race) {
      fleet ??= raceSpawner({traffic, world, graph, laneOf, addCar, isSpotClear, safeStartSpeed});
      return fleet.update();
    }
    const { wantedCars } = traffic;
    const startedAt = performance.now();
    let carCount = cars.length;
    let attempts = traffic.isWarm ? 4 : 60;
    if (traffic.simTime - traffic.resetTime > 0.3 || !city.tram.length) {
      for (; carCount < wantedCars && attempts-- && performance.now() - startedAt < 1.5;) {
        carCount += trySpawnCar();
      }
    }
    if (carCount >= wantedCars * 0.8 || traffic.simTime - traffic.resetTime > 3) {
      traffic.isWarm = 1;
    }
    if (!cars.length && wantedCars) {
      traffic.isWarm = 0;
    }
  };

  const removeCar = (index: number) => {
    const car = cars[index];
    fleet?.forget(car);
    for (const grant of car.grants) {
      grant.cluster.in.delete(car);
    }
    cars.splice(index, 1);
  };

  /** убирает далёкие, застрявшие и лишние машины, пока игрок их не видит */
  const removeFarCars = (dt: number) => {
    if (traffic.race) {
      for (let i=cars.length-1;i>=0;i--) if (fleet?.far(cars[i])) removeCar(i);
      return;
    }
    let surplus = cars.length - traffic.wantedCars - (cars.some((car: TrafficCar) => car.convoyPlace !== undefined) ? 10 : 3);
    for (let i = cars.length - 1; i >= 0; i--) {
      const car = cars[i];
      const distance = vectorLength(car.x - player.x, car.y - player.y);
      const isUnseen = distance > 330 || (distance > 45 && !isVisible(car.x, car.y, distance));
      if (
        car.convoyPlace === undefined &&
        (distance > CAR_RADIUS + 45 ||
          world.isRoadShut(car.r) ||
          (isUnseen && (car.gone || car.stoppedTime > (car.isWaitingLight ? 70 : 32) || (surplus > 0 && random() < dt))))
      ) {
        surplus--;
        removeCar(i);
      }
    }
  };

  const reset = () => {
    fleet?.reset();
    if (traffic.race) traffic.wantedCars = 0;
    traffic.isWarm = 0;
    traffic.spawnField = null;
    sampleSpawnField.reset();
    traffic.resetTime = traffic.simTime;
  };

  return { updateDemand, spawnMissingCars, removeFarCars, removeCar, reset };
}
