import { vectorLength } from '../../../shared/math/vector-length.ts';
import { movingCars, standingCars, streetTrafficState } from '../../traffic/street-traffic.ts';
import { isMobile } from '../../render/renderer.ts';
import { showToast } from '../../ui/hud.ts';
import { currentSky, weather } from '../../weather/day-state.ts';
import { boatModeState } from '../boat-mode.ts';
import { flyVelocity, placementState, player } from '../placement.ts';
import { soundPan } from './sound-pan.ts';
import type { CitySound } from '../../audio/city-sound.ts';
import type { SoundLevels } from './sound-levels.ts';

const VOICES = isMobile ? 3 : 6;
const HEARD = 90;
const SLOWEST = 0.5;

/** Машина рядом, какой её слышит звук города. */
interface NearCar {
  car: object;
  isBig: boolean;
  distance: number;
  speed: number;
  x: number;
  y: number;
  pan?: number;
}

/** Поток города и машины других игроков: движок держит их среди стоящих, но они едут. */
const drivenCars = () => [...movingCars, ...standingCars.filter((car) => (car.speed ?? 0) > SLOWEST)];

/** ближайшие машины, которые слышно */
const findNearCars = () => {
  const nearCars = drivenCars()
    .filter((car) => Math.abs(car.x - player.x) < HEARD && Math.abs(car.y - player.y) < HEARD)
    .map((car): NearCar => ({
      car,
      isBig: Boolean(('bus' in car && car.bus) || car.big),
      distance: vectorLength(car.x - player.x, car.y - player.y),
      speed: car.speed ?? 0,
      x: car.x,
      y: car.y,
    }))
    .filter((nearCar) => nearCar.distance < HEARD)
    .sort((carA, carB) => carA.distance - carB.distance)
    .slice(0, VOICES);
  for (const nearCar of nearCars) {
    nearCar.pan = soundPan(nearCar.x, nearCar.y);
  }
  return nearCars;
};

/** передаёт звуку города всё, что слышно игроку на улице */
export function updateStreetSound(citySound: CitySound, soundLevels: SoundLevels, dt: number) {
  const nearCars = findNearCars();
  const nearestTram = streetTrafficState.trams.filter((tram) => tram.sections).sort((tramA, tramB) => tramA.distance - tramB.distance)[0];
  citySound.drive(
    {
      cars: nearCars,
      wetness: Math.min(1, weather.pour),
      tram:
        nearestTram && nearestTram.distance < 130
          ? {
              distance: nearestTram.in ? 7 : nearestTram.distance,
              speed: nearestTram.speed,
              pan: soundPan(nearestTram.x, nearestTram.y),
            }
          : null,
    },
    dt,
  );
  citySound.update(
    {
      listenerHeight: player.eyeHeight,
      ...soundLevels,
      boat: placementState.playerMode == 'boat',
      speed:
        placementState.playerMode == 'boat'
          ? Math.abs(boatModeState.boatSpeed)
          : placementState.playerMode == 'fly'
            ? flyVelocity.length()
            : 0,
      winter: currentSky.win > 0.5,
      rain: player.eyeHeight < 400 ? weather.pour : 0,
      night: currentSky.night > 0.5,
      noon: () => {
        citySound.cannon(vectorLength(player.x + 60, player.y - 1080));
        showToast('Полуденный выстрел с Нарышкина бастиона');
      },
    },
    dt,
  );
}
