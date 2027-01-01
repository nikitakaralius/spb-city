import exhaust from './plume.frag.wgsl';
import { createShape, outline, paint } from '../battle/air/shape.ts';
import { prepareInstances, showInstances } from '../world/instances.ts';
import { withDefines } from '../engine/shared/shader-text.ts';
import vertex from '../battle/air/shaders/plane.vert.wgsl';
import fragment from '../battle/air/shaders/plane.frag.wgsl';
import type { DrawKit } from '../world/instances.ts';

export interface JetPose {
  x: number;
  y: number;
  height: number;
  yaw: number;
  pitch: number;
  bank: number;
  boost: boolean;
}

const coat = (color: string, kind = 0) => [...paint(color), kind];
const shell = coat('#8597a7'),
  dark = coat('#283847'),
  silver = coat('#c5d3da'),
  stripe = coat('#ef5221');
const fire = coat('#ff6426', 4),
  blue = coat('#599bff', 4);

// Сечения идут от носа к соплу. Вперёд по локальной оси -Z.
export function jetShape() {
  const model = createShape();
  const hull = (rows: number[][], colors: number[][]) =>
    model.surface(
      rows.map(([at, y, width, height]) => outline({ at, y, width, height }, 24).reverse()),
      (i, j) => colors[i] ?? (j > 12 ? silver : shell),
      { closed: true },
    );
  hull(
    [
      [8, 0, 0.015, 0.015],
      [5.5, 0, 0.52, 0.51],
      [3, 0, 0.82, 0.83],
      [1, 0, 1.12, 0.94],
      [-2, 0, 1.15, 0.91],
      [-5, 0, 0.9, 0.85],
      [-6, 0, 0.78, 0.78],
      [-6.8, 0, 0.7, 0.7],
    ],
    [dark, dark, shell, shell, shell, shell, dark, dark],
  );
  hull(
    [
      [4.8, 0.51, 0.04, 0.04],
      [3.6, 0.7, 0.54, 0.54],
      [2.6, 0.76, 0.61, 0.65],
      [1.3, 0.8, 0.48, 0.45],
      [0.4, 0.82, 0.1, 0.1],
    ],
    Array(5).fill(coat('#214560', 2)),
  );
  hull(
    [
      [2.2, -0.58, 0.64, 0.42],
      [1.9, -0.58, 0.79, 0.54],
      [-1, -0.35, 0.85, 0.6],
      [-3, -0.15, 0.48, 0.4],
    ],
    [dark, silver, shell, shell],
  );
  model.box([0, -0.66, -2.2], [1.12, 0.48, 0.1], dark);
  const plate = model.face;
  for (const side of [-1, 1]) {
    const wing = (points: number[][], color: number[]) =>
      plate(
        points.map(([x, z, y = 0]) => [side * x, y, z]),
        color,
      );
    wing(
      [
        [0.65, -3],
        [1.6, -0.9],
        [5.5, 2.6],
        [5.5, 3.6],
        [0.7, 3.2],
      ],
      shell,
    );
    wing(
      [
        [1, -1.65, 0.02],
        [5.5, 2.58, 0.02],
        [5.5, 2.94, 0.02],
        [1, -1.1, 0.02],
      ],
      dark,
    );
    wing(
      [
        [4.8, 2, 0.04],
        [5.4, 2.56, 0.04],
        [5.4, 3.6, 0.04],
        [4.8, 3.55, 0.04],
      ],
      stripe,
    );
    wing(
      [
        [0.55, 3.8],
        [3.3, 5.65],
        [3.25, 6.6],
        [0.5, 6],
      ],
      silver,
    );
    model.tube([side * 5.5, 0, 1.75], [side * 5.5, 0, 3.85], 0.095, dark);
    model.box([side * 5.5, 0.07, 3.5], [0.14, 0.12, 0.26], coat(side < 0 ? '#ff2614' : '#1aff8b', 4));
    model.tube([side * 2.45, -0.2, -0.5], [side * 2.45, -0.2, 3.6], 0.15, silver, 10, 0.12);
    model.tube([side * 2.45, -0.2, -0.5], [side * 2.45, -0.2, -1.25], 0.15, dark, 10, 0.01);
  }
  // У киля есть толщина, иначе в погоне он исчезает при виде сзади.
  model.face(
    [
      [-0.18, 0.45, 5.85],
      [0.18, 0.45, 5.85],
      [0.06, 3.75, 6],
      [-0.06, 3.75, 6],
    ],
    dark,
  );
  for (const s of [-1, 1]) {
    plate(
      [
        [s * 0.18, 0.45, 1.8],
        [s * 0.06, 3.7, 5],
        [s * 0.06, 3.7, 6],
        [s * 0.18, 0.45, 5.85],
      ],
      dark,
    );
    model.tube([s * 0.75, 0.5, 3.2], [s * 0.48, 0.55, 5.65], 0.11, silver, 10, 0.08);
    model.tube([s * 1.85, -0.18, 1.55], [s * 1.85, -0.18, 3.46], 0.22, dark, 12, 0.15);
  }
  model.box([0, 3.84, 5.63], [0.15, 0.25, 0.8], stripe);

  model.tube([0, 0, 6.78], [0, 0, 6.91], 0.66, dark, 24);
  model.tube([0, 0, 6.92], [0, 0, 7.25], 0.54, fire, 20, 0.42);
  return model.data;
}

const make = (kit: DrawKit, plume: boolean) => {
  const flame = createShape();
  if (plume) {
    flame.tube([0, 0, 7], [0, 0, 10.8], 0.54, blue, 16, 0.01);
    flame.tube([0, 0, 7], [0, 0, 9], 0.62, fire, 16, 0.04);
  }
  const { position, normal, look, index } = plume ? flame.data : jetShape();
  const geo = new kit.Geometry();
  for (const [name, values, size] of [
    ['position', position, 3],
    ['normal', normal, 3],
    ['aLook', look, 4],
  ] as const)
    geo.setAttribute(name, new kit.Attribute(new Float32Array(values), size));
  geo.setIndex(new kit.Attribute(new Uint16Array(index), 1));
  prepareInstances(geo, 64, kit);
  return kit.add(geo, withDefines(vertex, { BLADE_KIND_FROM: 2.5, BLADE_KIND_TO: 3.5 }), plume ? exhaust : fragment, {}, '', {
    noShadow: true,
    refl: false,
    transparent: plume,
    depthWrite: !plume,
  });
};

export function jetLayer() {
  let body: ReturnType<typeof make> | undefined, flame: typeof body;
  return (kit: DrawKit, poses: JetPose[]) => {
    if (!poses.length && !body) return;
    body ??= make(kit, false);
    flame ??= make(kit, true);
    const instance = (p: JetPose) => [
      [p.x, p.height, -p.y, p.yaw],
      [1, p.bank, p.pitch, 0],
    ];
    showInstances(body, poses.slice(0, 64).map(instance));
    showInstances(
      flame,
      poses
        .filter((p) => p.boost)
        .slice(0, 64)
        .map(instance),
    );
  };
}
