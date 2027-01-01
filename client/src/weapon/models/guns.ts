import { add } from '../../shared/vectors.ts';
import { arm, SKIN, supportHand } from './hands.ts';
import { createMesh } from './mesh.ts';
import { RACKS } from '../modules/catalog.ts';
import { MOUNTS } from '../modules/mounts.ts';
import { buildModules } from './modules.ts';
import { unpack } from './unpack.ts';
import type { WeaponName } from '../catalog.ts';
import type { AddBar } from './mesh.ts';
import type { GunModel, MeshParts } from './unpack.ts';

type AddHand = (bar: AddBar) => void;

const assemble = (model: GunModel, addRightHand: AddHand, addLeftHand: AddHand): MeshParts => {
  const { frame, slide, magazine } = unpack(model);
  const [body, hand] = [createMesh(), createMesh()];
  addRightHand(body.bar);
  addLeftHand(hand.bar);
  return { frame: [...frame, ...body.data], slide, magazine, hand: hand.data };
};

/** Правая рука отдельной деталью: она отпускает рукоять, чтобы передёрнуть затвор. */
const assembleBoltAction = (model: GunModel, addRightHand: AddHand, addLeftHand: AddHand): MeshParts => {
  const { data, bar } = createMesh();
  addRightHand(bar);
  return { ...assemble(model, () => {}, addLeftHand), right: data };
};

/** Под этой планкой нарисована открытая рука. */
const OPEN_HAND_GRIP = [0, -0.004, -0.17];

/** Левая рука держит цевьё снизу: рукояти под ним нет. */
const rifleOpenHand = (bar: AddBar) => {
  supportHand(bar, [0, -0.004, -0.165], 0.041);
  arm(bar, { hand: [-0.012, -0.022, -0.14], elbow: [-0.19, -0.29, 0.2] });
};

const shifted = (addHand: AddHand, shift: number[]): AddHand => (bar) => addHand(({ at, ...shape }) => bar({ at: add(at, shift), ...shape }));

/** Рука держит цевьё там, где висела бы рукоять. */
const openHandOf = (name: WeaponName) => {
  const { data, bar } = createMesh();
  shifted(rifleOpenHand, MOUNTS[name].grip!.map((value, i) => value - OPEN_HAND_GRIP[i]))(bar);
  return data;
};

const usesOpenHand = (name: WeaponName) => Object.values(RACKS[name]).some(({ options }) => options.some(({ hand }) => hand === 'openHand'));

const pistolRightHand = (bar: AddBar) => {
  bar({ at: [0.004, -0.045, 0.045], size: [0.044, 0.066, 0.056], bevel: 0.3, pitch: -0.3, color: SKIN });
  for (let i = 0; i < 3; i++)
    bar({ at: [-0.01, -0.024 - i * 0.019, 0.012 + i * 0.006], size: [0.044, 0.017, 0.022], bevel: 0.35, color: SKIN });
  bar({ at: [0.019, -0.003, -0.002], size: [0.013, 0.015, 0.07], bevel: 0.35, color: SKIN });
  arm(bar, { hand: [0.008, -0.056, 0.065], elbow: [0.09, -0.22, 0.39] });
};

const pistolLeftHand = (bar: AddBar) => {
  supportHand(bar, [-0.004, -0.1, 0.06], 0.046);
  arm(bar, { hand: [-0.012, -0.117, 0.075], elbow: [-0.16, -0.35, 0.33] });
};

const rifleRightHand = (bar: AddBar) => {
  bar({ at: [0.004, -0.075, 0.105], size: [0.05, 0.075, 0.06], bevel: 0.3, pitch: -0.3, color: SKIN });
  bar({ at: [0.024, -0.036, 0.055], size: [0.014, 0.016, 0.08], bevel: 0.35, color: SKIN });
  arm(bar, { hand: [0.01, -0.085, 0.12], elbow: [0.12, -0.25, 0.42] });
};

