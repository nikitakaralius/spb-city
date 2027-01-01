import { race } from '../../race/mode.ts';
import { tileIndexAt } from '../../../shared/city/grid.ts';
import { pendingTileJobs } from '../../../shared/tiles/tile-streaming.ts';
import {
  addressInFront,
  groundHeightAt,
  groundHeightState,
  isWaterAt,
  raisePalaceBridge,
  roadDeckHeightAt,
  streetNameAt,
} from '../../city/ground-height.ts';
import { landmarkEntries, landmarkLodState } from '../../landmarks/landmark-lod.ts';
import { sidewalkOffsetForDebug } from '../../people/sidewalks.ts';
import { shownSitters } from '../../people/sitters.ts';
import { walkers, walkersState } from '../../people/walkers/kit.ts';
import {
  fireworksLeft,
  launchShip,
  playFireworks,
  riverFestivalState,
  startScarletSails,
  toggleFireworks,
} from '../../places/river-festival.ts';
import { crew } from '../../driving/cabin.ts';
import { boatObstacles, enterBoat, findBoatSpot, pushBoatOffShips } from '../../player/boat-mode.ts';
import { collideWithParkedCars, isInsideBuilding, isInsideLandmark, wallSegmentsOf } from '../../player/collision.ts';
import { canOpenGlider, currentGlider, openGlider, startGlide, toggleGlider } from '../../player/glide-mode.ts';
import { enterMetro, leaveMetro, metroModeState, rideToStation } from '../../player/metro-mode.ts';
import { movePlayer, movementState } from '../../player/movement.ts';
import {
  findClearSpot,
  goToBuilding,
  goToPlace,
  jumpWhenReady,
  placePlayer,
  placementState,
  player,
  setPlayerMode,
} from '../../player/placement.ts';
import { startRide } from '../../player/ride-mode.ts';
import { climbColonnade, leaveColonnade, moveOnColonnade, roofWalker, standOnRoof } from '../../player/roof-mode.ts';
import { citySound } from '../../player/surroundings.ts';
import { boardTram, leaveTram, riddenTram, rideNearestTram, tramModeState } from '../../player/tram-mode.ts';
import { canBoardCar, carState, fleet, isCarMarked, playerCar, startDriving } from '../../player/vehicle-modes.ts';
import { propGeometries } from '../../props/prop-geometries.ts';
import { batchState, drawPass, farShaderDistances, horizonOcclusion } from '../../render/draw-pass.ts';
import { liteFragmentFor, materialBaker, shaderIdOf } from '../../render/materials.ts';
import { meshes } from '../../render/mesh-registry.ts';
import { postPipeline } from '../../render/post-processing.ts';
import { camera, gpuProfiler, renderFrame, renderFrameState, waterProbe } from '../../render/render-frame.ts';
import {
  compileScheduler,
  compilingCount,
  hintedCompilingCount,
  isWantedOrHinted,
  pendingTickets,
  sequentialJob,
  sequentialPriority,
  sequentialTickets,
  shaderRank,
  shaderTickets,
  urgentCompilingCount,
  urgentShadersLeft,
} from '../../render/shader-queue.ts';
import { plainShadowMode } from '../../render/shadow-maps.ts';
import { sharedUniforms } from '../../render/shared-uniforms.ts';
import { streetLightsState } from '../../render/street-lights.ts';
import { timeOfDayPresets } from '../../render/time-of-day.ts';
import { isMobile, mustCompileInSequence, renderer, resizeRender } from '../../render/webgl-renderer.ts';
import { isWallShaderFull, tileAssemblyState } from '../../tiles/tile-assembly.ts';
import { areTilesReady, detailTiles, missingTileCount, tileStreamingState, tiles } from '../../tiles/tile-streaming.ts';
import { leanMode, setLeanMode, visibilityState } from '../../tiles/visibility.ts';
import {
  isRoadShut,
  movingCars,
  roadDirectionAt,
  standingCars,
  startMotorcade,
  streetTrafficState,
  updateRoadsNear,
} from '../../traffic/street-traffic.ts';
import { mapPins, paintMapTiles, toggleCityMap } from '../../ui/city-map.ts';
import { graphicsSettingDefs, gs, setSetting } from '../../ui/graphics-settings.ts';
import { hudState, showToast, updateHud } from '../../ui/hud.ts';
import { landmarkLabels } from '../../ui/landmark-labels.ts';
import { searchPlaces } from '../../ui/place-search.ts';
import { FLOOD_WATER_LEVEL, NORMAL_WATER_LEVEL, canBoatBeAt, floodState, toggleFlood } from '../../water/flood.ts';
import { currentSky, dayStateState, setRain, setTimeOfDay, setWeather, weather } from '../../weather/day-state.ts';
import { createGrid } from '../../race/grid.ts';
import { coverWithSnapshot, isVeilUp, enterCity, enterCityState } from '../enter-city.ts';
import {
  applyQuality,
  applySettingChange,
  chooseQuality,
  frameCounters,
  qualityLevel,
  qualityLevelState,
  requestedQuality,
  updateScheduler,
} from '../quality-level.ts';
import { quality } from '../quality.ts';
import type { Loading } from './loading.ts';

