import shellVertex from './shaders/shell.vert.wgsl';
import shellFragment from './shaders/shell.frag.wgsl';
import { prepareInstances, showInstances } from '../world/instances.ts';
import { buildCase } from './shells/case.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { EngineMesh } from '../engine/page/render/draw-batching.ts';
import type { DrawKit } from '../world/instances.ts';
import type { WeaponName } from './catalog.ts';

/** гильза в полёте или на земле */
interface Shell {
  name: WeaponName;
  at: number[];
  speed: number[];
  yaw: number;
  /** кувыркание и его скорость, поворот и его скорость */
  tumble: number;
  spin: number;
  turn: number;
  age: number;
  bounces: number;
  still: boolean;
}

const LIMIT = 120;
const KEEP = 45;
const SHRINK = 1;
const GRAVITY = 9.8;
const QUIET = 0.5;

const KINDS: Record<WeaponName, { radius: number; length: number; plastic: number }> = {
  pistol: { radius: 0.0055, length: 0.021, plastic: 0 },
  rifle: { radius: 0.0055, length: 0.045, plastic: 0 },
  shotgun: { radius: 0.0105, length: 0.066, plastic: 1 },
  beretta: { radius: 0.0058, length: 0.023, plastic: 0 },
  mp9: { radius: 0.005, length: 0.019, plastic: 0 },
  apc9: { radius: 0.005, length: 0.019, plastic: 0 },
  scar: { radius: 0.006, length: 0.051, plastic: 0 },
  aa12: { radius: 0.0105, length: 0.066, plastic: 1 },
  mrad: { radius: 0.0074, length: 0.07, plastic: 0 },
  barrett: { radius: 0.0102, length: 0.099, plastic: 0 },
  ak12: { radius: 0.005, length: 0.039, plastic: 0 },
  akm: { radius: 0.0057, length: 0.0387, plastic: 0 },
  vityaz: { radius: 0.005, length: 0.019, plastic: 0 },
  pp2000: { radius: 0.005, length: 0.019, plastic: 0 },
  saiga: { radius: 0.0105, length: 0.066, plastic: 1 },
  svch: { radius: 0.0062, length: 0.054, plastic: 0 },
};

const createLayer = (kit: DrawKit) => {
  const geometry = new kit.Geometry();
  for (const [name, data] of Object.entries(buildCase()))
    geometry.setAttribute(name, new kit.Attribute(new Float32Array(data), name === 'base' ? 1 : 3));
  prepareInstances(geometry, LIMIT, kit);
  return kit.add(geometry, shellVertex, shellFragment, {}, '', { side: 2, noShadow: true, refl: false });
};

const toInstance = ({ name, at, yaw, tumble, age }: Shell) => {
  const { radius, length, plastic } = KINDS[name];
  const size = Math.min(1, Math.max(0, (KEEP + SHRINK - age) / SHRINK));
  return [[...at, yaw], [tumble, radius * size, length * size, plastic]];
};

const settle = (shell: Shell) => Object.assign(shell, { still: true, tumble: Math.round(shell.tumble / Math.PI) * Math.PI });

const bounce = (shell: Shell, impact: number) => {
  const [vx, , vz] = shell.speed;
  shell.speed = [vx * 0.55 + (Math.random() - 0.5) * 0.5, impact * (0.28 + Math.random() * 0.16), vz * 0.55 + (Math.random() - 0.5) * 0.5];
  shell.spin *= -0.6;
  shell.turn = (Math.random() - 0.5) * 14;
};

const fly = (shell: Shell, dt: number) => {
  shell.speed[1] -= GRAVITY * dt;
  shell.at = shell.at.map((value: number, i: number) => value + shell.speed[i] * dt);
  shell.tumble += shell.spin * dt;
  shell.yaw += shell.turn * dt;
};

export const createShells = (game: Pick<Game, 'water' | 'ground' | 'waterLevel' | 'player'>, { onLand }: { onLand: (name: WeaponName, loudness: number) => void }) => {
  const shells: Shell[] = [];
  let layer: EngineMesh | null = null;

  const land = (shell: Shell, floor: number) => {
    const [x, , z] = shell.at;
    const impact = -shell.speed[1];
    shell.at[1] = floor;
    if (game.water(x, -z) && floor < 0) {
      shell.age = Infinity;
      return;
    }
    if (shell.bounces === 0) onLand(shell.name, (0.75 + Math.random() * 0.35) / (1 + Math.hypot(x - game.player.x, -z - game.player.y) / 6));
    shell.bounces++;
    if (impact < QUIET) settle(shell);
    else bounce(shell, impact);
  };

  const move = (shell: Shell, dt: number) => {
    shell.age += dt;
    if (shell.still) return;
    fly(shell, dt);
    const [x, y, z] = shell.at;
    const floor = (game.ground(x, -z, y + 1) ?? game.waterLevel) + KINDS[shell.name].radius;
    if (y <= floor && shell.speed[1] < 0) land(shell, floor);
  };

  return {
    add(name: WeaponName, { at, speed, yaw }: { at: number[]; speed: number[]; yaw: number }) {
      shells.push({ name, at, speed, yaw: -yaw, tumble: 0, spin: (Math.random() < 0.5 ? -1 : 1) * (14 + Math.random() * 16), turn: (Math.random() - 0.5) * 16, age: 0, bounces: 0, still: false });
      if (shells.length > LIMIT) shells.shift();
    },
    step(dt: number) {
      for (let i = shells.length - 1; i >= 0; i--) {
        move(shells[i], dt);
        if (shells[i].age > KEEP + SHRINK) shells.splice(i, 1);
      }
    },
    draw(kit: DrawKit) {
      layer ??= createLayer(kit);
      showInstances(layer, shells.map(toInstance));
    },
  };
};