const rifleLeftHand = (bar: AddBar) => {
  for (let i = 0; i < 3; i++) bar({ at: [0.001, -0.02 - i * 0.019, -0.172], size: [0.044, 0.017, 0.05], bevel: 0.35, color: SKIN });
  bar({ at: [-0.021, -0.014, -0.155], size: [0.018, 0.045, 0.03], bevel: 0.35, pitch: 0.3, color: SKIN });
  arm(bar, { hand: [-0.012, -0.045, -0.145], elbow: [-0.19, -0.3, 0.2] });
};

const shotgunRightHand = (bar: AddBar) => {
  bar({ at: [0.004, -0.02, 0.235], size: [0.052, 0.066, 0.07], bevel: 0.3, pitch: 0.45, color: SKIN });
  bar({ at: [0.025, -0.012, 0.165], size: [0.014, 0.016, 0.085], bevel: 0.35, color: SKIN });
  arm(bar, { hand: [0.01, -0.035, 0.26], elbow: [0.12, -0.22, 0.52] });
};

const shotgunLeftHand = (bar: AddBar) => {
  supportHand(bar, [0, -0.022, -0.17], 0.052);
  arm(bar, { hand: [-0.016, -0.04, -0.145], elbow: [-0.2, -0.29, 0.2] });
};

const HELD: Record<WeaponName, (model: GunModel) => MeshParts> = {
  pistol: (model) => assemble(model, pistolRightHand, pistolLeftHand),
  rifle: (model) => assemble(model, shifted(rifleRightHand, [0, -0.02, 0.045]), shifted(rifleLeftHand, [0, -0.024, 0])),
  shotgun: (model) => assemble(model, shotgunRightHand, shotgunLeftHand),
  beretta: (model) => assemble(model, shifted(pistolRightHand, [0, -0.008, 0]), shifted(pistolLeftHand, [0, -0.012, 0])),
  mp9: (model) => assemble(model, shifted(rifleRightHand, [0, 0.022, -0.08]), shifted(rifleLeftHand, [0, -0.005, 0.07])),
  apc9: (model) => assemble(model, shifted(rifleRightHand, [0, 0, -0.01]), shifted(rifleLeftHand, [0, -0.003, 0.05])),
  scar: (model) => assemble(model, shifted(rifleRightHand, [0, -0.015, 0.03]), shifted(rifleLeftHand, [0, -0.012, 0])),
  aa12: (model) => assemble(model, shifted(rifleRightHand, [0, -0.02, 0.07]), shifted(rifleLeftHand, [0, -0.02, 0])),
  mrad: (model) => assembleBoltAction(model, shifted(rifleRightHand, [0, -0.01, 0.06]), shifted(shotgunLeftHand, [0, 0.011, 0.07])),
  barrett: (model) => assemble(model, shifted(rifleRightHand, [0, -0.015, 0.165]), shifted(shotgunLeftHand, [0, 0.011, 0.07])),
  ak12: (model) => assemble(model, shifted(rifleRightHand, [0, -0.012, 0.045]), shifted(rifleLeftHand, [0, -0.0225, 0.013])),
  akm: (model) => assemble(model, shifted(rifleRightHand, [0, 0.003, 0.056]), shifted(rifleLeftHand, [0, -0.01, 0.013])),
  vityaz: (model) => assemble(model, shifted(rifleRightHand, [0, 0.01, 0.005]), shifted(rifleLeftHand, [0, -0.012, 0.052])),
  pp2000: (model) => assemble(model, shifted(rifleRightHand, [0, 0.022, -0.087]), shifted(rifleLeftHand, [0, 0.004, 0.06])),
  saiga: (model) => assemble(model, shifted(rifleRightHand, [0, 0.018, 0.038]), shifted(rifleLeftHand, [0, 0.0095, -0.01])),
  svch: (model) => assemble(model, shifted(rifleRightHand, [0, 0.008, 0.067]), shifted(shotgunLeftHand, [0, 0.011, 0.005])),
};

/** Оружие в руках со всеми сменными модулями. shared: модели модулей, общие для всего оружия. */
export const buildGun = (name: WeaponName, model: GunModel, shared?: GunModel): MeshParts => {
  const built = HELD[name](model);
  return { ...built, ...buildModules(name, model, shared, built.magazine), ...(usesOpenHand(name) && { openHand: openHandOf(name) }) };
};
