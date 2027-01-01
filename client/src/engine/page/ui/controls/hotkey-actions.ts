import { race, blockedHotkey } from '../../race/mode.ts';
import { hooks } from '../../../../game.ts';
import { timeOfDayPresets } from '../../render/time-of-day.ts';
import { queryElement } from '../../boot/page-context.ts';
import { dayStateState, setRain, setTimeOfDay } from '../../weather/day-state.ts';
import { enterCity } from '../../boot/enter-city.ts';
import { qualityLevelState } from '../../boot/quality-level.ts';
import { placementState, player, requestMode } from '../../player/placement.ts';
import { togglePalaceBridge } from '../../city/ground-height.ts';
import { toggleFlood } from '../../water/flood.ts';
import { roofModeState } from '../../player/roof-mode.ts';
import { isCarEnabled, playerCar, returnCarToRoad } from '../../player/vehicle-modes.ts';
import { showToast, toggleHud } from '../hud.ts';
import { citySound } from '../../player/surroundings.ts';
import { landmarkLabelsState } from '../landmark-labels.ts';
import { doNearbyAction, riddenTram, tramModeState } from '../../player/tram-mode.ts';
import { enterMetro, metroModeState } from '../../player/metro-mode.ts';
import { toggleCityMap } from '../city-map.ts';
import { actionOfKey } from './actions.ts';
import { shiftVolume, toggleSound } from './sound-control.ts';
import { toggleFireworks } from '../../places/river-festival.ts';
import type { TimeOfDay } from '../../render/time-of-day.ts';

/** клавиши смены режима: машина, полёт, пешком, катер */
const pressModeHotkey = (keyCode: string) => {
  if (keyCode == 'KeyF' && isCarEnabled) {
    enterCity();
    requestMode(placementState.playerMode == 'car' ? 'walk' : 'car');
  }
  if (keyCode == 'KeyJ') {
    enterCity();
    requestMode(placementState.playerMode == 'fly' ? 'walk' : 'fly');
  }
  if (keyCode == 'KeyG') {
    enterCity();
    requestMode('walk');
  }
  if (keyCode == 'KeyB') {
    enterCity();
    requestMode(placementState.playerMode == 'boat' ? 'walk' : 'boat');
  }
};

/** клавиши города и интерфейса: карта, время, мост, салют, погода, звук, панели */
const pressCityHotkey = (keyCode: string) => {
  if (keyCode == 'KeyM') {
    toggleCityMap();
  }
  if (keyCode == 'KeyT') {
    const timeKeys = Object.keys(timeOfDayPresets);
    setTimeOfDay(timeKeys[(timeKeys.indexOf(dayStateState.timeOfDayKey) + 1) % timeKeys.length] as TimeOfDay);
    showToast(dayStateState.targetSky.title);
  }
  if (keyCode == 'KeyN') {
    togglePalaceBridge();
  }
  if (keyCode == 'KeyY') {
    toggleFireworks();
  }
  if (keyCode == 'KeyR') {
    setRain();
  }
  if (keyCode == 'KeyU') {
    enterCity();
    toggleFlood();
  }
  if (
    keyCode == 'KeyL' &&
    (placementState.playerMode == 'fly' || placementState.playerMode == 'top' || placementState.playerMode == 'roof')
  ) {
    landmarkLabelsState.areLabelsOn = !landmarkLabelsState.areLabelsOn;
  }
  if (keyCode == 'KeyV') {
    citySound.start();
    toggleSound();
  }
  if (keyCode == 'Minus' || keyCode == 'NumpadSubtract') {
    shiftVolume(-1);
  }
  if (keyCode == 'Equal' || keyCode == 'NumpadAdd') {
    shiftVolume(1);
  }
  if (keyCode == 'KeyH') {
    toggleHud();
  }
  if (keyCode == 'KeyO') {
    qualityLevelState.graphicsPanel!.open();
  }
};

/** клавиши действий на месте, true: нажатие потрачено и клавиша зажатой не считается */
const pressActionHotkey = (keyEvent: KeyboardEvent, searchInput: HTMLInputElement) => {
  const keyCode = keyEvent.code;
  if (placementState.playerMode == 'car') {
    if (keyCode == 'KeyQ' || keyCode == 'KeyE') {
      playerCar.sigSet(keyCode == 'KeyQ' ? 4 : 2);
      return true;
    }
    if (keyCode == 'Backspace') {
      keyEvent.preventDefault();
      returnCarToRoad();
      return true;
    }
  }
  if (
    keyCode == 'KeyE' &&
    (riddenTram ||
      tramModeState.tramNearby ||
      roofModeState.isNearColonnade ||
      placementState.playerMode == 'top' ||
      placementState.playerMode == 'sub' ||
      placementState.playerMode == 'roof')
  ) {
    keyEvent.preventDefault();
    doNearbyAction();
    return true;
  }
  if (keyCode == 'KeyE' && metroModeState.metroNearby) {
    keyEvent.preventDefault();
    enterMetro(metroModeState.metroNearby);
    return true;
  }
  if (keyCode == 'Slash' || (keyCode == 'Enter' && placementState.hasEntered)) {
    keyEvent.preventDefault();
    document.exitPointerLock();
    searchInput.focus();
  }
  if (keyCode == 'Space' && placementState.playerMode == 'walk') {
    player.isJumpQueued = 1;
  }
  return false;
};

/** выполняет действие клавиши, true: нажатие потрачено и клавиша зажатой не считается */
export function pressHotkey(keyEvent: KeyboardEvent, searchInput: HTMLInputElement) {
  if (race.enabled && blockedHotkey(keyEvent.code)) {
    keyEvent.preventDefault();
    return true;
  }
  const action = actionOfKey(keyEvent.code, placementState.playerMode);
  if (action && !hooks.allows(action, placementState.playerMode)) {
    return false;
  }
  pressModeHotkey(keyEvent.code);
  pressCityHotkey(keyEvent.code);
  return pressActionHotkey(keyEvent, searchInput);
}
