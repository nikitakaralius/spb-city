import { race } from '../race/mode.ts';
import { hooks } from '../../../game.ts';
import { gs, renderPixelRatio, setSetting } from './graphics-settings.ts';
import { createLookStick } from './look-stick.ts';
import { createGraphicsPanel } from './graphics-panel.ts';
import { queryElement } from '../boot/page-context.ts';
import { isMobile, renderer, resizeRender } from '../render/webgl-renderer.ts';
import { enterCity } from '../boot/enter-city.ts';
import { applySettingChange, chooseQuality, frameCounters, qualityLevelState, requestedQuality } from '../boot/quality-level.ts';
import { showToast, toggleHud, updateHud } from './hud.ts';
import { drawCityMap, isMapOpen } from './city-map.ts';
import { joystick, createJoystick } from './controls/joystick.ts';
import { createSearchBox } from './controls/search-box.ts';
import { setupActionButtons, setupMenuButtons, setupPanelButtons } from './controls/menu-buttons.ts';
import { setupHoldButtons } from './controls/hold-buttons.ts';
import { turnView, setupLookPointers } from './controls/look-pointers.ts';
import { setupPointerRelease } from './controls/pointer-release.ts';
import { setupHotkeys } from './controls/hotkeys.ts';
import { setupMapGestures } from './controls/map-gestures.ts';
import { setupBackButton } from './controls/back-button.ts';
import { hideForbiddenButtons } from './controls/actions.ts';
import { setupSavedWalk } from './controls/saved-walk.ts';
import type { LookDrag } from './controls/look-pointers.ts';
import type { LookStick } from './look-stick.ts';

export { joystick };

export let lookStick: LookStick = null!;

/** подписки кнопок, поиска, джойстика, мыши, клавиш, карты и кнопки назад: порядок вызовов задаёт порядок обработчиков */
export function setupControls() {
  qualityLevelState.graphicsPanel = createGraphicsPanel({
    touch: isMobile,
    getQualityLevel: () => requestedQuality,
    auto: () => qualityLevelState.frameGovernor!.on,
    level: (level: number | string) => {
      chooseQuality(level as string);
      updateHud();
    },
    set: (settingKey: string, settingValue: number) => {
      setSetting(settingKey, settingValue, requestedQuality);
      if (settingKey == 'res') {
        qualityLevelState.resolutionScale = 1;
        qualityLevelState.economyLevel = 0;
        qualityLevelState.frameGovernor!.reset();
      }
      applySettingChange(settingKey);
    },
    apply: applySettingChange,
    dpr: () => devicePixelRatio || 1,
    getSettingValue: (settingKey: string) => (settingKey == 'res' ? renderPixelRatio() : gs[settingKey]),
    hide: () => {
      toggleHud(false);
      (showToast as { wasHudHidden?: number }).wasHudHidden = 1;
    },
    watch: (isWatching: boolean) => {
      qualityLevelState.isWatchingStats = isWatching;
      renderer.info.autoReset = !isWatching;
    },
    stat: () => frameCounters,
  });
  const { searchInput, openResult, listen } = createSearchBox();
  setupActionButtons(race.enabled ? () => {} : openResult);
  if (!race.enabled) listen();
  setupHoldButtons();
  setupMenuButtons();
  const gameCanvas = queryElement('#c');
  const joystickControl = createJoystick();
  const look: LookDrag = { drag: null };
  lookStick = createLookStick(queryElement('#eye'), turnView);
  hooks.offerLook(lookStick.drag);
  setupLookPointers({ gameCanvas, joystickControl, lookStick, look });
  setupPointerRelease({ joystickControl, lookStick, look });
  setupHotkeys(searchInput);
  addEventListener('resize', () => {
    resizeRender();
    if (isMapOpen) {
      drawCityMap();
    }
  });
  setupPanelButtons(gameCanvas);
  if (!race.enabled) setupMapGestures();
  if (isMobile) {
    setupBackButton();
  }
  const go = queryElement('#go');
  go.onclick = () => {
    go.blur();
    enterCity(true);
  };
  if (!race.enabled && hooks.allows('return')) {
    setupSavedWalk();
  }
  hideForbiddenButtons(hooks.allows);
}
