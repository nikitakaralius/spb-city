import { race } from '../../race/mode.ts';
import { hooks } from '../../../../game.ts';
import { projectLonLat } from '../../../shared/city/grid.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { groundHeightAt, groundHeightState, isWaterAt, roadDeckHeightAt } from '../../city/ground-height.ts';
import { createTramPassengers } from '../../people/tram-passengers.ts';
import { walkers, walkersState } from '../../people/walkers/kit.ts';
import { isInsideBuilding } from '../../player/collision.ts';
import { fadeThrough, leaveMetro, metroModeState } from '../../player/metro-mode.ts';
import { placementState, player } from '../../player/placement.ts';
import { citySound, soundPan } from '../../player/surroundings.ts';
import { riddenTram, tramModeState } from '../../player/tram-mode.ts';
import { carState } from '../../player/vehicle-modes.ts';
import { placeInstances } from '../../props/prop-geometries.ts';
import { makeUniform, sharedUniforms } from '../../render/shared-uniforms.ts';
import { renderer } from '../../render/renderer.ts';
import { tileStreamingState } from '../../tiles/tile-streaming.ts';
import { createCarTraffic } from '../../traffic/cars.ts';
import { listMetroStations } from '../../traffic/metro-data.ts';
import { createMetro } from '../../traffic/metro-ride.ts';
import { createMotorcade } from '../../traffic/motorcade.ts';
import { createShipTraffic } from '../../traffic/ships.ts';
import {
  isOnTramRails,
  isRoadShut,
  movingCars,
  randomCarModel,
  standingCars,
  streetTrafficState,
  updateRoadsNear,
} from '../../traffic/street-traffic.ts';
import { gs } from '../../ui/graphics-settings.ts';
import { hudState, showToast } from '../../ui/hud.ts';
import { floodState } from '../../water/flood.ts';
import { currentSky } from '../../weather/day-state.ts';
import { queryElement } from '../page-context.ts';
import { qualityLevelState } from '../quality-level.ts';
import { quality } from '../quality.ts';
import type { StreetTrams } from '../../traffic/trams.ts';

/** пассажиры трамваев */
export function setUpTramPassengers() {
  tramModeState.tramPassengers = createTramPassengers({
    trams: streetTrafficState.trams as StreetTrams & Parameters<typeof createTramPassengers>[0]['trams'],
    player,
    ground: groundHeightAt,
    isInsideBuilding,
    ride: () => riddenTram,
    putDoor: (doorInstances) => placeInstances(tramModeState.tramDoorMesh, doorInstances.slice(0, 64)),
  });
}

/** поток машин, вместе с трамваями уступающий дорогу */
export function setUpCarTraffic() {
  streetTrafficState.carTraffic = createCarTraffic({
    race: race.enabled ? () => race.traffic : undefined,
    city: tileStreamingState.city,
    trafficSignals: streetTrafficState.trafficSignals,
    nodeIx: streetTrafficState.roadsByNode,
    cars: movingCars,
    people: walkers,
    still: standingCars,
    player,
    trams: () => streetTrafficState.trams,
    tramPassengers: () => tramModeState.tramPassengers,
    getConditions: () => currentSky,
    time: () => sharedUniforms.uTime.value,
    walk: () => placementState.playerMode == 'walk',
    playerCar: () => (placementState.playerMode == 'car' ? carState : null),
    shut: isRoadShut,
    densityFactor: () => (qualityLevelState.economyLevel ? 0.7 : quality.mid && !quality.weak ? 0.65 : 1) * gs.crowd * quality.crowdScale,
    roads: updateRoadsNear,
    kind: randomCarModel,
    beforeSpawn: (dt: number) => {
      if (race.enabled) return;
      streetTrafficState.motorcade!.step(dt);
      streetTrafficState.motorcade!.lights(sharedUniforms.uSir.value);
      hooks.police.lights(sharedUniforms.uSir.value);
    },
  });
  streetTrafficState.trams.findBlockDistance = streetTrafficState.carTraffic!.block;
  streetTrafficState.trams.free = streetTrafficState.carTraffic!.free;
}

/** кортеж */
export function setUpMotorcade() {
  streetTrafficState.motorcade = createMotorcade({
    traffic: streetTrafficState.carTraffic,
    city: tileStreamingState.city,
    cars: movingCars,
    player,
    isOnTramTrack: isOnTramRails,
    shut: isRoadShut,
    roads: updateRoadsNear,
    ok: () =>
      (placementState.playerMode == 'walk' ||
        placementState.playerMode == 'fly' ||
        placementState.playerMode == 'roof' ||
        placementState.playerMode == 'top') &&
      floodState.waterLevel < -1,
    say: (message: string) => {
      hudState.placeNoteHoldUntil = performance.now() + 9000;
      const noteElement = queryElement('#note');
      noteElement.innerHTML = '<b></b>';
      noteElement.firstChild!.textContent = message;
      noteElement.classList.add('on');
      hudState.shownNoteKey = 'кортеж';
    },
    siren: (motorcadeCar: { x: number; y: number } | null, groundDistance: number) =>
      citySound.siren(
        placementState.playerMode == 'sub' ? 1000000000 : vectorLength(groundDistance, player.eyeHeight - 2),
        motorcadeCar ? soundPan(motorcadeCar.x, motorcadeCar.y) : 0,
      ),
  });
}

/** корабли и их стоянки */
export function setUpShips() {
  streetTrafficState.ships = createShipTraffic(
    (x: number, y: number) =>
      isWaterAt(x, y) &&
      !groundHeightState.isInsidePier(x, y) &&
      !floodState.isWaterBlocked(x, y) &&
      (floodState.waterLevel < -1 || roadDeckHeightAt(x, y, 30) < -5),
    (x: number, y: number) => roadDeckHeightAt(x, y, 60) > 0.5,
  );
  for (const [x, y, shipKind] of [
    [-40, 190, 2],
    [-120, 185, 1],
    [210, 250, 1],
    [-420, 120, 1],
    [-560, 60, 2],
    [420, 320, 0],
    [-700, 250, 3],
    [-1400, -250, 1],
    [-4500, 2950, 5],
    [-4530, 2990, 5],
    [-4560, 2960, 5],
    [-4590, 2930, 5],
    [-4480, 3020, 5],
    [-4620, 2900, 5],
  ]) {
    streetTrafficState.ships!.berth(x, y, shipKind);
  }
}

/** бой идёт в пустом городе: из машин на улицах только стоящие, на площадях никого */
export function emptyStreets() {
  const { trams, ships, carTraffic } = streetTrafficState;
  trams.step = ships!.step = carTraffic!.step = () => {};
  ships!.length = ships!.moor.length = 0;
  walkersState.crowd.plaza = () => [];
}

/** станции и поезда метро */
export function setUpMetro() {
  metroModeState.metroStations = listMetroStations(tileStreamingState.city);
  for (const [stationName, longitude, latitude] of [
    ['Фрунзенская', 30.31748, 59.90628],
    ['Парк Победы', 30.32182, 59.86633],
  ] as [string, number, number][]) {
    if (!metroModeState.metroStations.some((station) => station[0] == stationName)) {
      metroModeState.metroStations.push([stationName, ...(projectLonLat(longitude, latitude) as [number, number])]);
    }
  }
  metroModeState.metro = createMetro({
    sharedUniforms,
    renderer,
    player,
    citySound,
    toast: showToast,
    makeUniform,
    findEntrance: (stationName: string) => metroModeState.metroStations.find((station) => station[0] == stationName),
    fade: fadeThrough,
    out: () => leaveMetro(),
  });
}
