import type { Flag } from './engine/shared/math/scalar.ts';
import { isAllowed } from './battle/allowed.ts';
import { cadence } from './player/stride.ts';
import type { Camera, PerspectiveCamera, Vector4 } from 'three';
import type { Car } from './car/index.ts';
import type { Crash, CrashLinks } from './car/crash.ts';
import type { SkidKit } from './car/skid-marks.ts';
import type { SoundOut } from './car/voice.ts';
import type { Wreck } from './car/wrecks.ts';
import type { Game } from './engine/page/boot/startup/game-object.ts';
import type { CrowdPerson, Walker } from './engine/page/people/walkers/kit.ts';
import type { PlayerCar } from './engine/page/player/car-drive.ts';
import type { CameraPlace } from './engine/page/player/car-drive/driver-view.ts';
import type { CarState } from './engine/page/player/car-drive/state.ts';
import type { Player } from './engine/page/player/placement.ts';
import type { DetailTile } from './engine/page/tiles/tile-assembly/kit.ts';
import type { StandingCar } from './engine/page/traffic/cars/car-record.ts';
import type { Vec3 } from './engine/shared/math/vec3.ts';
import type { GameParts } from './game.ts';
import type { Running } from './player/footwork/slide.ts';
import type { DrawKit } from './world/instances.ts';

/** поворот взгляда на столько точек экрана */
export type Look = (dx: number, dy: number) => void;

/** большая карта: canvas, перевод метров в точки и точек на метр */
export interface CityMapKit {
  canvas: CanvasRenderingContext2D;
  toMap: (x: number, y: number) => number[];
  scale: number;
}

/** что игре даёт прослойка: прохожие этого кадра и взгляд от экранного стика */
export interface HookLinks {
  crowd: () => Walker[] | undefined;
  look: Look;
}

interface HooksOptions {
  prepare: () => void;
  start: (game: Game, links: HookLinks) => GameParts;
  battle?: boolean;
}

export type Hooks = ReturnType<typeof createHooks>;

const nothing = () => {};

/**
 * Всё, что движок вызывает из нашего кода.
 * Движок начинает звать их раньше, чем игра готова, поэтому до start() отвечают спокойные значения.
 */
