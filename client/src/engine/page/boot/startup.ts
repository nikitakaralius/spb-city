import { race } from '../race/mode.ts';
import { hooks } from '../../../game.ts';
import { applyFilmLook } from '../camera/film-look.ts';
import { buildPropCatalog } from '../props/prop-catalog.ts';
import { buildPropGeometry, propGeometries } from '../props/prop-geometries.ts';
import { crashCareLevel, isMobile, isSoftwareRendering, resizeRender } from '../render/renderer.ts';
import { tileStreamingState } from '../tiles/tile-streaming.ts';
import { registerServiceCars } from '../traffic/car-models.ts';
import { buildCarModels, refineCarModels } from '../traffic/car-paint.ts';
import { registerShips } from '../traffic/ships.ts';
import { streetTrafficState } from '../traffic/street-traffic.ts';
import { createTrams } from '../traffic/trams.ts';
import { registerTransit } from '../traffic/transit-models.ts';
import { setupControls } from '../ui/controls.ts';
import { gs } from '../ui/graphics-settings.ts';
import { updateHud } from '../ui/hud.ts';
import { enterCityState, showLoadingProgress } from './enter-city.ts';
import { isFailed, showFailureScreen, showOutOfMemoryScreen, showNoGpuMessage } from './failure.ts';
import { queryElement } from './page-context.ts';
import { afterVisibleTime, waitUntilVisible } from './page-lifecycle.ts';
import { openCity, unpackCity } from './startup/city-pack.ts';
import { startDrawnTextures } from './startup/drawn-textures.ts';
import { setUpFarGround } from './startup/far-ground.ts';
import { waitForFirstFrame } from './startup/finish-loading.ts';
import { createFrameLoop, createLoopState } from './startup/frame-loop.ts';
import { createFramePacing, watchActivity } from './startup/frame-pacing.ts';
import { requestNextShaders } from './startup/frame-shaders.ts';
import { createGameObject } from './startup/game-object.ts';
import { setUpFrameGovernor } from './startup/governor.ts';
import { indexRoads, setUpRoadRules } from './startup/index-roads.ts';
import { startLandmarks } from './startup/landmark-worker.ts';
import { createLoading } from './startup/loading.ts';
import { setUpLampMap, setUpLocalDetails, setUpNewYearLights, setUpNightLights } from './startup/night-lights.ts';
import { requestPeopleShaders, setUpPlayerMovement } from './startup/player-movement.ts';
import { precompileShaders } from './startup/precompile-shaders.ts';
import { setUpSky, setUpWater, setUpWaterSpray } from './startup/sky-and-water.ts';
import { chooseStartCenter, enterStartPlace, showIntroPlace } from './startup/start-place.ts';
import { setUpCrowd, setUpGrass, setUpGulls, setUpParkAnimals, setUpPlaceScenes } from './startup/street-life.ts';
import { pauseWorkersWhenHidden, releaseMemoryOnExit, startFirstTileWorkers } from './startup/tile-workers.ts';
import { emptyStreets, setUpCarTraffic, setUpMetro, setUpMotorcade, setUpShips, setUpTramPassengers } from './startup/traffic.ts';
import { setUpBoat, setUpTramDrawing, setUpVehicleDrawing } from './startup/vehicle-drawing.ts';
import { allowWallUpgrades } from './startup/wall-upgrade.ts';
import { reportStage } from './telemetry.ts';
import type { Loading } from './startup/loading.ts';
import type { StreetTrams } from '../traffic/trams.ts';

const yieldToBrowser = () => new Promise((resolve) => setTimeout(resolve)).then(() => waitUntilVisible(isMobile));

/** распаковка города, первые воркеры, памятники и дороги */
async function loadCity() {
  const { packedCity, workerUrl, cityBytes } = await unpackCity();
  reportStage('raw');
  showLoadingProgress(0.2);
  const loading = createLoading(packedCity, workerUrl, chooseStartCenter());
  startFirstTileWorkers(loading, cityBytes);
  releaseMemoryOnExit(loading);
  openCity(cityBytes);
  showLoadingProgress(0.3);
  startDrawnTextures(loading);
  startLandmarks(loading);
  reportStage('workers');
  if (isMobile) {
    pauseWorkersWhenHidden(loading);
  }
  await yieldToBrowser();
  setUpRoadRules();
  await yieldToBrowser();
  await indexRoads(yieldToBrowser);
  return loading;
}

