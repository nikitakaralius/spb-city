import {
  ClampToEdgeWrapping,
  DepthFormat,
  FloatType,
  HalfFloatType,
  LinearFilter,
  LinearMipmapLinearFilter,
  LinearMipmapNearestFilter,
  MirroredRepeatWrapping,
  NearestFilter,
  NearestMipmapLinearFilter,
  RGBAFormat,
  RGBFormat,
  RGFormat,
  RedFormat,
  RepeatWrapping,
  UnsignedByteType,
  UnsignedInt101111Type,
  UnsignedShort4444Type,
  UnsignedShort5551Type,
  UnsignedShortType,
} from 'three';
import type { Texture, TypedArray } from 'three';

const NAMES: { [format: number]: { [type: number]: string } } = {
  [RGBAFormat]: {
    [UnsignedByteType]: 'rgba8unorm',
    [UnsignedShort5551Type]: 'rgba8unorm',
    [UnsignedShort4444Type]: 'rgba8unorm',
    [HalfFloatType]: 'rgba16float',
    [FloatType]: 'rgba32float',
  },
  [RGBFormat]: { [UnsignedByteType]: 'rgba8unorm', [UnsignedInt101111Type]: 'rg11b10ufloat', [HalfFloatType]: 'rgba16float' },
  [RGFormat]: { [UnsignedByteType]: 'rg8unorm', [HalfFloatType]: 'rg16float', [FloatType]: 'rg32float' },
  [RedFormat]: { [UnsignedByteType]: 'r8unorm', [HalfFloatType]: 'r16float', [FloatType]: 'r32float' },
};

/**
 * В этом виде глубина хранится наоборот: 1 у глаз, 0 вдали. Мелкие числа с плавающей точкой точнее,
 * и поверхности за сотни метров друг от друга отличимы. Тени и карта высот хранят как обычно.
 */
export const NEAR_ONE = 'depth32float';

/** Вид картинки в видеокарте. Три числа в 11 битах умеют рисовать не все, остальным даём шестнадцать. */
export const textureFormat = ({ format, type }: Pick<Texture, 'format' | 'type'>, hasSmallFloats: boolean) => {
  if (format === DepthFormat) return type === UnsignedShortType ? 'depth16unorm' : type === FloatType ? NEAR_ONE : 'depth24plus';
  const name = NAMES[format]?.[type];
  if (!name) throw new Error(`Картинка вида ${format}/${type} движку незнакома`);
  return name === 'rg11b10ufloat' && !hasSmallFloats ? 'rgba16float' : name;
};

const WRAPS: { [wrap: number]: string } = {
  [RepeatWrapping]: 'repeat',
  [ClampToEdgeWrapping]: 'clamp-to-edge',
  [MirroredRepeatWrapping]: 'mirror-repeat',
};

/** У три имени фильтра уменьшения два решения: как брать точки и как смешивать копии. */
const MIN_FILTERS: { [filter: number]: [min: string, mip: string] } = {
  [NearestFilter]: ['nearest', 'nearest'],
  [LinearFilter]: ['linear', 'nearest'],
  [LinearMipmapNearestFilter]: ['linear', 'nearest'],
  [NearestMipmapLinearFilter]: ['nearest', 'linear'],
  [LinearMipmapLinearFilter]: ['linear', 'linear'],
};

/** Всё, что влияет на чтение картинки, одним числом: у three эти виды идут от 1000 до 1008. */
export const samplingKey = (texture: Texture & { wrapR?: number }, kind: string) => {
  const wraps = (texture.wrapS - 1000) * 9 + (texture.wrapT - 1000) * 3 + ((texture.wrapR ?? ClampToEdgeWrapping) - 1000);
  const filters = (texture.magFilter - 1000) * 9 + (texture.minFilter - 1000);
  return ((wraps * 81 + filters) * 17 + Math.min(16, texture.anisotropy)) * 3 + (kind === 'n' ? 0 : kind === 'd' ? 1 : 2);
};

