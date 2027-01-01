import { hooks } from '../../../game.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { timeOfDayPresets } from '../render/time-of-day.ts';
import { weatherKinds } from '../shaders/clouds.ts';
import { VIEWPOINTS } from '../city/viewpoints.ts';
import { factForPlace } from './place-facts.ts';
import { queryElement } from '../boot/page-context.ts';
import { dayStateState, weather } from '../weather/day-state.ts';
import { qualityLevelState } from '../boot/quality-level.ts';
import { placementState, player } from '../player/placement.ts';
import { floodState } from '../water/flood.ts';
import { isCarEnabled, playerCar } from '../player/vehicle-modes.ts';
import { rideState } from '../player/ride-mode.ts';
import { metroModeState } from '../player/metro-mode.ts';
import { keepAllowedHints } from './controls/actions.ts';
import type { LocalDetails } from '../landmarks/local-details.ts';
import type { SceneManager } from '../places/scene-engine.ts';
import type { TimeOfDay } from '../render/time-of-day.ts';
import type { createParkAnimals } from '../places/park-animals/create-park-animals.ts';

export const hudState = {
  placeNoteHoldUntil: 0,
  wasInMetroTrain: false,
  placeScenes: null! as SceneManager,
  localDetailsHud: null as LocalDetails | null,
  parkAnimals: null as ReturnType<typeof createParkAnimals> | null,
  shownNoteKey: '',
};

export const showToast: ((message: string, duration?: number) => void) & { hideTimer?: ReturnType<typeof setTimeout> } = (
  message,
  duration = 2600,
) => {
  const toastElement = queryElement('#toast');
  toastElement.textContent = message;
  toastElement.classList.add('on');
  clearTimeout(showToast.hideTimer);
  showToast.hideTimer = setTimeout(() => toastElement.classList.remove('on'), duration);
};

/** подсвечивает кнопки режима, времени, погоды и меняет подсказку */
export function updateHud() {
  document.querySelector<HTMLElement>('#mm [data-m=car]')!.hidden = !isCarEnabled;
  const isIceSeason = dayStateState.targetSky.win > 0.5 && floodState.waterLevel < -1;
  const boatButton = document.querySelector<HTMLElement>('#mm [data-m=boat]')!;
  boatButton.hidden = isIceSeason && placementState.playerMode != 'boat';
  qualityLevelState.graphicsPanel?.sync();
  qualityLevelState.graphicsPanel?.caps([
    ['mt', timeOfDayPresets[dayStateState.timeOfDayKey].title, 0],
    [
      'mw',
      floodState.isFlooding ? 'Наводнение' : weatherKinds.find((weatherKind) => weatherKind[0] == weather.now)?.[1] || 'Погода',
      floodState.isFlooding || weather.now != 'clear',
    ],
  ]);
  for (const modeButton of document.querySelectorAll<HTMLElement>('[data-m]')) {
    modeButton.classList.toggle('on', modeButton.dataset.m == placementState.playerMode);
  }
  for (const timeButton of document.querySelectorAll<HTMLElement>('[data-t]')) {
    timeButton.hidden = !timeOfDayPresets[timeButton.dataset.t as TimeOfDay];
    timeButton.classList.toggle('on', timeButton.dataset.t == dayStateState.timeOfDayKey);
  }
  for (const weatherButton of document.querySelectorAll<HTMLElement>('[data-w]')) {
    weatherButton.classList.toggle('on', weatherButton.dataset.w == weather.now);
  }
  const isTouch = matchMedia('(pointer:coarse)').matches;
  const areTouchControlsShown = isTouch && placementState.hasEntered && placementState.isHudVisible;
  queryElement('#jump').classList.toggle(
    'on',
    areTouchControlsShown &&
      (placementState.playerMode == 'walk' ||
        placementState.playerMode == 'roof' ||
        placementState.playerMode == 'fly' ||
        (placementState.playerMode == 'plane' && rideState.canJump)),
  );
  queryElement('#jump').setAttribute('aria-label', placementState.playerMode == 'fly' ? 'Выше' : 'Прыгнуть');
  queryElement('#down').classList.toggle('on', areTouchControlsShown && placementState.playerMode == 'fly');
  queryElement('#joy').classList.toggle('on', areTouchControlsShown && placementState.playerMode != 'plane');
  queryElement('#eye').classList.toggle('on', areTouchControlsShown && placementState.playerMode != 'car');
  for (const buttonSelector of ['#gas', '#brk', '#hrn', '#hbr', '#view']) {
    queryElement(buttonSelector).classList.toggle('on', areTouchControlsShown && placementState.playerMode == 'car');
  }
  queryElement('#road').classList.toggle('on', placementState.playerMode == 'car' && playerCar.stuck && placementState.isHudVisible);
  queryElement('#road').textContent = isTouch ? 'Вернуть на дорогу' : 'Вернуть на дорогу · Backspace';
  const hint = isTouch
    ? ''
    : placementState.playerMode == 'boat'
      ? 'WASD — плыть, Shift — быстрее, мышь — смотреть, J — взлететь' +
        (floodState.waterLevel > 0.9 ? ', U — убрать воду' : ', G — на берег')
      : placementState.playerMode == 'top'
        ? 'WASD — обойти колоннаду, мышь — смотреть, L — подписи, E — спуститься, J — взлететь'
        : placementState.playerMode == 'roof'
          ? 'WASD — идти, Shift — бежать, Space — прыгнуть, L — подписи, E — вниз, J — взлететь, Z — истребитель'
          : placementState.playerMode == 'sub'
            ? 'WASD — идти, Shift — быстрее, мышь — смотреть. Когда откроются двери, ' +
              (metroModeState.metro.in ? 'можно выйти' : 'заходи в вагон')
            : placementState.playerMode == 'tram'
              ? 'W и S — ходить по салону, мышь — смотреть, E — выйти, J — взлететь'
              : placementState.playerMode == 'car'
                ? 'W — газ, S — тормоз и назад, A и D — руль, Space — ручник, C — гудок, L — сменить вид, Q и E — поворотники, мышь — смотреть, F — выйти'
                : placementState.playerMode == 'fly'
                  ? player.jet
                    ? 'W и S — тяга, A и D — крен, Shift — форсаж, мышь — курс, ЛКМ — огонь, I — сменить вид, Z — катапультироваться'
                    : 'WASD — лететь, Space и C — выше и ниже, Shift — быстрее, L — подписи, G — на землю, Z — истребитель'
                  : placementState.playerMode == 'plane'
                    ? (rideState.canJump ? 'Space — прыгнуть, ' : '') + 'мышь — смотреть'
                    : placementState.playerMode == 'glide'
                      ? 'A и D — поворачивать, W — быстрее и круче вниз, S — медленнее и дальше, мышь — смотреть и вести'
                      : 'WASD — идти, Shift — бежать, Space — прыгнуть, J — взлететь, Z — истребитель, B — катер, M — карта, O — графика, H — убрать кнопки';
  queryElement('#hint').textContent = keepAllowedHints(hint, placementState.playerMode, hooks.allows);
}