export const createHooks = ({ prepare, start, battle = false }: HooksOptions) => {
  let parts: GameParts | null = null;
  let links: CrashLinks | null = null;
  let crowd: Walker[] | undefined;
  let look: Look = nothing;
  prepare();

  return {
    start(game: Game) {
      parts = start(game, { crowd: () => crowd, look: (dx, dy) => look(dx, dy) });
      if (links) parts.crash.connect(links);
    },

    /** Идёт батл-рояль: без полёта, катера, переносов по карте, прохожих и потока машин. */
    battle,
    /** Работает ли действие города в этом режиме игрока. В бою решает список src/battle/allowed.ts. */
    allows: (action: string, mode?: string): boolean => !battle || isAllowed(action, mode),

    /** Каждый кадр, на любой высоте. drawWorld реже и только у земли. */
    drawSky: (kit: DrawKit) => parts?.drawSky?.(kit),
    /** Большая карта: canvas, перевод метров в точки toMap(x, y) и точек на метр scale. */
    drawCityMap: (kit: CityMapKit) => parts?.drawCityMap?.(kit),
    drawWorld: (kit: DrawKit) => parts?.drawWorld(kit),
    showCrowd: (men: CrowdPerson[]): CrowdPerson[] => (crowd = men as Walker[]),
    offerLook: (drag: Look) => (look = drag),

    car: {
      changeVehicle: () => parts?.car.changeVehicle?.(),
      drive: (car: CarState, dt: number, input: Parameters<Car['drive']>[2]): number => parts?.car.drive(car, dt, input) ?? 0,
      heading: (car: CarState): number => parts?.car.heading(car) ?? 0,
      camera: (car: CarState, place: CameraPlace, player: Player) => parts?.car.camera(car, place, player) as number[],
      draw: (car: CarState) => parts?.car.draw(car),
      frame: (kit: SkidKit, vehicle: PlayerCar) => parts?.car.frame(kit, vehicle),
      sound: (vehicle: PlayerCar, dt: number, honk: boolean, audio: SoundOut) => parts?.car.sound(vehicle, dt, honk, audio),
      get inside(): boolean { return parts?.car.inside ?? true; },
      get follow(): number { return parts?.car.follow ?? 1; },
      get pitch(): number { return parts?.car.pitch ?? 0; },
      get bodyPitch(): number { return parts?.car.state.pitch ?? 0; },
      get bodyRoll(): number { return parts?.car.state.roll ?? 0; },
    },

    crash: {
      connect(world: CrashLinks) {
        links = world;
        parts?.crash.connect(world);
      },
      parked: (cell: DetailTile, index: number) => ({ cell, index }),
      strike: (...hit: Parameters<Crash['strike']>): number[] | null => parts?.crash.strike(...hit) ?? null,
      /** Убирает обычные припаркованные машины, которые мешают этим. */
      clearParked: (bodies: StandingCar[]) => parts?.crash.clearParked(bodies),
      block: (x: number, y: number): number[] | null => parts?.crash.block(x, y) ?? null,
      crunch(x: number, y: number, power: number) {
        parts?.crash.crunch(x, y, power);
        parts?.health.crash(power);
      },
      get self(): Wreck | null { return parts?.crash.self ?? null; },
      get version(): number { return parts?.crash.version ?? 0; },
    },

    player: {
      land(speed: number, vx?: number, vy?: number) {
        if (vx !== undefined && vy !== undefined && parts?.footwork?.land(speed, vx, vy)) return true;
        parts?.health.land(speed);
        return false;
      },
      fly: (dt: number, forward: number, side: number, fast: boolean) =>
        parts?.jet?.fly(dt, forward, side, fast) ?? false,
      camera(camera: Camera) {
        parts?.health.camera(camera);
        parts?.jet?.camera(camera);
      },
      view(pitch: number, yaw: number, roll: number, camera: PerspectiveCamera): number[] {
        const angles = parts?.footwork?.view([pitch, yaw, roll], camera) ?? [pitch, yaw, roll];
        return parts?.weapon?.view(...(angles as Vec3), camera) ?? angles;
      },
      lookSpeed: (): number => parts?.weapon?.lookSpeed() ?? 1,
      walkSpeed: (): number => parts?.weapon?.walkSpeed() ?? 1,
      running(wanted: Flag, forward: number): Flag {
        const aiming = Boolean(parts?.weapon?.aiming);
        parts?.weapon?.holdBreath?.(aiming && Boolean(wanted));
        const free = parts?.footwork ? parts.footwork.run(wanted && !aiming, parts.weapon?.agility?.()) : wanted;
        return parts?.weapon ? parts.weapon.running(free, forward) : free;
      },
      boost: (): number => parts?.weapon?.boost() ?? 1,
      cadence: (speed: number) => (['slide', 'ride'].includes(parts?.footwork?.stance ?? '') ? 0 : cadence(speed)),
      /** Скорость [x, y], если игрока несёт подкат или самокат, иначе null. */
      carry: (dt: number, body: Running): number[] | null => parts?.footwork?.step(dt, body) ?? null,
      /** То же на крыше, где своей скорости у игрока нет. */
      roofCarry: (dt: number, forward: number, side: number) => parts?.footwork?.roofCarry(dt, forward, side) ?? null,
      /** Доля обычной скорости шага. */
      get pace(): number { return parts?.footwork?.pace ?? 1; },
      /** На сколько метров глаза ниже, чем у стоящего. */
      get lowered(): number { return parts?.footwork?.lowered ?? 0; },
      /** Можно ли прыгнуть прямо сейчас. */
      jump: (): boolean => parts?.footwork?.jump() ?? true,
    },

    police: {
      drawMap: (context: CanvasRenderingContext2D, scale: number, radius: number) => parts?.police?.drawMap(context, scale, radius),
      lights: (uniform: Vector4) => parts?.police?.lights(uniform),
      get wanted(): boolean { return (parts?.police?.state.level ?? 0) > 0; },
    },
  };
};
