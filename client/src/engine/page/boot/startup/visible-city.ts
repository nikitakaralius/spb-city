import { hooks } from '../../../../game.ts';
import { tileIndexAt } from '../../../shared/city/grid.ts';
import { stepPalaceBridge } from '../../city/ground-height.ts';
import { hasNoScenes } from '../../places/mode.ts';
import { stepFestival } from '../../places/river-festival.ts';
import { renderTools } from '../../people/walkers.ts';
import { prepareWallSegments } from '../../player/collision.ts';
import { movementState } from '../../player/movement.ts';
import { placementState, player } from '../../player/placement.ts';
import { stepSurroundings } from '../../player/surroundings.ts';
import { stepCar } from '../../player/vehicle-modes.ts';
import { updateGrass } from '../../props/prop-geometries.ts';
import { dropMesh } from '../../render/mesh-registry.ts';
import { camera, renderFrame, renderFrameState } from '../../render/render-frame.ts';
import { renderHeight, renderer } from '../../render/renderer.ts';
import { isWeakAndLow } from '../../tiles/tile-streaming.ts';
import { stepStreet } from '../../traffic/street-traffic.ts';
import { lookStick } from '../../ui/controls.ts';
import { hudState } from '../../ui/hud.ts';
import { updateLandmarkLabels } from '../../ui/landmark-labels.ts';
import { NORMAL_WATER_LEVEL, floodState, stepFlood } from '../../water/flood.ts';
import { currentSky, weather } from '../../weather/day-state.ts';
import { setWindStrength } from '../../weather/wind.ts';
import { stepSnapshot } from '../enter-city.ts';
import { frameCounters, qualityLevelState, requestedQuality, updateScheduler } from '../quality-level.ts';
import { runGuarded } from './run-guarded.ts';

/** открытый город: шаг всех систем и рисование кадра */
export function stepVisibleCity(dt: number) {
  runGuarded('мосты', () => stepPalaceBridge(dt));
  runGuarded('бриг', () => stepFestival(dt));
  if (placementState.playerMode != 'intro') {
    runGuarded('вода', () => stepFlood(dt));
  }
  if (player.eyeHeight < (requestedQuality ? 70 : 25) && renderFrameState.framesSinceReset % 3 == 0) {
    prepareWallSegments(
      tileIndexAt(
        player.x + (renderFrameState.framesSinceReset % 2 ? 110 : -110),
        player.y + (renderFrameState.framesSinceReset % 4 < 2 ? 110 : -110),
      ),
      1.5,
    );
  }
  if (lookStick) {
    lookStick.step(dt);
  }
  runGuarded('движение', () => stepStreet(dt));
  runGuarded('жизнь', () => stepSurroundings(dt));
  if (placementState.playerMode != 'intro' && !placementState.pendingJump && !isWeakAndLow()) {
    runGuarded('предметы', () => {
      setWindStrength(currentSky.wet, floodState.waterLevel > NORMAL_WATER_LEVEL ? 1 : 0, weather.now == 'storm' ? 1 : 0);
      const looseDt = updateScheduler.go('looseProps', dt);
      if (looseDt) {
        movementState.looseProps!.step(looseDt);
      }
      const effectsDt = updateScheduler.go('effects', dt);
      if (effectsDt) {
        movementState.effects!.step(effectsDt, renderHeight, camera.fov);
      }
    });
  }
  runGuarded('машина', () => stepCar(dt));
  runGuarded('небо', () => hooks.drawSky(renderTools));
  if (placementState.playerMode != 'intro' && !placementState.pendingJump) {
    const animalsDt = updateScheduler.go('animals', dt);
    const isWeak = isWeakAndLow();
    if (animalsDt && !hasNoScenes(location)) {
      runGuarded('звери', () => hudState.parkAnimals!.step(animalsDt, isWeak));
    }
  }
  if (placementState.playerMode != 'sub' && placementState.playerMode != 'intro' && !placementState.pendingJump) {
    const scenesDt = updateScheduler.go('scenes', dt);
    if (scenesDt) {
      runGuarded('сцены', () => hudState.placeScenes.step(scenesDt, dropMesh));
    } else {
      runGuarded('фигуры', () => hudState.placeScenes.showMoving());
    }
  }
  if (!isWeakAndLow()) {
    runGuarded('трава', updateGrass);
  }
  if (!qualityLevelState.frameGovernor!.skip) {
    if (qualityLevelState.isWatchingStats) {
      const renderInfo = renderer.info;
      frameCounters.triangles = renderInfo.render.triangles;
      frameCounters.calls = renderInfo.render.calls;
      Object.assign(renderInfo.render, { triangles: 0, calls: 0, points: 0 });
    }
    qualityLevelState.frameGovernor!.begin(qualityLevelState.isWatchingStats);
    renderFrame(dt || 0.016);
    qualityLevelState.frameGovernor!.end();
  }

  runGuarded('подписи', updateLandmarkLabels);
  stepSnapshot();
}
