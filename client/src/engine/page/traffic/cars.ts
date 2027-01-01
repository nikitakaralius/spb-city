import { type RaceTraffic } from '../race/mode.ts';
import { roadNet } from '../../shared/driving/roads.ts';
import { trafficFlow } from '../driving/traffic-flow.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { createBodyCollector } from './cars/bodies.ts';
import { advanceCar, currentPath, routePoint } from './cars/car-position.ts';
import { createCar } from './cars/car-record.ts';
import { createConnectors } from './cars/connectors.ts';
import { createDriver } from './cars/driver.ts';
import { approachJunctions, coastToJunctions } from './cars/junction-approach.ts';
import { createJunctionPermits } from './cars/junction-permits.ts';
import { createLanePaths } from './cars/lane-paths.ts';
import { samplePath } from './cars/path-geometry.ts';
import { createRoadGraph, headingAtEnd } from './cars/road-graph.ts';
import { createRoutePlanner } from './cars/route-planner.ts';
import { createSpawner } from './cars/spawner.ts';
import { openTramDoorZones, tramBlockDistance } from './cars/tram-surroundings.ts';
import { createWalkerCollector } from './cars/walkers-ahead.ts';
import type { StreetTram, StreetTrams } from './trams.ts';
import type { City } from '../../shared/city/decode.ts';
import type { TrafficSignals } from '../../shared/traffic/signals.ts';
import type { GraphArc, NodeIndex } from './cars/road-nodes.ts';
import type { StandingCar, TrafficCar } from './cars/car-record.ts';
import type { Walker } from '../people/walkers/kit.ts';
import type { Player } from '../player/placement.ts';
import type { TramPassengers } from '../people/tram-passengers.ts';
import type { Road } from '../../shared/city/decode/roads-and-water.ts';
import type { Sky } from '../render/time-of-day.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { SpawnField } from './density.ts';
import type { TrafficBody } from './cars/bodies.ts';
import type { TrafficFlow } from '../driving/traffic-flow.ts';
import type { CarPath } from './cars/path-geometry.ts';

export { nodeKey } from './cars/road-nodes.ts';

const { min } = Math;

/** где машина игрока: x, y, высота земли, курс */
export interface PlayerCarSpot {
  x: number;
  y: number;
  g: number;
  a: number;
  speed: number;
  sideSpeed?: number;
}

/** трамваи и точка на их пути */
export type TramList = StreetTrams;

/** город и люди вокруг потока машин */
export interface TrafficEnv {
  race?: () => RaceTraffic|null;
  city: City;
  trafficSignals: Pick<TrafficSignals, 'list' | 'at'>;
  nodeIx: NodeIndex;
  cars: TrafficCar[];
  people: Walker[];
  still: StandingCar[];
  player: Pick<Player, 'x' | 'y' | 'g' | 'yaw' | 'eyeHeight'>;
  trams: () => TramList;
  tramPassengers: () => Pick<TramPassengers, 'people'> | null | undefined;
  playerCar?: () => PlayerCarSpot | null;
  walk: () => boolean;
  shut: (road: Road) => boolean;
  roads: () => Road[];
  densityFactor: () => number;
  kind: (random: number) => number;
  getConditions: () => Sky;
  time: () => number;
  beforeSpawn?: (dt: number) => void;
}

/** то же под понятными именами */
export interface TrafficWorld {
  pilots?: PlayerCarSpot[];
  city: City;
  cars: TrafficCar[];
  player: TrafficEnv['player'];
  people: Walker[];
  parkedCars: StandingCar[];
  trams: TrafficEnv['trams'];
  tramPassengers: TrafficEnv['tramPassengers'];
  playerCar: TrafficEnv['playerCar'];
  isPlayerWalking: () => boolean;
  isRoadShut: (road: Road) => boolean;
  roadsNearPlayer: () => Road[];
  densityFactor: () => number;
  randomCarModel: (random: number) => number;
  currentWeather: () => Sky;
  currentTime: () => number;
  beforeSpawn: TrafficEnv['beforeSpawn'];
}

/** состояние потока за текущий шаг */
export interface TrafficState {
  race?: RaceTraffic|null;
  nextId: number;
  nextPathId: number;
  simTime: number;
  frameCount: number;
  resetTime: number;
  isWarm: Flag;
  wantedCars: number;
  spawnField: SpawnField | null;
  /** сколько машин на каждом направлении дороги */
  arcLoad: Map<GraphArc, number>;
  weather: Sky;
  time: number;
  bodies: TrafficBody[];
  walkers: number[][];
  bystanders: number[][];
  tramDoorZones: number[][];
  flow: TrafficFlow;
}

/** полоса направления по номеру от края */
export type LaneOf = (arc: GraphArc, laneIndex: number) => CarPath;

export type CarTraffic = ReturnType<typeof createCarTraffic>;

