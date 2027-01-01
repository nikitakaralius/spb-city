import { vectorLength } from '../../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE } from '../../../shared/city/grid.ts';
import { timeOfDayPresets } from '../../render/time-of-day.ts';
import { VIEWPOINTS } from '../../city/viewpoints.ts';
import { queryElement } from '../../boot/page-context.ts';
import { dayStateState, setTimeOfDay, snapSky } from '../../weather/day-state.ts';
import { enterCity, enterCityState, isContextLost, saveResumeState } from '../../boot/enter-city.ts';
import { jumpWhenReady, placePlayer, placementState, player, setPlayerMode } from '../../player/placement.ts';
import { streetNameAt } from '../../city/ground-height.ts';
import { isMapOpen } from '../city-map.ts';
import type { TimeOfDay } from '../../render/time-of-day.ts';

/** место прошлой прогулки в localStorage */
export interface SavedPlace {
  x: number;
  y: number;
  /** куда смотрел, градусы */
  a: number;
  t: TimeOfDay;
  /** улица */
  n: string;
}

const isFiniteNumber = (candidate: number) => typeof candidate == 'number' && isFinite(candidate);

/** можно ли вернуть игрока на место: оно внутри города и не у точки начала */
export const canReturnTo = (lastWalk: SavedPlace | null) =>
  lastWalk &&
  isFiniteNumber(lastWalk.x) &&
  isFiniteNumber(lastWalk.y) &&
  lastWalk.x > CITY_MIN_X &&
  lastWalk.y > CITY_MIN_Y &&
  lastWalk.x < CITY_MIN_X + TILE_COLUMNS * TILE_SIZE &&
  lastWalk.y < CITY_MIN_Y + TILE_ROWS * TILE_SIZE &&
  vectorLength(lastWalk.x - VIEWPOINTS[0][1], lastWalk.y - VIEWPOINTS[0][2]) > 150;

/** кнопка возврата на прошлое место и запись места раз в четыре секунды */
export function setupSavedWalk() {
  let lastWalk: SavedPlace = null!;
  try {
    lastWalk = JSON.parse(localStorage.getItem('spbp')!);
  } catch {}
  if (canReturnTo(lastWalk)) {
    if (!isFiniteNumber(lastWalk.a)) {
      lastWalk.a = 0;
    }
    if (typeof lastWalk.n != 'string') {
      lastWalk.n = '';
    }
    if (!Object.hasOwn(timeOfDayPresets, lastWalk.t)) {
      lastWalk.t = 'day';
    }
    const returnButton = queryElement('#gr');
    returnButton.hidden = false;
    returnButton.textContent = lastWalk.n ? 'Вернуться: ' + lastWalk.n : 'Вернуться на место';
    enterCityState.savedPlace = lastWalk;
    returnButton.onclick = () => {
      if (timeOfDayPresets[lastWalk.t]) {
        setTimeOfDay(lastWalk.t);
      }
      enterCity();
      jumpWhenReady(lastWalk.x, lastWalk.y, () => {
        snapSky();
        placePlayer(lastWalk.x, lastWalk.y, lastWalk.a);
        setPlayerMode('walk');
      });
    };
  }
  setInterval(() => {
    if (!isContextLost) {
      saveResumeState();
    }
    if (!(!placementState.hasEntered || placementState.playerMode == 'intro' || isMapOpen)) {
      try {
        localStorage.setItem(
          'spbp',
          JSON.stringify({
            x: Math.round(player.x),
            y: Math.round(player.y),
            a: Math.round(player.yaw * 57.2958),
            t: dayStateState.timeOfDayKey,
            n: streetNameAt(player.x, player.y, 90) || '',
          }),
        );
      } catch {}
    }
  }, 4000);
}
