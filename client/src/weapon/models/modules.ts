import { add } from '../../shared/vectors.ts';
import { clamp } from '../../shared/math.ts';
import { RACKS } from '../modules/catalog.ts';
import { MOUNTS } from '../modules/mounts.ts';
import { SIGHTS } from '../modules/sights.ts';
import { createMesh } from './mesh.ts';
import { unpack, unpackModules } from './unpack.ts';
import type { WeaponName } from '../catalog.ts';
import type { Mount, Stretch } from '../modules/mounts.ts';
import type { Bar } from './mesh.ts';
import type { GunModel, MeshParts } from './unpack.ts';

const VERTEX = 9;
const GRAPHITE = [0.06, 0.063, 0.07];
const STEEL = [0.2, 0.21, 0.23];
const PORT = [0.008, 0.008, 0.009];
const SHELL = [0.65, 0.03, 0.02];
const BRASS = [0.75, 0.45, 0.1];

/** Собирает деталь из брусков: места и размеры считаются от точки at, girth раздувает всё сразу. */
const build = (at: number[], girth: number, bars: Bar[]) => {
  const { bar, data } = createMesh();
  for (const { at: place, size, ...shape } of bars) bar({ ...shape, at: add(at, place.map((value) => value * girth)), size: size.map((value) => value * girth) });
  return data;
};

/** Дульный тормоз с прорезями по бокам, надет на ствол. */
const compensator = ({ bore, girth }: Mount) => build(bore, girth, [
  { at: [0, 0, 0.003], size: [0.027, 0.027, 0.016], bevel: 0.3, color: STEEL },
  { at: [0, 0, -0.035], size: [0.031, 0.031, 0.062], bevel: 0.24, color: GRAPHITE },
  ...[-0.018, -0.034, -0.05].flatMap((z) => [
    { at: [0, 0, z], size: [0.0318, 0.013, 0.008], bevel: 0.2, color: PORT },
    { at: [0, 0.004, z], size: [0.011, 0.0244, 0.008], bevel: 0.2, color: PORT },
  ]),
  { at: [0, 0, -0.0662], size: [0.013, 0.013, 0.001], bevel: 0.3, color: PORT },
]);

/** Сужение для дроби: длинное гладкое кольцо с рифлёным краем. */
const choke = ({ bore, girth }: Mount) => build(bore, girth, [
  { at: [0, 0, -0.035], size: [0.028, 0.028, 0.074], bevel: 0.29, color: GRAPHITE },
  ...[-0.052, -0.06, -0.068].map((z) => ({ at: [0, 0, z], size: [0.031, 0.031, 0.004], bevel: 0.29, color: STEEL })),
  { at: [0, 0, -0.0725], size: [0.018, 0.018, 0.001], bevel: 0.29, color: PORT },
]);

/** Сошки сложены вперёд вдоль ствола. */
const bipod = ({ grip, girth }: Mount) => build(grip!, girth, [
  { at: [0, -0.007, 0], size: [0.034, 0.016, 0.034], bevel: 0.2, color: GRAPHITE },
  ...[-1, 1].flatMap((side) => [
    { at: [side * 0.015, -0.014, -0.055], size: [0.01, 0.01, 0.1], bevel: 0.25, color: GRAPHITE },
    { at: [side * 0.015, -0.014, -0.128], size: [0.007, 0.007, 0.06], bevel: 0.25, color: STEEL },
    { at: [side * 0.015, -0.016, -0.16], size: [0.013, 0.016, 0.012], bevel: 0.3, color: PORT },
  ]),
]);

/** Трубка магазина длиннее ствола, с хомутом к нему. */
const longTube = ({ tube }: Mount) => build([0, 0, tube!], 1, [
  { at: [0, 0, -0.02], size: [0.029, 0.029, 0.075], bevel: 0.29, color: GRAPHITE },
  { at: [0, 0, -0.06], size: [0.032, 0.032, 0.01], bevel: 0.29, color: STEEL },
  { at: [0, 0.014, 0.002], size: [0.018, 0.02, 0.014], bevel: 0.2, color: STEEL },
]);

/** Мушка на конце голого ствола дробовика. */
const bead = () => build([0, 0.0463, -0.45], 1, [{ at: [0, 0, 0], size: [0.006, 0.0095, 0.008], bevel: 0.25, color: STEEL }]);