/** рисование, шейдеры, качество */
const describeRendering = () => ({
  compileScheduler,
  updateScheduler,
  quality,
  shaderTickets,
  shaderRank,
  pfOf: liteFragmentFor,
  gpuProfiler,
  farShaderDistances,
  leanMode,
  wkSet: setLeanMode,
  plainShadowMode,
  lmFull: (isFullDetail: number) => {
    landmarkLodState.isFullDetailForced = isFullDetail;
    visibilityState[3] = -1;
  },
  lmBad: (isCoarsest: number) => {
    landmarkLodState.isCoarsestForced = isCoarsest;
    visibilityState[3] = -1;
  },
  watch: (isWatching: boolean) => {
    qualityLevelState.isWatchingStats = isWatching;
    renderer.info.autoReset = !isWatching;
  },
  waterProbe,
  getLandmarkEntries: () => landmarkEntries,
  graphicsSettingDefs,
  frameCounters,
  timeOfDayPresets,
  get materialBaker() {
    return materialBaker;
  },
  postPipeline,
  sharedUniforms,
  applyQuality: (level: number) => {
    applyQuality(level);
    updateHud();
  },
  setG: (settingKey: string, settingValue: number) => {
    const result = setSetting(settingKey, settingValue, requestedQuality);
    applySettingChange(settingKey);
    return result;
  },
  get qualityLevel() {
    return requestedQuality;
  },
  hasUrgentShaders: () => urgentCompilingCount + hintedCompilingCount > 0 || pendingTickets.some(isWantedOrHinted),
  describeUrgentShaders: () => [
    urgentCompilingCount,
    hintedCompilingCount,
    compilingCount,
    pendingTickets.length,
    pendingTickets
      .filter(isWantedOrHinted)
      .map((ticket) => ticket.w + '/' + ticket.hintPriority + ' ' + shaderIdOf(ticket.a[1]) + '|' + ticket.a[2].slice(0, 40))
      .slice(0, 6)
      .join('; '),
  ],
  get sequentialShadersLeft() {
    const now = performance.now();
    return sequentialTickets.filter((ticket) => sequentialPriority(ticket, now) > 0).length + (sequentialJob ? 1 : 0);
  },
  get wantedSequentialShaders() {
    return sequentialTickets.filter((ticket) => ticket.w > 0).length;
  },
  get full() {
    return isWallShaderFull || (isMobile && !qualityLevel && !!tileAssemblyState.pendingWallUpgrade);
  },
  get qualityState() {
    return {
      qual: qualityLevel,
      economyLevel: qualityLevelState.economyLevel,
      scale: qualityLevelState.resolutionScale,
      hero: isVeilUp,
      ...(qualityLevelState.frameGovernor!.state as Partial<NonNullable<typeof qualityLevelState.frameGovernor>['state']>),
    };
  },
  frameGovernor: qualityLevelState.frameGovernor,
  get graphicsPanel() {
    return qualityLevelState.graphicsPanel;
  },
  pickQ: chooseQuality,
  setEconomyLevel: (economyLevel: number) => {
    qualityLevelState.economyLevel = economyLevel;
    resizeRender();
  },
  drawM: () => drawPass('m', camera),
  camera,
  get horizonOcclusion() {
    return horizonOcclusion;
  },
  setResolutionScale: (scale: number) => {
    qualityLevelState.resolutionScale = scale;
    resizeRender();
  },
  renderer,
  batchStats: batchState,
  get left() {
    return missingTileCount + (mustCompileInSequence ? 0 : urgentShadersLeft());
  },
  get landmarkWorker() {
    return landmarkLodState.currentLandmarkWorker();
  },
  get all() {
    return [...meshes, ...[...tiles.values(), ...detailTiles.values()].flatMap((tile) => tile.meshes)];
  },
  rend: renderFrame,
});

