import { race } from '../race/mode.ts';
import { cityEnabled } from '../../shared/driving/enabled.ts';
import { exterior } from '../driving/garage.ts';
import { hooks } from '../../../game.ts';
import { BufferAttribute, InstancedBufferGeometry } from 'three';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { gs } from '../ui/graphics-settings.ts';
import { sharedUniforms } from '../render/shared-uniforms.ts';
import { enterCity } from '../boot/enter-city.ts';
import { qualityLevel, updateScheduler } from '../boot/quality-level.ts';
import { addMesh } from '../render/mesh-registry.ts';
import { detailTiles, tileStreamingState } from '../tiles/tile-streaming.ts';
import { visibilityStateVisibility } from '../tiles/visibility.ts';
import { jumpWhenReady, placePlayer, placementState, player, setPlayerMode } from '../player/placement.ts';
import { groundHeightState, roadsNear } from '../city/ground-height.ts';
import { NORMAL_WATER_LEVEL, floodState, toggleFlood } from '../water/flood.ts';
import { carState, playerCar } from '../player/vehicle-modes.ts';
import { drawPeople } from '../people/walkers.ts';
import { stepWalkers } from '../people/walkers/step-walkers.ts';
import { walkers, walkersState } from '../people/walkers/kit.ts';
import { showToast } from '../ui/hud.ts';
import { riddenTram } from '../player/tram-mode.ts';
import { isMapOpen, toggleCityMap } from '../ui/city-map.ts';
import { clamp } from '../../shared/math/scalar.ts';
import { isInSight } from '../render/draw-pass/in-sight.ts';
import type { Road } from '../../shared/city/decode/roads-and-water.ts';
import type { TrafficSignals } from '../../shared/traffic/signals.ts';
import type { StandingCar, StreetCar } from './cars/car-record.ts';
import type { StreetTrams } from './trams.ts';
import type { createMotorcade } from './motorcade.ts';
import type { createShipTraffic } from './ships.ts';
import type { createVehicleRenderer } from './vehicle-render.ts';
import type { CarTraffic } from './cars.ts';
import type { TrafficCar } from './cars/car-record.ts';
import type { SignalPost } from '../../shared/traffic/signals.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { ParkedTile } from './vehicle-render.ts';
import type { DrawnCar } from './vehicle-render/cars.ts';

export const streetTrafficState = {
  roadsByNode: undefined as unknown as Map<number, [road: Road, pointIndex: number][]>,
  vehicleMeshes: undefined! as ReturnType<typeof createVehicleRenderer>['meshes'],
  trafficSignals: undefined as unknown as TrafficSignals,
  carTraffic: undefined! as CarTraffic,
  motorcade: undefined! as ReturnType<typeof createMotorcade>,
  vehicleRenderer: undefined! as ReturnType<typeof createVehicleRenderer>,
  trams: [] as unknown as StreetTrams,
  ships: undefined! as ReturnType<typeof createShipTraffic>,
};

export const randomCarModel = (random: number) => {
  const secondRandom = (random * 37.3) % 1;
  return random > 0.965
    ? 10
    : secondRandom < 0.19
      ? 0
      : secondRandom < 0.27
        ? 26
        : secondRandom < 0.3
          ? 9
          : secondRandom < 0.31
            ? 29
            : secondRandom < 0.33
              ? 30
              : secondRandom < 0.43
                ? 8
                : secondRandom < 0.6
                  ? 1
                  : secondRandom < 0.72
                    ? 28
                    : secondRandom < 0.86
                      ? 2
                      : secondRandom < 0.91
                        ? 11
                        : secondRandom < 0.962
                          ? 3
                          : secondRandom < 0.972
                            ? 27
                            : 13;
};

export const movingCars: TrafficCar[] = [];

export const standingCars: StandingCar[] = [];

let tramRailsByCell: Map<number, number[][]> | undefined;

