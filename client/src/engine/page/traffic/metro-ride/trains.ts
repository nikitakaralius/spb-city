import { arrivalMessage } from './captions.ts';
import { nextStationName, stepForTrain } from './route.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { MetroContext, MetroPlace } from '../metro-ride.ts';
import type { SetStation } from './station.ts';

export const TRAIN_SPEED = 19;

const TRAIN_ACCELERATION = 1.25;

export const trainOnSide = (metro: Pick<MetroPlace, 'trains'>, side: number) => metro.trains[side > 0 ? 0 : 1];

/** поезд у платформы */
export interface MetroTrain {
  /** сторона платформы: 1 или -1 */
  g: number;
  /** сколько метров осталось до места остановки */
  trackOffset: number;
  speed: number;
  doorOpenness: number;
  /** 'away', 'in', 'open', 'go' или 'tun' */
  phase: string;
  phaseTimer: number;
  /** 1: про закрытие дверей уже объявили */
  w?: number;
  hasSwappedRiders?: number;
}

interface TrainDriverParts {
  context: MetroContext;
  metro: MetroPlace;
  setStation: SetStation;
  spawnCrowd: (shouldKeepRiders?: Flag) => void;
}

const createTrain = (side: number, delay: number): MetroTrain => ({
  g: side,
  trackOffset: 900,
  speed: 0,
  doorOpenness: 0,
  phase: 'away',
  phaseTimer: delay,
});

export const createTrains = (firstDelay: number, secondDelay: number) => [createTrain(1, firstDelay), createTrain(-1, secondDelay)];

/** движение поезда: ждёт в тоннеле, подъезжает, стоит с дверями, уезжает и везёт игрока до следующей станции */
export const createTrainDriver = ({ context, metro, setStation, spawnCrowd }: TrainDriverParts) => {
  const { citySound: sound, toast } = context;

  const waitAway = (train: MetroTrain, dt: number) => {
    train.phaseTimer -= dt;
    if (train.phaseTimer <= 0) {
      train.phase = 'in';
      train.trackOffset = 360;
      train.speed = TRAIN_SPEED;
    }
  };

  const approachPlatform = (train: MetroTrain, dt: number, isRiding: boolean) => {
    train.speed = Math.min(
      train.speed + TRAIN_ACCELERATION * dt,
      TRAIN_SPEED,
      Math.sqrt(2 * TRAIN_ACCELERATION * Math.max(train.trackOffset, 0)) + 0.05,
    );
    train.trackOffset -= train.speed * dt;
    if (train.trackOffset < 0.02) {
      train.trackOffset = 0;
      train.speed = 0;
      train.phase = 'open';
      train.phaseTimer = 17;
      sound.sub1('door');
      if (isRiding) {
        toast(arrivalMessage(metro));
      }
    }
  };

  const standWithDoors = (train: MetroTrain, dt: number, isRiding: boolean) => {
    train.phaseTimer -= dt;
    train.doorOpenness = train.phaseTimer > 1.4 ? Math.min(1, train.doorOpenness + dt / 1.1) : Math.max(0, train.doorOpenness - dt / 1.1);
    if (!train.w && train.phaseTimer < 4) {
      train.w = 1;
      if (isRiding || (Math.abs(metro.x) > 5 - metro.trackShift && metro.x * train.g > 0)) {
        toast('Осторожно, двери закрываются. Следующая станция «' + nextStationName(metro, train.g) + '»');
        sound.sub1('chime');
      }
    }
    if (train.phaseTimer <= 0) {
      train.doorOpenness = 0;
      train.w = 0;
      train.phase = 'go';
      if (isRiding) {
        metro.dir = stepForTrain(metro, train.g);
      }
    }
  };

  const leavePlatform = (train: MetroTrain, dt: number, isRiding: boolean) => {
    train.speed = Math.min(TRAIN_SPEED, train.speed + TRAIN_ACCELERATION * dt);
    train.trackOffset -= train.speed * dt;
    if (isRiding && train.trackOffset < -190) {
      train.phase = 'tun';
      train.phaseTimer = 9;
    } else if (train.trackOffset < -420) {
      train.phase = 'away';
      train.phaseTimer = 11 + Math.random() * 9;
      train.trackOffset = 900;
    }
  };

  const arriveAtNextStation = (train: MetroTrain) => {
    metro.lineDirection = metro.dir! * train.g;
    setStation(metro.lineIndex, metro.stationIndex + metro.dir!);
    const oppositeTrain = metro.trains[train.g > 0 ? 1 : 0];
    oppositeTrain.phase = 'away';
    oppositeTrain.trackOffset = 900;
    oppositeTrain.phaseTimer = 16;
    oppositeTrain.doorOpenness = 0;
    train.trackOffset += 400;
    train.phase = 'in';
    spawnCrowd(1);
  };

  const rideTunnel = (train: MetroTrain, dt: number) => {
    train.phaseTimer -= dt;
    train.speed = TRAIN_SPEED;
    train.trackOffset -= train.speed * dt;
    if (train.phaseTimer > 0) {
      if (train.trackOffset < -200) {
        train.trackOffset += 10;
      }
    } else if (train.trackOffset < -200) {
      arriveAtNextStation(train);
    }
  };

  const stepByPhase: Record<string, (train: MetroTrain, dt: number, isRiding: boolean) => void> = { away: waitAway, in: approachPlatform, open: standWithDoors, go: leavePlatform, tun: rideTunnel };

  return (train: MetroTrain, dt: number) => stepByPhase[train.phase](train, dt, metro.in == train.g);
};
