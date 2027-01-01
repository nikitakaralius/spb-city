import { toClip } from '../shared/clip.ts';
import { clamp } from '../shared/math.ts';
import { add } from '../shared/vectors.ts';
import { reticleAt } from './aim.ts';
import { WEAPONS } from './catalog.ts';
import { lightFor, smokeColor } from './light.ts';
import { placeFallenMagazine, placeFreeHand, placeParts } from './parts.ts';
import { forwardOf, lensFor, pointOn } from './projection.ts';
import { flashQuads, lensQuad, reticleQuad, tracerQuads } from './quads.ts';
import { puffQuads, wispQuads } from './smoke.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { AimView } from './aim.ts';
import type { Weapon, WeaponName } from './catalog.ts';
import type { Carried } from './lean.ts';
import type { GunLight } from './light.ts';
import type { WeaponModels } from './models.ts';
import type { FallenMagazine, PartPlace } from './parts.ts';
import type { HoldState } from './pose.ts';
import type { Held } from './projection.ts';
import type { Tracer } from './quads.ts';
import type { MagazinePlace } from './reload/plan.ts';
import type { BufferGeometry } from 'three';
import type { GunRenderer } from './renderer.ts';
import type { SmokeState } from './smoke/simulation.ts';
import type { TriggerState } from './trigger.ts';

/** детали модулей: какая стоит в шахте магазина, какой нарисована левая рука и остальные */
interface FittedParts {
  magazine: string;
  hand: string;
  parts: string[];
  /** из них те, что ездят с затвором */
  riders: string[];
  /** сдвиг деталей и левой руки вдоль ствола */
  moved: Record<string, number>;
  handBack: number;
}

interface Frame {
  state: TriggerState & { tracers: Tracer[] };
  weapon: Weapon;
  modules: FittedParts;
  stance: HoldState;
  held: Held;
  view: AimView;
  magazine: MagazinePlace;
  /** левая рука отпустила оружие и машет: насколько */
  freeHand: { place: Carried; share: number };
  aim: number;
  smoke: SmokeState;
  fallen: FallenMagazine[];
}

const LENS_OPENS = [0.5, 0.85];

/** Сетки оружия уходят на видеокарту, когда его впервые берут в руки. */
const createMeshes = (renderer: GunRenderer, models: WeaponModels) => {
  const uploaded: Partial<Record<WeaponName, Record<string, BufferGeometry>>> = {};
  return (name: WeaponName) => (uploaded[name] ??= Object.fromEntries(Object.entries(models[name]()).map(([part, data]) => [part, renderer.upload(data)])));
};

/** Рисует один кадр оружия снизу вверх: следы пуль, дым, оружие, рука, метка прицела, падающие магазины, вспышка. */
export const createPicture = (game: Pick<Game, 'camera' | 'sharedUniforms' | 'getConditions'>, renderer: GunRenderer, models: WeaponModels) => {
  const meshes = createMeshes(renderer, models);
  const project = (point: number[]) => toClip(game.camera, point);

  const drawSmoke = ({ puffs, wisps }: SmokeState, light: GunLight, aspect: number) => {
    const view = { toClip: project, zoom: game.camera.projectionMatrix.elements[5], aspect };
    const color = smokeColor(light);
    renderer.drawSmoke(puffQuads(puffs, view, color), true);
    renderer.drawSmoke(wispQuads(wisps, view, color), false);
  };

  const drawReticle = (view: AimView, held: Held, aim: number, lens: number[]) => {
    const at = view.reticle && reticleAt(view, pointOn(held, view.sight), forwardOf(held), aim);
    renderer.drawReticle(at ? reticleQuad(at, view.reticle!, lens) : []);
  };

  /** Окуляр прозрачен: сквозь него виден город, приближенный камерой. */
  const drawLens = (view: AimView, held: Held, aim: number, lens: number[]) => {
    const [from, to] = LENS_OPENS;
    const open = clamp((aim - from) / (to - from), 0, 1);
    const center = pointOn(held, view.sight);
    const at = open > 0 && reticleAt(view, center, forwardOf(held), aim);
    renderer.drawLens(at ? lensQuad(center, { ...view.lens!, mark: [at[0] - center[0], at[1] - center[1]], open }, lens) : []);
  };

  const drawFlash = (weapon: Weapon, held: Held, { flash, flashTurn }: HoldState, aim: number, lens: number[]) => {
    const size = weapon.flash * (1 - 0.45 * aim) * (0.75 + Math.random() * 0.5);
    renderer.drawGlow(flashQuads({ center: pointOn(held, weapon.muzzle), size, turn: flashTurn, strength: flash }, lens), aim > 0.5);
  };

  /** Деталь магазина зависит от модуля, а сдвигают её одинаково. */
  const fitModules = ({ magazine: placed, ...gun }: Record<string, PartPlace | null>, { magazine, parts: fitted, riders, moved }: FittedParts): Record<string, PartPlace | null> =>
    ({ ...gun, ...Object.fromEntries(fitted.map((part) => [part, riders.includes(part) ? gun.slide : { shift: [0, 0, moved[part] ?? 0] }])), [magazine]: placed });

  /** Рука нарисована у обычного цевья, а держит короткое. */
  const handBack = ({ shift = [0, 0, 0], turn, pivot }: PartPlace, by: number): PartPlace => ({ shift: add(shift, [0, 0, by]), turn, pivot: pivot && add(pivot, [0, 0, -by]) });

  /** modules: что навешано на оружие: magazine, деталь в шахте, hand, левая рука, и parts, остальные детали. */
  return ({ state, weapon, modules, stance, held, view, magazine, freeHand, aim, smoke, fallen }: Frame) => {
    const lens = lensFor({ width: innerWidth, height: innerHeight });
    const aspect = innerWidth / innerHeight;
    const scene = { lens, light: lightFor(game.camera, game.sharedUniforms.uSun.value, game.getConditions), flash: stance.flash * 3 };
    const drawParts = (name: WeaponName, placed: Held & { parts: Record<string, PartPlace | null> }) => renderer.drawParts(meshes(name), { ...placed, ...scene });

    renderer.clear();
    renderer.drawGlow(state.tracers.flatMap((tracer) => tracerQuads(tracer, project, aspect)));
    drawSmoke(smoke, scene.light, aspect);
    const { gun, hand } = placeParts(weapon, state, stance, magazine);
    drawParts(state.name!, { ...held, parts: fitModules(gun, modules) });
    const free = freeHand.share > 0.01 && placeFreeHand(weapon, held, stance, freeHand.place, freeHand.share);
    const grasp = free ? free.parts.hand : hand;
    if (grasp) drawParts(state.name!, { ...held, ...free, parts: { [modules.hand]: handBack(grasp, modules.handBack) } });
    (view.lens ? drawLens : drawReticle)(view, held, aim, lens);
    for (const item of fallen) {
      const { parts, ...place } = placeFallenMagazine(WEAPONS[item.name], item);
      drawParts(item.name, { ...place, parts: { [item.part]: parts.magazine } });
    }
    if (stance.flash) drawFlash(weapon, held, stance, aim, lens);
    renderer.show();
  };
};