/** точка ближе 2,7 метра к рельсам */
export const isOnTramRails = (x: number, y: number) => {
  if (!tramRailsByCell) {
    tramRailsByCell = new Map();
    for (const track of tileStreamingState.city.tram) {
      for (let i = 0; i < track.length - 2; i += 2) {
        const pieceLength = vectorLength(track[i + 2] - track[i], track[i + 3] - track[i + 1]);
        const stepCount = Math.ceil(pieceLength / 8) || 1;
        const segment = [track[i], track[i + 1], track[i + 2] - track[i], track[i + 3] - track[i + 1]];
        let lastKey: number | undefined;
        for (let stepIndex = 0; stepIndex <= stepCount; stepIndex++) {
          const key =
            Math.floor((segment[0] + (segment[2] * stepIndex) / stepCount) / 12) * 4099 +
            Math.floor((segment[1] + (segment[3] * stepIndex) / stepCount) / 12);
          if (key !== lastKey) {
            lastKey = key;
            const bucket = tramRailsByCell.get(key);
            if (bucket) {
              bucket.push(segment);
            } else {
              tramRailsByCell.set(key, [segment]);
            }
          }
        }
      }
    }
  }
  const column = Math.floor(x / 12);
  const row = Math.floor(y / 12);
  for (let columnOffset = -1; columnOffset < 2; columnOffset++) {
    for (let rowOffset = -1; rowOffset < 2; rowOffset++) {
      for (const segment of tramRailsByCell.get((column + columnOffset) * 4099 + row + rowOffset) || []) {
        const t = clamp(
          ((x - segment[0]) * segment[2] + (y - segment[1]) * segment[3]) / (segment[2] * segment[2] + segment[3] * segment[3] + 1e-9),
          0,
          1,
        );
        if (vectorLength(segment[0] + segment[2] * t - x, segment[1] + segment[3] * t - y) < 2.7) {
          return true;
        }
      }
    }
  }
  return false;
};

let crossingsByCell: Map<number, SignalPost[]> | undefined;

/** светофор, который пешеход пересекает */
export const signalToCross = (x: number, y: number, directionX: number, directionY: number) => {
  const cellKey = (x: number, y: number) => Math.floor(x / 20) * 8191 + Math.floor(y / 20);
  if (!crossingsByCell) {
    crossingsByCell = new Map();
    for (const signal of streetTrafficState.trafficSignals.list) {
      const key = cellKey(signal[0], signal[1]);
      if (crossingsByCell.has(key)) {
        crossingsByCell.get(key)!.push(signal);
      } else {
        crossingsByCell.set(key, [signal]);
      }
    }
  }
  for (let columnOffset = -1; columnOffset < 2; columnOffset++) {
    for (let rowOffset = -1; rowOffset < 2; rowOffset++) {
      for (const signal of crossingsByCell.get(cellKey(x + columnOffset * 20, y + rowOffset * 20)) || []) {
        const dx = x - signal[0];
        const dy = y - signal[1];
        const along = dx * signal[3] + dy * signal[4];
        if (
          along > -3 &&
          along < 16 &&
          Math.abs(dx * signal[4] - dy * signal[3]) < signal[5] + 3 &&
          Math.abs(directionX * signal[3] + directionY * signal[4]) < 0.5
        ) {
          return signal;
        }
      }
    }
  }
};

let lastRoadsNear: Iterable<Road> | undefined;

let drivableRoads: Road[];

let roadsWithYards: Road[];

/** обновляет дороги вокруг игрока и их границы */
export const updateRoadsNear = () => {
  const roads = roadsNear(player.x, player.y, 1);
  if (roads !== lastRoadsNear) {
    lastRoadsNear = roads;
    drivableRoads = [...roads].filter((road) => road.roadClass <= 3 && road.points.length >= 4);
    roadsWithYards = drivableRoads.concat([...roads].filter((road) => road.roadClass == 4));
    for (const road of roadsWithYards) {
      if (!road.bounds) {
        const bounds = (road.bounds = [1000000000, 1000000000, -1000000000, -1000000000]);
        const points = road.points;
        const margin = road.w / 2 + 0.3;
        for (let i = 0; i < points.length; i += 2) {
          bounds[0] = Math.min(bounds[0], points[i] - margin);
          bounds[1] = Math.min(bounds[1], points[i + 1] - margin);
          bounds[2] = Math.max(bounds[2], points[i] + margin);
          bounds[3] = Math.max(bounds[3], points[i + 1] + margin);
        }
      }
    }
  }
  return drivableRoads;
};

/** машина игрока, как её рисуют вместе с потоком */
export type PlayerCarDrawing = DrawnCar & { colorSeed: number };