/** симуляция машин: полосы, перекрёстки, светофоры, обгоны, спавн */
export function createCarTraffic(env: TrafficEnv) {
  const world: TrafficWorld = {
    city: env.city,
    cars: env.cars,
    player: env.player,
    people: env.people,
    parkedCars: env.still,
    trams: env.trams,
    tramPassengers: env.tramPassengers,
    playerCar: env.playerCar,
    isPlayerWalking: env.walk,
    isRoadShut: env.shut,
    roadsNearPlayer: env.roads,
    densityFactor: env.densityFactor,
    randomCarModel: env.kind,
    currentWeather: env.getConditions,
    currentTime: env.time,
    beforeSpawn: env.beforeSpawn,
  };
  const { city, cars } = world;
  const traffic: TrafficState = {
    nextId: 1,
    nextPathId: 1,
    simTime: 0,
    frameCount: 0,
    resetTime: 0,
    isWarm: 0,
    wantedCars: 0,
    spawnField: null,
    arcLoad: new Map(),
    weather: null!,
    time: 0,
    bodies: [],
    walkers: [],
    bystanders: [],
    tramDoorZones: [],
    flow: null!,
  };
  const graph = createRoadGraph({ traffic, nodeIndex: env.nodeIx });
  const laneOf = createLanePaths({ traffic, graph, signals: env.trafficSignals, city, nearby: world.roadsNearPlayer });
  const connectors = createConnectors({ traffic, graph });
  traffic.flow = trafficFlow({lane: laneOf, at: samplePath, connect: connectors.connectLanes, roadNet});
  const extendRoute = createRoutePlanner({ traffic, world, graph, laneOf, connectors });
  const addCar = (lane: CarPath, s: number, options?: Partial<TrafficCar>) => createCar(traffic, world, lane, s, options);
  const spawner = createSpawner({ traffic, world, graph, laneOf, addCar });
  const collectBodies = createBodyCollector(world);
  const collectWalkers = createWalkerCollector(world);
  const issuePermits = createJunctionPermits({ traffic, world });
  const driveCar = createDriver({ traffic, world });

  /** отмечает машины этого шага и считает, сколько их на каждом направлении дороги */
  const countCarsOnRoads = () => {
    const { arcLoad, simTime } = traffic;
    arcLoad.clear();
    for (const car of cars) {
      car.lastStepAt = simTime;
    }
    for (const car of cars) {
      if (car.arc) {
        arcLoad.set(car.arc, (arcLoad.get(car.arc) || 0) + 1 + car.bus * 0.4);
      }
    }
  };

  function tick(dt: number) {
    traffic.simTime += dt;
    traffic.frameCount++;
    traffic.weather = world.currentWeather();
    traffic.time = traffic.race ? traffic.frameCount / 30 : world.currentTime();
    if (env.race) world.pilots = traffic.race && traffic.race.pilots.length>1 ? traffic.race.pilots : undefined;
    countCarsOnRoads();
    spawner.updateDemand(dt);
    if (world.beforeSpawn) {
      world.beforeSpawn(dt);
    }
    if (traffic.race || traffic.spawnField) {
      spawner.spawnMissingCars();
    }
    const trams = world.trams();
    traffic.bodies = collectBodies(trams);
    traffic.flow.index(traffic.bodies);
    traffic.walkers = [];
    traffic.bystanders = [];
    collectWalkers(traffic.walkers, traffic.bystanders);
    traffic.tramDoorZones = openTramDoorZones(trams);
    if (traffic.frameCount & 1) {
      coastToJunctions(cars, dt);
    } else {
      traffic.flow.plan(cars, traffic.simTime);
      issuePermits(approachJunctions(cars, extendRoute, traffic.time));
    }
    for (const car of cars) {
      driveCar(car, dt);
    }
    for (const car of cars) {
      advanceCar(car, dt, traffic.flow);
    }
    spawner.removeFarCars(dt);
  }
  const isSpotFree = (x: number, y: number) => !cars.some((car) => vectorLength(car.x - x, car.y - y) < 9 + car.bus);
  const resetTraffic = () => {
    graph.clearJunctions();
    spawner.reset();
  };

  let lastCount = 0;
  const step = (dt: number) => {
    if (env.race) {
      const field = env.race();
      if (field !== traffic.race) {
        cars.length = 0;
        traffic.race = field;
        traffic.simTime = traffic.frameCount = 0;
        resetTraffic();
      }
      if (!field) return;
      const frame = Math.floor(field.elapsed() * 30 + 1e-6);
      if (frame - traffic.frameCount > 45) traffic.frameCount = frame - 2;
      for (let n = 0; n < 3 && traffic.frameCount < frame; n++) tick(1 / 30);
      return;
    }
    if (lastCount && !cars.length) {
      resetTraffic();
    }
    for (let remaining = dt; remaining > 0.0001; remaining -= 0.034) {
      tick(min(remaining, 0.034));
    }
    lastCount = cars.length;
  };
  return {
    get want() {
      return traffic.wantedCars;
    },
    step,
    reset: resetTraffic,
    block: (tram: StreetTram) => tramBlockDistance(world, tram),
    free: isSpotFree,
    edges: graph.roadEdges,
    inArcs: graph.inArcs,
    arcOf: graph.arcOf,
    lane: laneOf,
    connectLanes: connectors.connectLanes,
    outs: graph.outArcs,
    add: addCar,
    clus: graph.junctionCluster,
    headAt: headingAtEnd,
    pos: routePoint,
    at: samplePath,
    kill: spawner.removeCar,
    curOf: currentPath,
    get warm() {
      return traffic.isWarm;
    },
    get simTime() {
      return traffic.simTime;
    },
  };
}
