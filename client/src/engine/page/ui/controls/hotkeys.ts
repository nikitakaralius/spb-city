import { playerCar } from '../../player/vehicle-modes.ts';
import { qualityLevelState } from '../../boot/quality-level.ts';
import { placementState } from '../../player/placement.ts';
import { toggleHud } from '../hud.ts';
import { isMapOpen, toggleCityMap } from '../city-map.ts';
import { pressHotkey } from './hotkey-actions.ts';

/** клавиатура: кому достаётся нажатие и какие клавиши зажаты */
export function setupHotkeys(searchInput: HTMLInputElement) {
  addEventListener('keydown', (keyEvent) => {
    if ((keyEvent.target as Element | null)?.tagName === 'SELECT' || keyEvent.target == searchInput || qualityLevelState.graphicsPanel!.own(keyEvent)) {
      return;
    }
    const keyCode = keyEvent.code;

    if (!(keyCode == 'Escape' && (placementState.isHudVisible ? qualityLevelState.graphicsPanel!.handleEscape() : (toggleHud(true), 1)))) {
      if (keyCode == 'Escape' && isMapOpen) {
        return toggleCityMap(false);
      }
      if (!(keyEvent.ctrlKey || keyEvent.metaKey || keyEvent.altKey)) {
        if (['Space', 'ArrowUp', 'ArrowDown'].includes(keyCode)) {
          keyEvent.preventDefault();
        }
        if (placementState.playerMode === 'car') {
          if (keyEvent.repeat && /^(Key[WASD]|Arrow(Up|Down|Left|Right)|Space|Backquote)$/.test(keyCode)) return;
          const keys = placementState.pressedKeys;
          if (!keyEvent.repeat && playerCar.isReady && !isMapOpen && !document.body.classList.contains('menu')) {
            if (keyCode === 'Space') keys.handTap = true;
            if (keyCode === 'Backquote') keys.clutchKick = true;
            if ((keyCode === 'KeyS' || keyCode === 'ArrowDown') && !(keys.KeyS || keys.ArrowDown || keys.Brake))
              playerCar.carState.brakeHold = false;
          }
        }
        if (!keyEvent.repeat && pressHotkey(keyEvent, searchInput)) {
          return;
        }
        placementState.pressedKeys[keyCode] = true;
      }
    }
  });
  addEventListener('keyup', (keyEvent) => {
    placementState.pressedKeys[keyEvent.code] = false;
  });
  addEventListener('blur', () => (placementState.pressedKeys = {}));
}