/** шаг машин и пешеходов за кадр */
export function stepStreet(dt: number) {
  {
    const isLowEnough = !(player.eyeHeight > 420 || (placementState.playerMode == 'intro' && !tileStreamingState.city));
    for (const mesh of streetTrafficState.vehicleMeshes) {
      mesh.userData.on = isLowEnough;
    }
    if (!isLowEnough) {
      walkersState.crowd.off();
      streetTrafficState.vehicleRenderer.off();
      return;
    }
  }
  if (floodState.waterLevel > -0.2 && ((walkers.length = 0), walkersState.crowd.off(), movingCars.length || floodState.waterLevel > 1)) {
    for (const car of movingCars) {
      car.speed = 0;
    }
    drawVehicles(dt, 1);
    return;
  }
  const roads = updateRoadsNear();
  if (!roads.length) {
    return drawVehicles(dt);
  }
  const walkersDt = updateScheduler.go('people', dt);
  const carsDt = updateScheduler.go('cars', dt, placementState.playerMode == 'car' || placementState.playerMode == 'tram');
  if (walkersDt && !hooks.battle) {
    stepWalkers(walkersDt, roads);
  }
  if (carsDt) {
    streetTrafficState.carTraffic.step(carsDt);
  }
  drawVehicles(dt);
  if (walkersDt) {
    drawPeople(walkersDt);
  } else {
    walkersState.crowd.glide(dt);
  }
}

const isNearSegment = (x: number, y: number, startX: number, startY: number, dx: number, dy: number, radius: number) => {
  if (
    (x < startX - radius && x < startX + dx - radius) ||
    (x > startX + radius && x > startX + dx + radius) ||
    (y < startY - radius && y < startY + dy - radius) ||
    (y > startY + radius && y > startY + dy + radius)
  ) {
    return false;
  }
  let t = ((x - startX) * dx + (y - startY) * dy) / (dx * dx + dy * dy + 0.000001);
  t = t < 0 ? 0 : t > 1 ? 1 : t;
  const awayX = startX + dx * t - x;
  const awayY = startY + dy * t - y;
  return awayX * awayX + awayY * awayY < radius * radius;
};

const segmentNear = (x: number, y: number, points: ArrayLike<number>, radius: number) => {
  for (let i = 0; i < points.length - 2; i += 2) {
    if (isNearSegment(x, y, points[i], points[i + 1], points[i + 2] - points[i], points[i + 3] - points[i + 1], radius)) {
      return i;
    }
  }
  return -1;
};

const roadDirection = [0, 0];

export const roadDirectionAt = (x: number, y: number) => {
  const roads = roadsWithYards;
  for (let roadIndex = 0; roadIndex < roads.length; roadIndex++) {
    const road = roads[roadIndex];
    const bounds = road.bounds;
    if (x < bounds![0] || x > bounds![2] || y < bounds![1] || y > bounds![3]) {
      continue;
    }
    const points = road.points;
    const i = segmentNear(x, y, points, road.w / 2 + 0.25);
    if (i >= 0) {
      const dx = points[i + 2] - points[i];
      const dy = points[i + 3] - points[i + 1];
      const pieceLength = Math.sqrt(dx * dx + dy * dy) || 1;
      roadDirection[0] = dx / pieceLength;
      roadDirection[1] = dy / pieceLength;
      return roadDirection;
    }
  }
  return 0;
};

/** вызывает кортеж рядом или переносит игрока туда, где он проедет */
export function startMotorcade() {
  if (race.enabled) return;
  enterCity();

  if (isMapOpen) {
    toggleCityMap(false);
  }
  if (floodState.isFlooding) {
    toggleFlood(false);
    floodState.waterLevel = NORMAL_WATER_LEVEL;
    sharedUniforms.uWl.value = floodState.waterLevel;
  }
  if ((placementState.playerMode == 'walk' || placementState.playerMode == 'fly') && streetTrafficState.motorcade.start(1, 32)) {
    return showToast('Кортеж уже рядом, слышно сирену');
  }
  jumpWhenReady(700.8, -424.2, () => {
    setPlayerMode('walk');
    placePlayer(700.8, -424.2, 106);
    player.pitch = 0.02;
    movingCars.length = 0;
    setTimeout(() => {
      streetTrafficState.motorcade.start(1);
      showToast('Кортеж уже рядом, слышно сирену');
    }, 700);
  });
}