/** город: плитки, дома, вода, поиск места */
const describeCity = (loading: Loading) => ({
  segs: wallSegmentsOf,
  tileOf: tileIndexAt,
  isInsideBuilding,
  inSol: isInsideLandmark,
  roads: updateRoadsNear,
  shut: isRoadShut,
  city: tileStreamingState.city,
  tiles,
  detailTiles,
  queue: loading.arrivedTiles,
  pend: pendingTileJobs,
  areTilesReady,
  get extraStreamCenters() {
    return tileStreamingState.extraStreamCenters;
  },
  get treeField() {
    return tileStreamingState.treeField;
  },
  propGeometries,
  isWaterBlocked: (x: number, y: number, margin?: number) => floodState.isWaterBlocked(x, y, margin),
  freeAt: findClearSpot,
  wet: (x: number, y: number) => groundHeightState.isInsidePier(x, y),
  deck: roadDeckHeightAt,
  water: isWaterAt,
  ground: groundHeightAt,
  streetAt: streetNameAt,
  houseAt: addressInFront,
  onRd: (x: number, y: number) => roadDirectionAt(x, y),
  isNavigable: canBoatBeAt,
  get waterLevel() {
    return floodState.waterLevel;
  },
  setFloodInstantly: (level: number) => {
    floodState.isFlooding = level > 0;
    floodState.waterLevel = level > 0 ? FLOOD_WATER_LEVEL : NORMAL_WATER_LEVEL;
    sharedUniforms.uWl.value = floodState.waterLevel;
  },
  setFlood: toggleFlood,
  get flooded() {
    return floodState.isFlooding;
  },
  raiseBridge: raisePalaceBridge,
  get bridgeRaised() {
    return groundHeightState.isBridgeRaisedByPlayers;
  },
  bridge: (openness: number) => {
    groundHeightState.bridgeRaise = groundHeightState.bridgeRaiseGoal = openness;
  },
  landmarkLabels,
  search: searchPlaces,
  goHouse: goToBuilding,
  toggleMap: toggleCityMap,
  paintRaceMap: race.enabled ? paintMapTiles : undefined,
  get mapPins() {
    return mapPins;
  },
  get room() {
    return sidewalkOffsetForDebug;
  },
  get waterEffects() {
    return renderFrameState.waterEffects;
  },
});

/** жизнь города: люди, машины, сценки, погода, огни */
const describeStreet = () => ({
  get crowd() {
    return walkersState.crowd;
  },
  people: walkers,
  sit: () => shownSitters,
  cars: movingCars,
  still: standingCars,
  get carTraffic() {
    return streetTrafficState.carTraffic;
  },
  get flow() {
    return [movingCars.length, streetTrafficState.carTraffic!.want, walkers.length, walkers.want];
  },
  get trafficSignals() {
    return streetTrafficState.trafficSignals;
  },
  get convoy() {
    return streetTrafficState.motorcade;
  },
  convoyGo: startMotorcade,
  get trams() {
    return streetTrafficState.trams;
  },
  get tramPassengers() {
    return tramModeState.tramPassengers;
  },
  get ships() {
    return streetTrafficState.ships;
  },
  getParkAnimals: () => hudState.parkAnimals,
  get sceneManager() {
    return hudState.placeScenes;
  },
  getLocalDetails: () => hudState.localDetailsHud,
  meme: goToPlace,
  salute: toggleFireworks,
  playSalute: playFireworks,
  get saluteLeft() {
    return fireworksLeft();
  },
  sails: startScarletSails,
  sailsGo: launchShip,
  get ship() {
    return riverFestivalState.shipState;
  },
  get nightLights() {
    return streetLightsState.nightLights;
  },
  get newYearLights() {
    return streetLightsState.newYearLights;
  },
  weather,
  setWeather,
  setTime: setTimeOfDay,
  get daytime() {
    return dayStateState.timeOfDayKey;
  },
  setRain,
  get getConditions() {
    return currentSky;
  },
  get waterSpray() {
    return renderFrameState.waterSpray;
  },
});