/** Патроны в держателе на левом боку ружья. */
const carrier = () => build([-0.0195, 0.012, 0.1], 1, [
  { at: [0, 0.002, 0], size: [0.004, 0.034, 0.112], bevel: 0.1, color: GRAPHITE },
  ...[-2, -1, 0, 1, 2].flatMap((i) => [
    { at: [-0.0095, 0.008, i * 0.0215], size: [0.0165, 0.044, 0.0165], bevel: 0.29, color: SHELL },
    { at: [-0.0095, -0.018, i * 0.0215], size: [0.0175, 0.01, 0.0175], bevel: 0.29, color: BRASS },
  ]),
]);

/** Коробчатый магазин вместо барабана. */
const box = () => build([0, -0.075, 0.021], 1, [
  { at: [0, 0, 0], size: [0.03, 0.14, 0.078], bevel: 0.12, color: GRAPHITE },
  { at: [0, -0.072, 0], size: [0.036, 0.012, 0.086], bevel: 0.2, color: PORT },
  ...[-0.02, 0.0, 0.02].map((z) => ({ at: [0, -0.02, z], size: [0.033, 0.075, 0.006], bevel: 0.2, color: PORT })),
]);

/** Тянет магазин за дно: чем ниже точка, тем дальше она уходит. */
const stretch = (magazine: number[], { from, by, wide = 1 }: Stretch) => {
  const data = [...magazine];
  const bottom = data.reduce((low, value, i) => (i % VERTEX === 1 ? Math.min(low, value) : low), 0);
  for (let i = 0; i < data.length; i += VERTEX) {
    const share = clamp((from - data[i + 1]) / (from - bottom), 0, 1);
    data[i] *= 1 + (wide - 1) * share;
    by.forEach((value, axis) => (data[i + axis] += value * share));
  }
  return data;
};

const moved = (mesh: number[] = [], to: number[], girth = 1) => mesh.map((value, i) => (i % VERTEX < 3 ? value * girth + to[i % VERTEX] : value));

/** Лазер висит под планкой вверх ногами. */
const upsideDown = (mesh: number[] = []) => mesh.map((value, i) => ([0, 1, 3, 4].includes(i % VERTEX) ? -value : value));

type Build = (mount: Mount, shared: MeshParts, magazine: number[]) => number[];

const BUILDS: Record<string, Build> = {
  ...Object.fromEntries(Object.entries(SIGHTS).map(([kind, { back }]): [string, Build] => [kind, ({ rail }, shared) => moved(shared[kind], add(rail, [0, 0, back]))])),
  suppressor: ({ bore, girth }, shared) => moved(shared.suppressor, bore, girth),
  vertical: ({ grip }, shared) => moved(shared.vertical, grip!),
  angled: ({ grip, angled }, shared) => moved(shared.angled, angled ?? grip!),
  pointer: ({ laser }, shared) => moved(upsideDown(shared.pointer), laser!),
  compensator, choke, bipod, longTube, carrier, bead,
  longMagazine: ({ long }, _, magazine) => (long ? stretch(magazine, long) : magazine),
  shortMagazine: ({ short }, _, magazine) => (short ? stretch(magazine, short) : box()),
};

const partsOf = (name: WeaponName) => Object.values(RACKS[name]).flatMap(({ options }) => options).map(({ part }) => part).filter((part) => part && part in BUILDS) as string[];

/** Первые два цвета общих модулей у каждого оружия свои. */
const painted = ({ palette, ...shared }: GunModel, { paint }: Mount): GunModel => ({ ...shared, palette: [...paint, ...palette.slice(paint.length)] });

/** Сменные модули оружия отдельными деталями. shared: общие для всех модели прицелов, рукоятей и глушителя. */
export const buildModules = (name: WeaponName, model: GunModel, shared: GunModel | undefined, magazine: number[], wanted = partsOf(name)): MeshParts => {
  const mount = MOUNTS[name];
  const parts = shared ? unpack(painted(shared, mount)) : {};
  return { ...unpackModules(model), ...Object.fromEntries(wanted.filter((part) => part in BUILDS && !model.modules?.[part]).map((part) => [part, BUILDS[part](mount, parts, magazine)])) };
};

/** Глушитель, прицел и рукоять в ряд: их кладут на ящик с модулем. */
export const someModules = (shared: GunModel | undefined) => {
  if (!shared) return [];
  const { suppressor, holographic, vertical } = unpack(painted(shared, MOUNTS.rifle));
  return [...moved(suppressor, [0, 0, -0.02]), ...moved(holographic, [0, -0.02, 0.05]), ...moved(vertical, [0, 0.03, 0.14])];
};
