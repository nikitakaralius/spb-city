import { race } from '../../race/mode.ts';
import { initHideButtonsToggle } from '../hide-buttons.ts';
import { VIEWPOINTS } from '../../city/viewpoints.ts';
import { queryElement } from '../../boot/page-context.ts';
import { setRain, setTimeOfDay, setWeather } from '../../weather/day-state.ts';
import { isMobile } from '../../render/renderer.ts';
import { enterCity, enterCityState } from '../../boot/enter-city.ts';
import { qualityLevelState } from '../../boot/quality-level.ts';
import { startMotorcade } from '../../traffic/street-traffic.ts';
import { goToNearestFind, placementState, requestMode } from '../../player/placement.ts';
import { togglePalaceBridge } from '../../city/ground-height.ts';
import { floodState, toggleFlood } from '../../water/flood.ts';
import { returnCarToRoad } from '../../player/vehicle-modes.ts';
import { setupSoundControl, toggleSound } from './sound-control.ts';
import { doNearbyAction } from '../../player/tram-mode.ts';
import { enterMetro, metroModeState } from '../../player/metro-mode.ts';
import { toggleCityMap } from '../city-map.ts';
import { startScarletSails, toggleFireworks } from '../../places/river-festival.ts';
import type { PlayerMode } from '../../player/placement.ts';
import type { SearchOption } from '../place-search.ts';
import type { TimeOfDay } from '../../render/time-of-day.ts';
import type { WeatherKind } from '../../weather/sky.ts';

/** кнопки действий рядом с игроком, настроек, погоды и звука */
export function setupActionButtons(openResult: (option: SearchOption) => void) {
  queryElement('#metro').onclick = () => metroModeState.metroNearby && enterMetro(metroModeState.metroNearby);
  queryElement('#edge').onclick = (clickEvent) => {
    (clickEvent.currentTarget as HTMLElement).blur();
    openResult({
      title: VIEWPOINTS[0][0],
      viewpoint: VIEWPOINTS[0],
    });
  };
  queryElement('#road').onclick = (clickEvent) => {
    (clickEvent.currentTarget as HTMLElement).blur();
    returnCarToRoad();
  };
  queryElement('#tram').onclick = (clickEvent) => {
    (clickEvent.currentTarget as HTMLElement).blur();
    doNearbyAction();
  };
  if (matchMedia('(pointer:coarse) and (max-width:380px)').matches) {
    queryElement<HTMLInputElement>('#q').placeholder = 'Адрес';
  }
  enterCityState.startHideButtons = (isMobile && initHideButtonsToggle()) as (() => void) | null;
  queryElement('#bq').onclick = queryElement('#bset').onclick = (clickEvent) => {
    (clickEvent.currentTarget as HTMLElement).blur();
    qualityLevelState.graphicsPanel!.open();
  };
  document.querySelectorAll<HTMLElement>('[data-w]').forEach(
    (weatherButton) =>
      (weatherButton.onclick = () => {
        if (floodState.isFlooding) {
          toggleFlood(false);
        }
        setWeather(weatherButton.dataset.w as WeatherKind);
      }),
  );
  queryElement('#bsail').onclick = startScarletSails;
  queryElement('#bconv').onclick = startMotorcade;
  queryElement('#bfind').onclick = goToNearestFind;
  setupSoundControl();
  queryElement('#bsnd').onclick = (clickEvent) => {
    enterCity();
    toggleSound();
    (clickEvent.currentTarget as HTMLElement).blur();
  };
}

/** кнопки меню: режимы, время суток, погода, карта */
export function setupMenuButtons() {
  document.querySelectorAll<HTMLElement>('[data-m]').forEach(
    (modeButton) =>
      (modeButton.onclick = () => {
        enterCity();

        requestMode(modeButton.dataset.m as PlayerMode);
        modeButton.blur();
      }),
  );
  document.querySelectorAll<HTMLElement>('[data-t]').forEach(
    (timeButton) =>
      (timeButton.onclick = () => {
        setTimeOfDay(timeButton.dataset.t as TimeOfDay);
        timeButton.blur();
      }),
  );
  queryElement('#bfl').onclick = (clickEvent) => {
    (clickEvent.currentTarget as HTMLElement).blur();
    enterCity();

    toggleFlood();
  };
  document.querySelectorAll<HTMLElement>('[data-w]').forEach(
    (weatherButton) =>
      (weatherButton.onclick = () => {
        setWeather(weatherButton.dataset.w as WeatherKind);
        weatherButton.blur();
      }),
  );
  queryElement('#brain').onclick = (clickEvent) => {
    setRain();
    (clickEvent.currentTarget as HTMLElement).blur();
  };
  queryElement('#bmap').onclick = (clickEvent) => {
    toggleCityMap();
    (clickEvent.currentTarget as HTMLElement).blur();
  };
  queryElement('#bbr').onclick = (clickEvent) => {
    togglePalaceBridge();
    (clickEvent.currentTarget as HTMLElement).blur();
  };
  queryElement('#bfw').onclick = (clickEvent) => {
    toggleFireworks();
    (clickEvent.currentTarget as HTMLElement).blur();
  };
  queryElement('#mclose').onclick = () => toggleCityMap(false);
}

/** открытие карты по миникарте, раскрытие и закрытие меню */
export function setupPanelButtons(gameCanvas: HTMLElement) {
  if (!race.enabled) queryElement('#mini').onclick = () => {
    if (placementState.hasEntered) {
      toggleCityMap(true);
    }
  };
  {
    let pointerLockCount = 0;
    document.addEventListener('pointerlockchange', () => {
      if (document.pointerLockElement && !pointerLockCount++) {
        0;
      }
    });
  }
  for (const panelSelector of ['#mm', '#ma']) {
    queryElement(panelSelector).addEventListener('click', (clickEvent) => {
      if ((clickEvent.target as Element).closest('button')) {
        queryElement('#top').classList.remove('m');
      }
    });
  }
  queryElement('#bmenu').onclick = () => {
    if (queryElement('#top').classList.toggle('m')) {
      for (const activeButton of document.querySelectorAll<HTMLElement>('#mt .mp .on,#mw .mp .on,#mm .on')) {
        const buttonRow = activeButton.parentNode as HTMLElement;
        buttonRow.scrollLeft = activeButton.offsetLeft - (buttonRow.clientWidth - activeButton.offsetWidth) / 2;
      }
    }
  };
  gameCanvas.addEventListener('pointerdown', () => queryElement('#top').classList.remove('m'));
}
