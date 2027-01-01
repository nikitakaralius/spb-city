import bloodPoolVertex from './shaders/blood-pool.vert.wgsl';
import bloodPoolFragment from './shaders/blood-pool.frag.wgsl';
import { prepareInstances, showInstances } from './instances.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { EngineMesh } from '../engine/page/render/draw-batching.ts';
import type { MaterialOptions } from '../engine/page/render/materials.ts';
import type { DrawKit } from './instances.ts';

export type Pools = ReturnType<typeof createPools>;

interface Spot {
  x: number;
  y: number;
  z: number;
  size: number;
  /** за сколько секунд растекается */
  grow: number;
  /** у пятна на стене: куда смотрит стена, x и z */
  normal?: number[] | null;
}

/** новое пятно, delay: через сколько секунд появится */
export interface Spill extends Spot {
  delay: number;
}

interface Pool extends Spot {
  seed: number;
  since: number;
}

const LIMIT = 240;
const KEEP = 100;
const FADE = 10;

const AFTER_WALLS = 3.95e6;
const CUSTOM_BLENDING: MaterialOptions = { blending: 5, blendSrc: 204, blendDst: 205 };

const createMesh = (kit: DrawKit, options: MaterialOptions) => {
  const geometry = new kit.Geometry();
  geometry.setAttribute('position', new kit.Attribute(new Float32Array([-1, -1, 1, -1, 1, 1, -1, 1]), 2));
  geometry.setIndex([0, 2, 1, 0, 3, 2]);
  prepareInstances(geometry, LIMIT, kit);
  return kit.add(geometry, bloodPoolVertex, bloodPoolFragment, {}, '', { depthWrite: false, noShadow: true, refl: false, ...options });
};

const createLayers = (kit: DrawKit) => {
  const floor = createMesh(kit, { transparent: true, renderOrder: 3 });
  const wall = createMesh(kit, CUSTOM_BLENDING);
  wall.userData.sortRank = AFTER_WALLS;
  return { floor, wall };
};

const toInstance = ({ x, y, z, size, seed, since, grow, normal }: Pool, i: number, time: number) => {
  const age = Math.max(0, time - since);
  const grown = age && 1 - (1 - Math.min(1, age / grow)) ** 2;
  const lift = 0.012 + i * 0.00006;
  const [nx, nz] = normal ?? [0, 0];
  const alpha = Math.min(1, (KEEP + FADE - age) / FADE) * 0.99;
  return [
    [x + nx * lift, y + (normal ? 0 : lift), z + nz * lift, age && size * (normal ? 1 : 0.15 + 0.85 * grown)],
    [seed, alpha + (normal ? Math.floor(grown * 100) : 0), nx, nz],
  ];
};

/** Пятна на земле и на стенах. У пятна на стене есть normal. */
export const createPools = (game: Game) => {
  const pools: Pool[] = [];
  const now = () => game.sharedUniforms.uTime.value;
  let layers: ReturnType<typeof createLayers> | null = null;

  const removeOld = (time: number) => {
    for (let i = pools.length - 1; i >= 0; i--) {
      const age = time - pools[i].since;
      if (age < -5 || age > KEEP + FADE) pools.splice(i, 1);
    }
  };

  return {
    add({ delay, ...pool }: Spill) {
      if (pools.length === LIMIT) pools.shift();
      pools.push({ ...pool, since: now() + delay, seed: Math.random() * 6.28 });
    },
    draw(kit: DrawKit) {
      const time = now();
      removeOld(time);
      layers ??= createLayers(kit);
      const show = (mesh: EngineMesh, spots: Pool[]) => showInstances(mesh, spots.map((pool, i: number) => toInstance(pool, i, time)));
      show(layers.floor, pools.filter(({ normal }) => !normal));
      show(layers.wall, pools.filter(({ normal }) => normal));
    },
  };
};
