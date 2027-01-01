import { clamp, mix } from '../shared/math.ts';
import { approach } from '../shared/smoothing.ts';
import { eyePlace } from './aim.ts';
import { REST } from './catalog.ts';
import { rotate } from './projection.ts';
import { heaviness } from './idle.ts';
import { stride } from './walk.ts';
import type { Player } from '../engine/page/player/placement.ts';
import type { AimView } from './aim.ts';
import type { Weapon } from './catalog.ts';
import type { Carried } from './lean.ts';
import type { Held } from './projection.ts';
import type { Recoil } from './recoil.ts';
import type { ReloadPose } from './reload/plan.ts';
import type { TriggerState } from './trigger.ts';

/** как оружие лежит в руках прямо сейчас; доли от 0 до 1, углы в радианах */
export interface HoldState {
  raise: number;
  slide: number;
  flash: number;
  flashTurn: number;
  /** сколько ещё уводить взгляд вверх и сколько из этого вернуть */
  rise: number;
  climb: number;
  tilt: number[];
  lift: number[];
  hand: number[];
  handTurn: number[];
  sway: number[];
  look: number[];
  position: number[];
  pace: number;
}

interface Holding {
  view: AimView;
  carried: Carried;
  recoil: Recoil;
  aim: number;
  carry: number;
  breadth: number;
  phase: number;
  speed: number;
  dt: number;
}

const RELOAD_LOOK = [-0.03, 0.03, 0.035];
const SWAY_LIMIT = 0.03;
const FLASH_GONE = 0.12;
/** На узком экране телефона оружие дальше от глаз, иначе закрывает улицу. */
const NARROW_BACK = 0.12;

const { hypot, min } = Math;

/** Как оружие держат: подъём, отдача ствола вверх, качание от поворотов, положение руки. */
export const createStance = (): HoldState => ({
  raise: 0, slide: 0, flash: 0, flashTurn: 0, rise: 0, climb: 0,
  tilt: REST, lift: REST, hand: REST, handTurn: REST,
  sway: [0, 0], look: [0, 0], position: [0, 0], pace: 0,
});

export const takeInHands = (stance: HoldState, weapon?: Weapon) =>
  Object.assign(stance, { raise: 0, flash: 0, rise: 0, climb: 0, tilt: REST, lift: REST, hand: weapon?.hand ?? REST, handTurn: REST });

export const poseOf = (weapon: Weapon, reload: TriggerState['reload']): ReloadPose =>
  reload ? reload.pose(reload.time) : { gun: { shift: REST, turn: REST }, hand: { shift: weapon.hand, turn: REST }, magazine: weapon.pump ? 'none' : 'fitted' };

export const followPose = (stance: HoldState, { gun, hand, slide = 0 }: ReloadPose, dt: number) => {
  stance.slide = Math.max(slide, stance.slide * Math.exp(-dt * 24));
  stance.tilt = mix(stance.tilt, gun.turn, approach(dt, 24));
  stance.lift = mix(stance.lift, gun.shift, approach(dt, 24));
  stance.hand = mix(stance.hand, hand.shift, approach(dt, 45));
  stance.handTurn = mix(stance.handTurn, hand.turn, approach(dt, 45));
  stance.flash = stance.flash > FLASH_GONE ? stance.flash * Math.exp(-dt * 38) : 0;
  stance.raise += (1 - stance.raise) * approach(dt, 9);
};

/** Уводит взгляд вверх после выстрелов и возвращает на 60 % назад. Отдаёт новый наклон взгляда. */
export const climbView = (stance: HoldState, pitch: number, dt: number) => {
  const rise = stance.rise * approach(dt, 45);
  const settle = stance.climb * approach(dt, 7);
  stance.rise -= rise;
  stance.climb += rise * 0.6 - settle;
  return clamp(pitch + rise - settle, -1.5, 1.5);
};

/** Качает оружие вслед за поворотом взгляда. Отдаёт скорость игрока, м/с. */
export const followPlayer = (stance: HoldState, { yaw, pitch, x, y }: Pick<Player, 'yaw' | 'pitch' | 'x' | 'y'>, dt: number) => {
  const look = [yaw, pitch];
  stance.sway = stance.sway.map((value: number, i: number) =>
    clamp(value * Math.exp(-dt * 9) + clamp(look[i] - stance.look[i], -0.2, 0.2) * 0.12, -SWAY_LIMIT, SWAY_LIMIT));
  const walked = min(1, hypot(x - stance.position[0], y - stance.position[1]));
  Object.assign(stance, { look, position: [x, y] });
  return walked / dt || 0;
};

/** Отдача крутит оружие вокруг кисти, при прицеливании вокруг прицела. */
const kick = ({ offset, turn: steady }: Held, recoil: Recoil, { sight, kick: aimedKick }: AimView, aim: number) => {
  const strength = 1 + (aimedKick - 1) * aim;
  const pivot = mix(recoil.pivot, sight, aim);
  const turn = recoil.turn().map((value: number, i: number) => value * strength + steady[i]);
  const [before, after] = [steady, turn].map((angles) => rotate(pivot, angles));
  return { turn, offset: recoil.shift().map((value: number, i: number) => offset[i] + value * strength + before[i] - after[i]) };
};

/** Место оружия в осях камеры: carried с учётом бега, у глаза при aim равном 1. */
export const holdWeapon = (stance: HoldState, { view, carried, recoil, aim, carry, breadth, phase, speed, dt }: Holding): Held => {
  const loose = 1 - aim * 0.8;
  const gait = stride(phase, stance.pace * clamp(1 - carry, 0, 1), heaviness(view.time));
  stance.pace = stance.pace * Math.exp(-dt * 8) + min(1, speed / 3) * approach(dt, 8);
  const hip = [carried.at[0] * (0.25 + 0.75 * breadth), carried.at[1], carried.at[2] - NARROW_BACK * (1 - breadth)];
  const place = mix(hip, eyePlace(view), aim);
  const offset = [
    place[0] + (gait.at[0] - stance.sway[0]) * loose,
    place[1] + (gait.at[1] - stance.sway[1]) * loose - (1 - stance.raise) * 0.25,
    place[2] + gait.at[2] * loose,
  ].map((value, i) => value + stance.lift[i]);
  const turn = [(stance.raise - 1) * 0.7, stance.sway[0] * 1.5 * loose, 0].map((value, i) => value + carried.turn[i] * (1 - aim) + gait.turn[i] * (1 - aim) + stance.tilt[i]);
  return kick({ offset, turn }, recoil, view, aim);
};

/** Руки заняты рюкзаком: оружие опущено. */
export const lowered = ({ offset, turn }: Held, share: number): Held => ({
  offset: [offset[0], offset[1] - 0.16 * share, offset[2]],
  turn: [turn[0] - 0.4 * share, turn[1], turn[2]],
});

/** Углы камеры с отдачей, бегом и наклоном при перезарядке. */
export const shakeView = (angles: number[], { tilt }: Pick<HoldState, 'tilt'>, recoilTurn: number[], jolt: number[], aim: number) =>
  angles.map((value: number, i: number) => value + jolt[i] + recoilTurn[i] * (1 - 0.35 * aim) + tilt[i] * RELOAD_LOOK[i]);
