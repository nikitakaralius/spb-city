import { quality } from '../../boot/quality.ts';
import { gs } from '../../ui/graphics-settings.ts';
import { currentSky } from '../../weather/day-state.ts';
import { sharedUniforms } from '../shared-uniforms.ts';
import { frameStats, isLightDesktop, qualityLevel } from '../../boot/quality-level.ts';
import { loadedDistance, tileStreamingState, tiles } from '../../tiles/tile-streaming.ts';
import { leanMode, setLeanMode, updateVisibility, visibilityStateVisibility } from '../../tiles/visibility.ts';
import { placementState, player } from '../../player/placement.ts';
import { hudState } from '../../ui/hud.ts';
import { redrawLampMap, streetLightsState, updateNearestLamps } from '../street-lights.ts';
import { farShaderDistances } from '../draw-pass.ts';
import { renderFrameState } from '../render-frame.ts';

/** упрощает сцену на слабом устройстве и решает, как далеко идут полные шейдеры земли */
export const chooseDetail = () => {
  if (leanMode.on ? qualityLevel : !qualityLevel && quality.weak) {
    setLeanMode(!leanMode.on);
  }
  farShaderDistances.g =
    farShaderDistances.buildings > 100000000
      ? 1000000000
      : currentSky.wet < 0.01 && !(currentSky.autumn! > 0.01 && farShaderDistances.buildings > 0)
        ? -1
        : farShaderDistances.buildings < 0
          ? 60
          : 1000000000;
};

/** видимость плиток, деревья, фонари и огни вокруг игрока */
export const updateVisibleWorld = () => {
  const visibilityStart = performance.now();
  updateVisibility();
  tileStreamingState.treeField.update(
    isLightDesktop() ? 0 : gs.trees,
    visibilityStateVisibility.sceneVersion,
    placementState.playerMode != 'sub' && placementState.playerMode != 'intro' && player.eyeHeight < 12,
  );
  if (frameStats) {
    frameStats.addTime('p', performance.now() - visibilityStart);
  }
  redrawLampMap();
  updateNearestLamps();
  streetLightsState.nightLights!.step(player.x, player.y, player.eyeHeight, currentSky.night);
  streetLightsState.newYearLights!.step(
    player.x,
    player.y,
    player.eyeHeight,
    currentSky.win,
    currentSky.night,
    tiles,
    visibilityStateVisibility.sceneVersion,
  );
  hudState.localDetailsHud!.step(qualityLevel, placementState.playerMode != 'intro' && placementState.playerMode != 'sub');
  if (
    streetLightsState.newYearLights!.lightStats &&
    streetLightsState.newYearLights!.lightStats.lit !== streetLightsState.newYearLampPoints
  ) {
    streetLightsState.newYearLampPoints = streetLightsState.newYearLights!.lightStats.lit;
    streetLightsState.isLampMapDirty = true;
  }
  if (renderFrameState.framesSinceReset % 20 == 1) {
    sharedUniforms.uHole.value.x = loadedDistance();
  }
};
