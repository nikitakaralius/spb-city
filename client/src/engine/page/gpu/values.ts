import type { Field } from './engine.ts';

/** Числа, которые видят шейдеры: одна память, читаемая как дробные и как целые. */
export class Numbers {
  declare floats: Float32Array;
  declare integers: Int32Array;
  declare bytes: Uint8Array;

  constructor(size: number) {
    this.floats = new Float32Array(size);
    this.integers = new Int32Array(this.floats.buffer);
    this.bytes = new Uint8Array(this.floats.buffer);
  }
}

interface Listed {
  elements?: ArrayLike<number>;
  toArray?(array: number[]): unknown;
  x?: number;
  y?: number;
  z?: number;
  w?: number;
  r?: number;
  g?: number;
  b?: number;
}

const WIDTHS: { [kind: string]: number } = { vec2: 2, vec3: 3, vec4: 4, ivec2: 2, ivec3: 3, ivec4: 4, uvec2: 2, uvec3: 3, uvec4: 4, mat3: 9, mat4: 16 };

const isWhole = (kind: string) => !kind.startsWith('vec') && !kind.startsWith('mat') && kind !== 'float';

const writeList = (to: Float32Array | Int32Array, at: number, kind: string, list: ArrayLike<number>, from: number) => {
  if (kind === 'mat3') {
    for (let i = 0; i < 9; i++) to[at + i + ((i / 3) | 0)] = list[from + i];
    return;
  }
  const width = WIDTHS[kind] ?? 1;
  for (let i = 0; i < width; i++) to[at + i] = list[from + i];
};

const writeOne = (to: Float32Array | Int32Array, at: number, kind: string, value: unknown) => {
  if (typeof value === 'number' || typeof value === 'boolean') {
    to[at] = +value;
    return;
  }
  const { elements, x, y, z, w, r, g, b } = value as Listed;
  if (elements) {
    writeList(to, at, kind, elements, 0);
  } else if (x !== undefined) {
    to[at] = x;
    to[at + 1] = y!;
    if (z !== undefined) to[at + 2] = z;
    if (w !== undefined) to[at + 3] = w;
  } else if (r !== undefined) {
    to[at] = r;
    to[at + 1] = g!;
    to[at + 2] = b!;
  } else {
    writeList(to, at, kind, value as ArrayLike<number>, 0);
  }
};

/** Кладёт значение игры (число, вектор, матрицу, список) на его место в буфере. */
export const writeValue = (numbers: Numbers, start: number, { kind, count, offset }: Field, value: unknown) => {
  const to = isWhole(kind) ? numbers.integers : numbers.floats;
  const at = start + offset;
  if (value === null || value === undefined) return;
  if (!count) {
    writeOne(to, at, kind, value);
    return;
  }
  const list = value as ArrayLike<unknown>;
  const step = kind === 'mat4' ? 16 : kind === 'mat3' ? 12 : 4;
  const isFlat = typeof list[0] === 'number';
  const width = WIDTHS[kind] ?? 1;
  const length = Math.min(count, isFlat ? list.length / width : list.length);
  for (let i = 0; i < length; i++) {
    if (isFlat) writeList(to, at + i * step, kind, list as ArrayLike<number>, i * width);
    else writeOne(to, at + i * step, kind, list[i]);
  }
};

/** Вид значения игры на языке шейдеров, null у картинок. */
export const describeValue = (name: string, value: unknown): Omit<Field, 'offset'> | null => {
  if (typeof value === 'number') return { name, kind: 'float', count: 0 };
  if (Array.isArray(value)) return { ...describeValue(name, value[0])!, count: value.length };
  if (!value || (value as { isTexture?: boolean }).isTexture) return null;
  const { elements, z, w, r } = value as Listed;
  const kind = elements ? (elements.length === 16 ? 'mat4' : 'mat3') : w !== undefined ? 'vec4' : z !== undefined || r !== undefined ? 'vec3' : 'vec2';
  return { name, kind, count: 0 };
};
