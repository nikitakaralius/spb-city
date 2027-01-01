import {
  AddEquation,
  AdditiveBlending,
  AlwaysDepth,
  BackSide,
  CustomBlending,
  DoubleSide,
  DstAlphaFactor,
  DstColorFactor,
  EqualDepth,
  GreaterDepth,
  GreaterEqualDepth,
  LessDepth,
  LessEqualDepth,
  MaxEquation,
  MinEquation,
  NeverDepth,
  NoBlending,
  NormalBlending,
  NotEqualDepth,
  OneFactor,
  OneMinusDstAlphaFactor,
  OneMinusDstColorFactor,
  OneMinusSrcAlphaFactor,
  OneMinusSrcColorFactor,
  ReverseSubtractEquation,
  SrcAlphaFactor,
  SrcAlphaSaturateFactor,
  SrcColorFactor,
  SubtractEquation,
  ZeroFactor,
} from 'three';
import { NEAR_ONE } from './formats.ts';
import type { Material } from 'three';

const FACTORS: { [factor: number]: string } = {
  [ZeroFactor]: 'zero',
  [OneFactor]: 'one',
  [SrcColorFactor]: 'src',
  [OneMinusSrcColorFactor]: 'one-minus-src',
  [SrcAlphaFactor]: 'src-alpha',
  [OneMinusSrcAlphaFactor]: 'one-minus-src-alpha',
  [DstAlphaFactor]: 'dst-alpha',
  [OneMinusDstAlphaFactor]: 'one-minus-dst-alpha',
  [DstColorFactor]: 'dst',
  [OneMinusDstColorFactor]: 'one-minus-dst',
  [SrcAlphaSaturateFactor]: 'src-alpha-saturated',
};

const OPERATIONS: { [equation: number]: string } = {
  [AddEquation]: 'add',
  [SubtractEquation]: 'subtract',
  [ReverseSubtractEquation]: 'reverse-subtract',
  [MinEquation]: 'min',
  [MaxEquation]: 'max',
};

const COMPARES: { [depthFunc: number]: string } = {
  [NeverDepth]: 'never',
  [AlwaysDepth]: 'always',
  [LessDepth]: 'less',
  [LessEqualDepth]: 'less-equal',
  [EqualDepth]: 'equal',
  [GreaterEqualDepth]: 'greater-equal',
  [GreaterDepth]: 'greater',
  [NotEqualDepth]: 'not-equal',
};

/** Для наибольшего и наименьшего множители не нужны, и WebGPU требует единиц. */
const part = (srcFactor: string, dstFactor: string, operation = 'add') =>
  operation === 'min' || operation === 'max' ? { srcFactor: 'one', dstFactor: 'one', operation } : { srcFactor, dstFactor, operation };

/** Как новая краска ложится на старую. */
export const describeBlend = (material: Material) => {
  const { blending, transparent, premultipliedAlpha: isReady } = material;
  if (blending === NoBlending || (blending === NormalBlending && !transparent)) return null;
  if (blending === NormalBlending)
    return { color: part(isReady ? 'one' : 'src-alpha', 'one-minus-src-alpha'), alpha: part('one', 'one-minus-src-alpha') };
  if (blending === AdditiveBlending) return { color: part(isReady ? 'one' : 'src-alpha', 'one'), alpha: part('one', 'one') };
  if (blending !== CustomBlending) throw new Error(`Смешивание ${blending} движку незнакомо`);
  const operation = OPERATIONS[material.blendEquation];
  return {
    color: part(FACTORS[material.blendSrc], FACTORS[material.blendDst], operation),
    alpha: part(
      FACTORS[material.blendSrcAlpha ?? material.blendSrc],
      FACTORS[material.blendDstAlpha ?? material.blendDst],
      OPERATIONS[material.blendEquationAlpha ?? material.blendEquation],
    ),
  };
};

/** Сравнения, когда глубина хранится наоборот. */
const TURNED: { [compare: string]: string } = { less: 'greater', greater: 'less', 'less-equal': 'greater-equal', 'greater-equal': 'less-equal' };

/** Выключенная проверка глубины в WebGL выключает и запись. */
export const describeDepth = (material: Material, format: string) => {
  const compare = material.depthTest ? COMPARES[material.depthFunc] : 'always';
  const isTurned = format === NEAR_ONE;
  const shift = (value: number) => (material.polygonOffset && value ? (isTurned ? -value : value) : 0);
  return {
    format,
    write: material.depthTest && material.depthWrite,
    compare: isTurned ? (TURNED[compare] ?? compare) : compare,
    bias: shift(material.polygonOffsetUnits),
    slope: shift(material.polygonOffsetFactor),
  };
};

export const describeCull = ({ side }: Material) => (side === DoubleSide ? null : side === BackSide ? 'front' : 'back');

const isOn = (flag: boolean) => (flag ? 1 : 0);

/** Всё, что влияет на конвейер. Обычно хватает числа: сравнивать его быстрее, чем описание. */
export const stateKey = (material: Material): number | string => {
  if (material.blending === CustomBlending || material.polygonOffset) return longKey(material);
  const flags =
    isOn(material.transparent) | (isOn(material.premultipliedAlpha) << 1) | (isOn(material.depthTest) << 2) |
    (isOn(material.depthWrite) << 3) | (isOn(material.colorWrite) << 4) | (isOn(material.alphaToCoverage) << 5);
  return flags | (material.blending << 6) | (material.depthFunc << 10) | (material.side << 14);
};

const longKey = (material: Material) =>
  `${material.blending},${material.transparent ? 1 : 0}${material.premultipliedAlpha ? 1 : 0}${material.depthTest ? 1 : 0}${material.depthWrite ? 1 : 0}${material.colorWrite ? 1 : 0}${material.alphaToCoverage ? 1 : 0},${material.depthFunc},${material.side},${
    material.blending === CustomBlending
      ? `${material.blendSrc},${material.blendDst},${material.blendEquation},${material.blendSrcAlpha},${material.blendDstAlpha},${material.blendEquationAlpha}`
      : ''
  },${material.polygonOffset ? `${material.polygonOffsetFactor},${material.polygonOffsetUnits}` : ''}`;