/** небо, вода, земля и модели машин */
async function setUpWorld() {
  showLoadingProgress(0.4, 'Ставлю памятники');
  await yieldToBrowser();
  buildPropCatalog();
  await yieldToBrowser();
  await yieldToBrowser();
  setUpSky();
  await yieldToBrowser();
  setUpWater();
  setUpFarGround();
  await yieldToBrowser();
  await yieldToBrowser();
  showLoadingProgress(0.45);
  buildCarModels(propGeometries, buildPropGeometry);
  await yieldToBrowser();
  registerServiceCars(propGeometries, buildPropGeometry);
  refineCarModels(propGeometries);
  registerTransit(propGeometries, buildPropGeometry);
  registerShips(propGeometries, buildPropGeometry);
  showLoadingProgress(0.5);
  await yieldToBrowser();
}

/** люди, транспорт и звери: каждая система берёт созданные до неё */
function setUpStreets() {
  setUpVehicleDrawing();
  setUpCrowd();
  setUpTramDrawing();
  setUpGulls();
  setUpGrass();
  streetTrafficState.trams = createTrams(tileStreamingState.city) as unknown as StreetTrams;
  setUpPlaceScenes();
  setUpParkAnimals();
  setUpTramPassengers();
  setUpCarTraffic();
  setUpMotorcade();
  setUpShips();
  setUpMetro();
  setUpWaterSpray();
  setUpBoat();
  if (race.enabled) {
    const { trams, ships } = streetTrafficState;
    trams.length = ships.length = ships.moor.length = 0;
    trams.step = ships.step = () => {};
  }
  if (hooks.battle) {
    emptyStreets();
  }
}

/** движение игрока и огни */
async function setUpPlayerAndLights() {
  await yieldToBrowser();
  setUpPlayerMovement();
  await yieldToBrowser();
  setUpLampMap();
  setUpNightLights();
  setUpLocalDetails();
  setUpNewYearLights();
  requestPeopleShaders();
}

/** место старта, регулятор качества и цикл кадра */
async function startFrames(loading: Loading, { precompilePromise, isDirect3D }: ReturnType<typeof precompileShaders>) {
  const loop = createLoopState();
  const pacing = createFramePacing();
  enterStartPlace();
  showIntroPlace(loop.startSpot);
  requestNextShaders(loop, precompilePromise, isDirect3D);
  setUpFrameGovernor(pacing);
  const handleAnimationFrame = createFrameLoop(loading, loop, pacing);
  watchActivity(pacing);
  await waitForFirstFrame(loading, loop);
  reportStage('loop');
  requestAnimationFrame(handleAnimationFrame);
}

/** Запуск игры. Порядок шагов задаёт порядок случайных чисел, менять его нельзя. */
async function startGame() {
  showLoadingProgress(0.05, 'Распаковываю город');
  await new Promise((resolve) => setTimeout(resolve, 30));
  const firstShaders = precompileShaders();
  allowWallUpgrades();
  const loading = await loadCity();
  await setUpWorld();
  setUpStreets();
  await setUpPlayerAndLights();
  resizeRender();
  setupControls();
  updateHud();
  applyFilmLook(gs.film);
  showLoadingProgress(0.55, 'Строю кварталы');
  await startFrames(loading, firstShaders);
  window.__spb = createGameObject(loading);
  hooks.start(window.__spb);
}

export function launchGame() {
  isSoftwareRendering
    ? showNoGpuMessage()
    : crashCareLevel
      ? (startGame().catch((error) => {
          console.error(error);
          showFailureScreen('Город не запустился. Обнови страницу, а если не поможет, обнови браузер', error.message);
        }),
        afterVisibleTime(75000, () => {
          if (!(enterCityState.isWorldReady || isFailed())) {
            reportStage('slow');
            queryElement('#st').textContent += '. Дольше обычного: если так и стоит, обнови страницу';
          }
        }))
      : showOutOfMemoryScreen();
}