/** игрок: режимы, перемещение, звук */
const describePlayer = () => ({
  graphicsSettings: gs,
  player,
  get mode() {
    return placementState.playerMode;
  },
  setMode: setPlayerMode,
  // Seat changes are already accepted by the room. Running the ordinary
  // enter/leave path here would park a duplicate or summon another vehicle.
  cabinMode(driving:boolean) {
    if (race.enabled) return;
    placementState.pressedKeys = {};
    placementState.playerMode = driving ? 'car' : 'walk';
    if (!driving) playerCar.hide();
    updateHud();
  },
  placePlayer,
  get keys() {
    return placementState.pressedKeys;
  },
  keys_: (keys: typeof placementState.pressedKeys) => {
    placementState.pressedKeys = keys;
  },
  move: movePlayer,
  step: (stepCount: number) => {
    for (let stepIndex = 0; stepIndex < stepCount; stepIndex++) {
      movePlayer(1 / 60);
    }
  },
  jump: jumpWhenReady,
  grid: race.enabled ? createGrid({
    enter: enterCity, jump: jumpWhenReady, settled: () => enterCityState.isWorldReady,
    vehicle: playerCar, placement: placementState, refresh: updateHud, frame: step => requestAnimationFrame(step),
  }) : undefined,
  get JP() {
    return placementState.pendingJump;
  },
  cross: coverWithSnapshot,
  iceAt: (x: number, y: number) => ((movementState.locomotion as { ice?: unknown }).ice ? movementState.locomotion!.ice(x, y) : 0),
  get looseProps() {
    return movementState.looseProps;
  },
  get particles() {
    return movementState.effects;
  },
  get WK() {
    return movementState.locomotion;
  },
  roofWalker,
  roofIn: standOnRoof,
  topIn: climbColonnade,
  topOut: leaveColonnade,
  topMove: moveOnColonnade,
  get MT() {
    return metroModeState.metro;
  },
  subIn: enterMetro,
  subOut: leaveMetro,
  ST: metroModeState.metroStations,
  rideTo: rideToStation,
  ride: startRide,
  glideFrom: startGlide,
  openGlider,
  toggleGlider,
  get canOpenGlider() {
    return canOpenGlider();
  },
  get glider() {
    return currentGlider();
  },
  tramGo: rideNearestTram,
  tramIn: boardTram,
  tramOut: leaveTram,
  get rideT() {
    return riddenTram;
  },
  get nearT() {
    return tramModeState.tramNearby;
  },
  berth: findBoatSpot,
  board: enterBoat,
  bump: pushBoatOffShips,
  hulls: boatObstacles,
  carState,
  playerCar,
  seatedAt: crew.touching.bind(crew),
  fleet,
  say: showToast,
  driveIn: startDriving,
  canBoard: canBoardCar,
  get carMarked() {
    return isCarMarked();
  },
  carHit: (x: number, y: number, height: number) => playerCar.hit(x, y, height),
  collideWithParkedCars,
  citySound,
});

/** Объект игры: им движок отдаёт себя частям вокруг и тестам. Поля с get читают текущее состояние. */
export type Game = ReturnType<typeof describeRendering> &
  ReturnType<typeof describeCity> &
  ReturnType<typeof describeStreet> &
  ReturnType<typeof describePlayer>;

export function createGameObject(loading: Loading): Game {
  const game = {};
  for (const part of [describeRendering(), describeCity(loading), describeStreet(), describePlayer()]) {
    Object.defineProperties(game, Object.getOwnPropertyDescriptors(part));
  }
  return game as Game;
}
