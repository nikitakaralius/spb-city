import canopyVertex from './shaders/canopy.vert.wgsl';
import canopyFragment from './shaders/canopy.frag.wgsl';
import { withDefines } from '../../engine/shared/shader-text.ts';
import { prepareInstances, showInstances } from '../../world/instances.ts';
import { CELLS, createCanopyShape, KIND } from './canopy-model.ts';
import { paint } from './shape.ts';
import type { EngineMesh } from '../../engine/page/render/draw-batching.ts';
import type { DrawKit } from '../../world/instances.ts';
import type { Wing } from './gliders.ts';

/** plain: движок не рисует человека, под куполом нужна простая фигурка */
type DrawnWing = Wing & { plain: boolean };

const LIMIT = 32;
/** Главный цвет, второй и цвет полосы. */
const COLORS = [
  ['#e8402a', '#f7f3e8', '#ffb21c'],
  ['#1769d2', '#f7f3e8', '#ff7a1a'],
  ['#ffc21a', '#22252b', '#e8402a'],
  ['#17a673', '#f3f0dc', '#0d3f63'],
  ['#8d3fd0', '#ffd23c', '#f7f3e8'],
  ['#ff7a1a', '#143a8c', '#f7f3e8'],
  ['#e2307e', '#26d0c8', '#f7f3e8'],
  ['#f4f1e6', '#e8402a', '#143a8c'],
].map((set) => set.map(paint));
const PATTERNS = 3;

const vec3 = (color: number[]) => `vec3f(${color.map((value: number) => value.toFixed(4)).join()})`;
const is = (kind: number) => `(k>${(kind - 0.5).toFixed(1)}&&k<${(kind + 0.5).toFixed(1)})`;

/** Чей это кусок сетки: шейдеру вид приходит дробным числом k. */
const KINDS = {
  IS_CLOTH: is(KIND.cloth),
  IS_PILOT: is(KIND.pilot),
  IS_SEAT: is(KIND.seat),
  IS_LINE: is(KIND.line),
  IS_STRAP: is(KIND.strap),
};
const VERTEX = withDefines(canopyVertex, { ...KINDS, COLOR_SETS: COLORS.length, COLOR_LIST: COLORS.flat().map(vec3).join(), PATTERNS });
const FRAGMENT = withDefines(canopyFragment, { ...KINDS, MIDDLE_CELL: ((CELLS - 1) / 2).toFixed(1) });

const createMesh = (kit: DrawKit) => {
  const { position, normal, look, index } = createCanopyShape();
  const geometry = new kit.Geometry();
  geometry.setAttribute('position', new kit.Attribute(new Float32Array(position), 3));
  geometry.setAttribute('normal', new kit.Attribute(new Float32Array(normal), 3));
  geometry.setAttribute('aLook', new kit.Attribute(new Float32Array(look), 4));
  geometry.setIndex(new kit.Attribute(new Uint16Array(index), 1));
  prepareInstances(geometry, LIMIT, kit);
  return kit.add(geometry, VERTEX, FRAGMENT, {}, '', { noShadow: true, refl: false });
};

/** Рисует все парапланы одной сеткой. */
export const createCanopyLayer = () => {
  let mesh: EngineMesh | null = null;
  return (kit: DrawKit, gliders: DrawnWing[]) => {
    if (!mesh && !gliders.length) return;
    mesh ??= createMesh(kit);
    showInstances(mesh, gliders.slice(0, LIMIT).map(({ id, x, y, shoulders, heading, open, bank, plain, flying }) => [[x, shoulders, -y, heading], [open, bank, id, !flying ? 2 : Number(plain)]]));
  };
};
