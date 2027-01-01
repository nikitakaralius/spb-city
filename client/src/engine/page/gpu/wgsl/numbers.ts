import type { Field } from '../engine.ts';

/** Как тип WGSL называется у рендера. */
export const KINDS: { [type: string]: string } = {
  f32: 'float',
  i32: 'int',
  u32: 'uint',
  vec2f: 'vec2',
  vec3f: 'vec3',
  vec4f: 'vec4',
  vec2i: 'ivec2',
  vec3i: 'ivec3',
  vec4i: 'ivec4',
  vec2u: 'uvec2',
  vec3u: 'uvec3',
  vec4u: 'uvec4',
  mat3x3f: 'mat3',
  mat4x4f: 'mat4',
};

const TYPES = Object.fromEntries(Object.entries(KINDS).map(([type, kind]) => [kind, type]));

/** выравнивание и длина в числах по 4 байта */
const shapeOf = (kind: string) => {
  if (kind === 'mat4') return [4, 16];
  if (kind === 'mat3') return [4, 12];
  const length = Number(/vec(\d)$/.exec(kind)?.[1] ?? 1);
  return [length > 2 ? 4 : length, length];
};

const roundUp = (value: number, step: number) => Math.ceil(value / step) * step;

const lengthOf = ({ kind, count }: Pick<Field, 'kind' | 'count'>) => {
  const length = shapeOf(kind)[1];
  return count ? roundUp(length, 4) * count : length;
};

/** Расставляет значения в буфере так, как их читает видеокарта. */
export const placeFields = (values: Pick<Field, 'name' | 'kind' | 'count'>[]) => {
  let next = 0;
  return values.map(({ name, kind, count }): Field => {
    const offset = roundUp(next, count ? 4 : shapeOf(kind)[0]);
    next = offset + lengthOf({ kind, count });
    return { name, kind, count, offset };
  });
};

/** Размер буфера в числах. */
export const sizeOf = (fields: Field[]) => roundUp(Math.max(0, ...fields.map((field) => field.offset + lengthOf(field))), 4);

/** Элемент массива занимает не меньше четырёх чисел, поэтому короткие значения шейдер видит векторами из четырёх. */
const itemType = (kind: string) => (kind.startsWith('mat') ? TYPES[kind] : kind.startsWith('i') ? 'vec4i' : 'vec4f');

export const declareFields = (struct: string, fields: Field[]) => {
  const lines = fields.map(({ name, kind, count }) => `  ${name}: ${count ? `array<${itemType(kind)}, ${count}>` : TYPES[kind]},\n`);
  return `struct ${struct} {\n${lines.join('')}}\n`;
};

/** Читает тип из шейдера: `vec3f` или `array<vec2f, 6>`. */
export const readType = (type: string) => {
  const [, item, count] = /^array<(\w+),\s*(\d+)>$/.exec(type) ?? [];
  return { kind: KINDS[item ?? type], count: Number(count ?? 0) };
};
