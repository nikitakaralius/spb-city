import { dynamics } from '../engine/shared/driving/drive.ts';
import { createGarage, profile } from '../engine/page/driving/garage.ts';
import { clamp } from '../shared/math.ts';
import { createCarCamera } from './camera.ts';
import { createDash } from './dash.ts';
import { runOver } from './run-over.ts';
import { createTireTraces } from './tire-traces.ts';
import { createCarVoice } from './voice.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { PlayerCar } from '../engine/page/player/car-drive.ts';
import type { CameraPlace } from '../engine/page/player/car-drive/driver-view.ts';
import type { CarState } from '../engine/page/player/car-drive/state.ts';
import type { Player } from '../engine/page/player/placement.ts';
import type { DriveInput } from '../engine/shared/driving/drive.ts';
import type { People } from '../people/index.ts';
import type { Crash } from './crash.ts';
import type { SkidKit } from './skid-marks.ts';
import type { createCarSound } from './sound.ts';
import type { SoundOut } from './voice.ts';

export type Car = ReturnType<typeof startCar>;

interface CarParts {
  game: Game;
  people: Pick<People, 'trace' | 'hit'>;
  crash: Pick<Crash, 'step'>;
  createCarSound: typeof createCarSound;
}

const BUMPER = { edge: 0.7, slowest: 4, softest: 1.5 };

const { abs, cos, hypot, max, sin } = Math;

export const startCar = ({ game, people, crash, createCarSound }: CarParts) => {
  const drive = dynamics.createDrive();
  const camera = createCarCamera(game);
  const garage = createGarage(drive, camera);
  const traces = createTireTraces(game);
  const voice = createCarVoice({ game, state: drive.state, createCarSound });
  let current: CarState | null = null;
  let placement: number | undefined;
  let dash: ReturnType<typeof createDash> | null = null;

  const hitPeople = (car: CarState, dt: number) => {
    const [s, c] = [sin(car.a), cos(car.a)];
    const motion = { x: car.x, y: car.y, height: car.g + 0.7, vx: s * car.speed + c * car.sideSpeed, vy: c * car.speed - s * car.sideSpeed, speed: hypot(car.speed, car.sideSpeed) };
    runOver(people, motion, BUMPER, dt, () => {
      game.citySound.hit('melon', 0.8);
      car.speed *= 0.96;
    });
  };

  const limitSpeed = (car: CarState, cap: number, input: DriveInput) => {
    const room = cap - abs(car.speed);
    return { ...input, throttle: input.throttle * clamp(room, 0, 1), brake: max(input.brake, room < -0.5 ? 0.5 : 0) };
  };

  addEventListener('keydown', (event) => {
    if (event.code !== 'KeyL' || event.repeat || (event.target as Element).matches?.('input') || game.mode !== 'car') return;
    camera.nextView();
  });

  return {
    state: drive.state,
    changeVehicle: () => garage.reset(),
    get car() {
      return current;
    },
    get view() {
      return traces.view;
    },
    get inside() {
      return camera.inside;
    },
    get follow() {
      return camera.inside ? 1 : 0.5;
    },
    get pitch() {
      return camera.inside ? -0.09 : -0.13;
    },
    nextView: camera.nextView,
    drive(car: CarState, dt: number, { cap, ...input }: DriveInput & { cap: number }) {
      current = car;
      voice.holdHandbrake(Boolean(input.handbrake));
      // A sub-step pedal tap must survive even when the car has not moved yet.
      if (car.placement !== placement) drive.reset();
      placement = car.placement;
      const before = car.a;
      car.vehicleProfile = profile;
      input.steering *= profile.steeringScale ?? 1;
      input.throttle *= profile.power ?? 1;
      drive.step(car, dt, limitSpeed(car, Math.min(cap, profile.speedLimit ?? cap), input));
      garage.step(car, dt);
      hitPeople(car, dt);
      traces.leave(car, drive.state, dt);
      return car.a - before;
    },
    heading: (car: CarState) => camera.heading(car, drive.state.angle),
    frame(kit: SkidKit, vehicle: PlayerCar) {
      traces.attach(kit);
      garage.frame(kit, vehicle, camera.inside && game.mode === 'car');
      crash.step();
      if (!vehicle.on) dash?.hide();
    },
    draw(car: CarState) {
      (dash ??= createDash()).show(car, camera.inside);
    },
    camera(car: CarState, place: CameraPlace, player: Pick<Player, 'yaw' | 'pitch'>, dt = 1 / 60) {
      camera.put(car, place, player, dt);
      return [0, 0];
    },
    sound: (vehicle: Pick<PlayerCar, 'on' | 'carState'>, dt: number, honk: boolean, audio: SoundOut) => voice.play(vehicle, dt, { honk, inside: camera.inside }, audio),
  };
};
