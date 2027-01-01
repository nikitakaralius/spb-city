import { hooks } from '../../../../game.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { queryElement } from '../../boot/page-context.ts';
import { enterCityState } from '../../boot/enter-city.ts';
import { urgentShadersLeft } from '../../render/shader-queue.ts';
import { tileStreamingState } from '../../tiles/tile-streaming.ts';
import { streetTrafficState } from '../../traffic/street-traffic.ts';
import { floodState } from '../../water/flood.ts';
import { metroModeState } from '../metro-mode.ts';
import { placementState, player } from '../placement.ts';
import { isaacCenter, roofModeState } from '../roof-mode.ts';
import { tramModeState } from '../tram-mode.ts';

/** слово на кнопке, перед ним клавиша; на сенсорном экране клавиши нет */
const label = (button: HTMLElement, text: string) => {
  const key = Object.assign(document.createElement('kbd'), { textContent: 'E' });
  button.replaceChildren(...(matchMedia('(pointer:coarse)').matches ? [] : [key]), text);
};

/** кнопка действия под землёй; кнопка входа в метро там не нужна */
export function showMetroAction() {
  const metroAction = metroModeState.metro.act();
  if (metroAction !== tramModeState.actionText) {
    tramModeState.actionText = metroAction;
    const actionButton = queryElement('#tram');
    actionButton.classList.toggle('on', !!metroAction);
    actionButton.classList.remove('top');
    label(actionButton, metroAction || '');
  }
  queryElement('#metro').classList.remove('on');
  metroModeState.metroNearby = null;
}

/** вход в метро ближе 34 метров: название станции без номера или null */
const findStationNearby = () => {
  let nearestDistance = 34;
  let stationName: string | null = null;
  if (placementState.playerMode == 'walk' && hooks.allows('metro')) {
    for (const entrance of (tileStreamingState.city.metroEntrances ||= tileStreamingState.city.streetNodes.filter(
      (cityPoint) => cityPoint[0] == 4 && cityPoint[3],
    ))) {
      const distance = vectorLength(entrance[1] - player.x, entrance[2] - player.y);
      if (distance < nearestDistance) {
        nearestDistance = distance;
        stationName = tileStreamingState.city.names[entrance[3] - 1].replace(/\s*-\s*\d+$/, '');
      }
    }
  }

  return stationName;
};

/** последний из трамваев, у секции которого стоит игрок */
const findTramNearby = () => {
  tramModeState.tramNearby = null;
  if (placementState.playerMode == 'walk' && floodState.waterLevel < 0) {
    for (const tram of streetTrafficState.trams) {
      if (tram.sections) {
        for (const [sectionX, sectionY, sectionYaw] of tram.sections) {
          const dx = player.x - sectionX;
          const dy = player.y - sectionY;
          if (
            Math.abs(dx * Math.sin(sectionYaw) + dy * Math.cos(sectionYaw)) < 9 &&
            Math.abs(dx * Math.cos(sectionYaw) - dy * Math.sin(sectionYaw)) < 7
          ) {
            tramModeState.tramNearby = tram;
          }
        }
      }
    }
  }
};

const chooseActionText = () =>
  placementState.playerMode == 'roof'
    ? 'Вниз'
    : placementState.playerMode == 'tram'
      ? 'Выйти'
      : placementState.playerMode == 'top'
        ? 'Вниз'
        : tramModeState.tramNearby
          ? 'Трамвай'
          : roofModeState.isNearColonnade
            ? 'Колоннада'
            : '';

const showAction = (newActionText: string) => {
  if (newActionText !== tramModeState.actionText) {
    tramModeState.actionText = newActionText;
    const actionButton = queryElement('#tram');
    actionButton.classList.toggle('on', !!newActionText);
    actionButton.classList.toggle(
      'top',
      placementState.playerMode == 'top' ||
        placementState.playerMode == 'roof' ||
        (!tramModeState.tramNearby && roofModeState.isNearColonnade),
    );
    if (newActionText) {
      label(actionButton, newActionText);
    }
  }
};

const showStation = (stationName: string | null) => {
  if (stationName !== metroModeState.metroNearby) {
    metroModeState.metroNearby = stationName;
    if (stationName && enterCityState.isWorldReady && !urgentShadersLeft()) {
      metroModeState.metro.prep();
    }
    const metroButton = queryElement('#metro');
    metroButton.classList.toggle('on', !!stationName);
    if (stationName) {
      label(metroButton, 'Метро «' + stationName + '»');
    }
  }
};

/** ищет рядом метро, трамвай и колоннаду и показывает кнопки; действие важнее входа в метро */
export function offerNearbyActions() {
  const stationName = findStationNearby();
  findTramNearby();
  roofModeState.isNearColonnade =
    hooks.allows('colonnade') && placementState.playerMode == 'walk' && vectorLength(player.x - isaacCenter[0], player.y - isaacCenter[1]) < 168;
  const newActionText = chooseActionText();
  showAction(newActionText);
  showStation(newActionText ? null : stationName);
}