export function toggleHud(shouldShow?: boolean) {
  placementState.isHudVisible = shouldShow ?? !placementState.isHudVisible;
  document.body.classList.toggle('bare', !placementState.isHudVisible);
  updateHud();
}

let noteShownAt = 0;

/** показывает рассказ о находке или месте рядом */
export function updatePlaceNote() {
  const noteElement = queryElement('#note');
  const sceneNote = placementState.playerMode != 'intro' && placementState.playerMode != 'sub' && hudState.placeScenes.note();
  if (sceneNote) {
    const noteKey = '*' + sceneNote[0] + (sceneNote[3] ? 1 : 0);
    if (noteKey != hudState.shownNoteKey) {
      hudState.shownNoteKey = noteKey;
      noteShownAt = performance.now();
      noteElement.textContent = '';
      if (sceneNote[3]) {
        const title = document.createElement('b');
        title.textContent = 'Находка ' + sceneNote[2];
        noteElement.append(title, document.createElement('br'));
      }
      noteElement.append(sceneNote[1]);
      if (sceneNote[3] && sceneNote[4]) {
        noteElement.append(
          document.createElement('br'),
          'Это была последняя. Дальше только выйти на улицу: там то же самое, но с погодой.',
        );
      }
      noteElement.classList.add('on');
    } else if (performance.now() - noteShownAt > (hudState.placeScenes.pinned ? 45000 : 14000)) {
      noteElement.classList.remove('on');
    }
    return;
  }
  let placeName = '';
  let nearestDistance = 1000000000;
  if (placementState.playerMode != 'intro' && placementState.playerMode != 'sub' && player.eyeHeight < 60) {
    for (const viewpoint of VIEWPOINTS) {
      const distance = vectorLength(viewpoint[1] - player.x, viewpoint[2] - player.y);
      const noticeRadius =
        viewpoint[0] == 'Лахта Центр' || viewpoint[0][0] == '«'
          ? 260
          : viewpoint[0] == 'Петропавловская крепость'
            ? 150
            : viewpoint[0] == 'Чижик-Пыжик'
              ? 25
              : 70;
      if (distance < noticeRadius * (hudState.shownNoteKey == viewpoint[0] ? 1.4 : 1) && distance < nearestDistance) {
        nearestDistance = distance;
        placeName = viewpoint[0];
      }
    }
  }
  if (placeName != hudState.shownNoteKey) {
    hudState.shownNoteKey = placeName;
    noteShownAt = performance.now();
    const fact = placeName && factForPlace(placeName);
    if (fact) {
      noteElement.textContent = fact;
    }
    noteElement.classList.toggle('on', !!fact);
  } else if (placeName && performance.now() - noteShownAt > 11000) {
    noteElement.classList.remove('on');
  }
}

export const findScene = (id: string) => hudState.placeScenes.entries.find((place) => place.description.id == id);