/** Как читать картинку. n: соседние точки не смешивать, d: сравнивать глубину. */
export const describeSampling = (texture: Texture & { wrapR?: number }, kind: string) => {
  const [min, mip] = kind === 'n' ? ['nearest', 'nearest'] : MIN_FILTERS[texture.minFilter] ?? ['nearest', 'nearest'];
  const mag = kind !== 'n' && texture.magFilter === LinearFilter ? 'linear' : 'nearest';
  return JSON.stringify({
    wrapX: WRAPS[texture.wrapS],
    wrapY: WRAPS[texture.wrapT],
    wrapZ: WRAPS[texture.wrapR ?? ClampToEdgeWrapping],
    mag,
    min,
    mip,
    isFlat: texture.minFilter === LinearFilter || texture.minFilter === NearestFilter,
    anisotropy: Math.min(16, texture.anisotropy),
    compare: kind === 'd' ? 'less-equal' : null,
  });
};

const fifth = (value: number) => Math.round(((value & 31) * 255) / 31);

const expandFifths = (dot: number) => [fifth(dot >> 11), fifth(dot >> 6), fifth(dot >> 1), (dot & 1) * 255];
const expandFourths = (dot: number) => [12, 8, 4, 0].map((shift) => ((dot >> shift) & 15) * 17);

/** Ответ для каждой из 65536 точек. Числа собираются через байты: порядок в памяти выходит нужный. */
const createTable = (expand: (dot: number) => number[]) => {
  const bytes = new Uint8Array(65536 * 4);
  for (let dot = 0; dot < 65536; dot++) bytes.set(expand(dot), dot * 4);
  return new Uint32Array(bytes.buffer);
};

const tables: { [type: number]: Uint32Array } = {};

/** Точка в двух байтах: пять бит на цвет и бит прозрачности либо по четыре бита на всё. */
export const expandShorts = (source: Uint16Array, type: number) => {
  const table = (tables[type] ??= createTable(type === UnsignedShort5551Type ? expandFifths : expandFourths));
  const dots = new Uint32Array(source.length);
  for (let i = 0; i < source.length; i++) dots[i] = table[source[i]];
  return new Uint8Array(dots.buffer);
};

/** Вид столбца вершины. Один и три коротких числа видеокарта не читает: места дополняются до двух и четырёх. */
export const vertexFormat = (array: TypedArray, size: number, isNormalized: boolean) => {
  if (array instanceof Float32Array) return { format: size > 1 ? `float32x${size}` : 'float32', size };
  const isSigned = array instanceof Int8Array || array instanceof Int16Array || array instanceof Int32Array;
  const bits = array.BYTES_PER_ELEMENT * 8;
  const name = `${isNormalized ? (isSigned ? 'snorm' : 'unorm') : isSigned ? 'sint' : 'uint'}${bits}`;
  const places = bits === 32 ? size : bits === 16 ? (size > 2 ? 4 : 2) : 4;
  return { format: places > 1 ? `${name}x${places}` : name, size: places };
};

/** Дополняет строки массива до нужного числа мест: недостающее ноль, четвёртое единица. */
export const widen = (array: TypedArray, size: number, places: number, isNormalized: boolean) => {
  const rows = array.length / size;
  const wide = new (array.constructor as Uint8ArrayConstructor)(rows * places);
  const bits = array.BYTES_PER_ELEMENT * 8;
  const isSigned = array instanceof Int8Array || array instanceof Int16Array || array instanceof Int32Array;
  const one = isNormalized ? 2 ** (isSigned ? bits - 1 : bits) - 1 : 1;
  for (let row = 0; row < rows; row++) {
    for (let i = 0; i < size; i++) wide[row * places + i] = array[row * size + i];
    if (places === 4) wide[row * places + 3] = one;
  }
  return wide;
};