export const isRoadShut = (road: Road) =>
  !!road.nameIndex && groundHeightState.bridgeRaise > 0.02 && tileStreamingState.city.names[road.nameIndex - 1] == 'Дворцовый мост';

/** рисует машины, стоянки, трамваи, суда и машину игрока */
function drawVehicles(dt: number, isTrafficHidden?: Flag) {
  const isLandDry = floodState.waterLevel < 1.7;
  const lag = isTrafficHidden ? 0 : updateScheduler.getPendingTime('cars');
  if (lag) {
    for (const car of movingCars) {
      car.savedX = car.x;
      car.savedY = car.y;
      if (car.speed > 0.1) {
        car.x += Math.sin(car.yaw) * car.speed * lag;
        car.y += Math.cos(car.yaw) * car.speed * lag;
      }
    }
  }
  hooks.car.frame(
    {
      add: addMesh,
      Geometry: InstancedBufferGeometry,
      Attribute: BufferAttribute,
      isInSight,
    },
    playerCar,
  );
  let drawnCars: DrawnCar[] = movingCars;
  if (playerCar.on) {
    const ownCar = playerCarDrawing;
    ownCar.colorSeed = playerCar.colorSeed;
    ownCar.steerAngle = carState.steerAngle;
    ownCar.brakeLight = carState.isBraking;
    ownCar.x = carState.x;
    ownCar.y = carState.y;
    ownCar.z = carState.g - 0.15;
    ownCar.yaw = carState.a;
    ownCar.speed = Math.abs(carState.speed);
    ownCar.isBodyHidden = placementState.playerMode == 'car' && hooks.car.inside;
    ownCar.turnSignalTimer = 9;
    ownCar.turnSignal = playerCar.turnSignal;
    if (cityEnabled) exterior(ownCar);
    carsWithPlayer.length = 0;
    for (const car of movingCars) {
      carsWithPlayer.push(car);
    }
    carsWithPlayer.push(ownCar);
    drawnCars = carsWithPlayer;
  }
  streetTrafficState.vehicleRenderer.setLightsStrength(gs.lights);
  streetTrafficState.vehicleRenderer.draw(
    Math.min(0.05, dt || 0),
    isTrafficHidden ? emptyList : drawnCars,
    isTrafficHidden ? (isLandDry ? (movingCars as DrawnCar[]).concat(standingCars) : emptyList) : standingCars,
    isLandDry ? parkedCarsByTile : noParkedCars,
    qualityLevel,
    visibilityStateVisibility.sceneVersion + (isLandDry ? 0 : 0.5) + hooks.crash.version / 4096,
    isLandDry ? streetTrafficState.trams : emptyList,
    riddenTram,
    streetTrafficState.ships,
    floodState.waterLevel,
  );
  if (lag) {
    for (const car of movingCars) {
      car.x = car.savedX!;
      car.y = car.savedY!;
    }
  }
}

const emptyList: never[] = [];

const noParkedCars = () => emptyList;

const carsWithPlayer: DrawnCar[] = [];

let playerCarDrawing: PlayerCarDrawing;

export function startPlayerCarDrawing() {
  playerCarDrawing = {
    kind: 9,
    colorSeed: playerCar.colorSeed,
    isBodyHidden: false,
    turnSignalTimer: 9,
    turnSignal: 0,
  } as PlayerCarDrawing;
}

const parkedCarsByTile = function* (): Generator<ParkedTile> {
  for (const tile of detailTiles.values()) {
    if (tile.drawnParkedCars) {
      yield [tile.originX, tile.originY, tile.drawnParkedCars];
    }
  }
};

export const packColorAndWheelRoll = (car: DrawnCar) => {
  const rolledDistance =
    car.lastWheelX === undefined ? 0 : (car.x - car.lastWheelX) * Math.sin(car.yaw) + (car.y - car.lastWheelY!) * Math.cos(car.yaw);
  car.lastWheelX = car.x;
  car.lastWheelY = car.y;
  if (Math.abs(rolledDistance) < 5) {
    car.wheelRoll = ((car.wheelRoll || 0) + rolledDistance / 0.35 + 6.2832) % 6.2832;
  }
  return Math.floor(car.colorSeed * 4095) / 4096 + (Math.floor((car.wheelRoll || 0) * 10.186) & 63);
};
