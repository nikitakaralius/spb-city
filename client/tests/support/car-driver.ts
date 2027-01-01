import type { CarState } from '../../src/engine/page/player/car-drive/state.ts';
import type { dynamics, DriveInput } from '../../src/engine/shared/driving/drive.ts';

export const FRAME = 1 / 60;

export const createCar = (overrides: object = {}): CarState => (({ x: 0, y: 0, a: 0, g: 0, speed: 0, sideSpeed: 0, w: 0, steerAngle: 0, forwardAcceleration: 0, heave: 0, rv: 0, throttle: 0, isBraking: 0, shiftTime: 0, gear: 1, rpm: 900, ...overrides }) as unknown as CarState);

export const pedals = (overrides: object = {}): DriveInput & { cap: number } => (({ throttle: 0, brake: 0, steering: 0, handbrake: false, reverse: false, grip: 1, slope: 0, ...overrides }) as DriveInput & { cap: number });

/** Ведёт машину seconds секунд с одними и теми же педалями, visit видит каждый кадр. */
export const ride = (drive: Pick<ReturnType<typeof dynamics.createDrive>, 'step'>, car: CarState, seconds: number, input: Partial<DriveInput>, visit: (car: CarState) => void = () => {}) => {
  for (let i = 0; i < Math.round(seconds / FRAME); i++) {
    drive.step(car, FRAME, pedals(input));
    visit(car);
  }
};
