/** Снимает с Node (V8) значения Math и переводы в типизированные массивы. Отпечатки в crates/shared/tests/js.json, все числа целиком в reference/js/. */
import { mkdirSync, writeFileSync } from 'node:fs';
import { createDice, createDigest } from './lib/digest.ts';

const home = new URL('../', import.meta.url).pathname;
mkdirSync(`${home}reference/js`, { recursive: true });

const SPECIAL = [0, 1, 0.5, 2, 3, 10, 0.1, 1e-8, 1e-20, 1e-300, 5e-324, 2.2250738585072014e-308, 1e8, 1e15, 4503599627370495.5, 4503599627370496, 9007199254740991, 9007199254740992, 1e22, 1e300, 1.7976931348623157e308, Infinity, NaN, Math.PI, Math.PI / 2, Math.PI / 4, Math.E, Math.LN2, Math.SQRT2, Math.SQRT1_2, 127.5, 128, 255.5, 256, 32767.5, 32768, 65535.5, 65536, 2147483647.5, 2147483648, 4294967295.5, 4294967296, 4294967297, 709.782712893384, 709.7827128933841, 745.1332191019411, 0.49999999999999994, 1.5, 2.5, 0.7853981633974483, 0.6744, 0.4375, 0.6875, 1.1875, 2.4375, 22, 0.34657359027997264, 1.0397207708399179];

const inputs = (seed: number) => {
  const dice = createDice(seed);
  const list = SPECIAL.flatMap((value) => [value, -value]);
  for (let i = -800; i <= 800; i++) list.push(i, i / 8, (i * Math.PI) / 4, (i * Math.PI) / 180);
  for (const reach of [1e-3, 1, 7, 50, 800, 1e6]) for (let i = 0; i < 24000; i++) list.push(dice.between(-reach, reach));
  for (let i = 0; i < 24000; i++) list.push(dice.anyBits());
  return list;
};

const pairs = (seed: number) => {
  const dice = createDice(seed);
  const list: number[][] = [];
  for (const x of SPECIAL) for (const y of SPECIAL) list.push([x, y], [-x, y], [x, -y], [-x, -y]);
  for (const reach of [1, 7, 50, 2000]) {
    for (let i = 0; i < 24000; i++) {
      const x = dice.between(-reach, reach);
      const y = dice.between(-reach, reach);
      list.push([x, y], [Math.abs(x), y / reach], [Math.abs(x) / reach, y / 10]);
    }
  }
  for (const power of [2, 3, 4, 5, 6, 0.5, 1.5, 2.2, 0.45, 1 / 2.4, 2.4, -1, -2, 8, 1 / 3]) for (let i = 0; i < 4000; i++) list.push([dice.between(0, i & 1 ? 1 : 300), power]);
  for (let i = 0; i < 24000; i++) list.push([dice.anyBits(), dice.anyBits()]);
  return list;
};

const typed = (Type: new (length: number) => { [index: number]: number }) => {
  const cell = new Type(1);
  return (value: number) => {
    cell[0] = value;
    return cell[0];
  };
};

const one: Record<string, (x: number) => number> = {
  ...Object.fromEntries(['sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'sinh', 'cosh', 'tanh', 'asinh', 'acosh', 'atanh', 'exp', 'expm1', 'log', 'log1p', 'log2', 'log10', 'cbrt', 'sqrt', 'round', 'sign', 'fround', 'floor', 'ceil', 'trunc', 'clz32'].map((name) => [name, Math[name as 'sin']])),
  int32: (x) => x | 0,
  uint32: (x) => x >>> 0,
  to_i8: typed(Int8Array),
  to_u8: typed(Uint8Array),
  to_i16: typed(Int16Array),
  to_u16: typed(Uint16Array),
  clamped_u8: typed(Uint8ClampedArray),
};

const two: Record<string, (x: number, y: number) => number> = {
  pow: Math.pow,
  atan2: Math.atan2,
  hypot: Math.hypot,
  hypot3: (x, y) => Math.hypot(x, y, x - y),
  imul: Math.imul,
  min: Math.min,
  max: Math.max,
  rem: (x, y) => x % y,
};

const BLOCK = 1000;
const fingerprints: Record<string, string[]> = {};
const save = (name: string, results: number[]) => {
  writeFileSync(`${home}reference/js/${name}.f64`, new Float64Array(results));
  fingerprints[name] = [];
  for (let start = 0; start < results.length; start += BLOCK) {
    const digest = createDigest();
    digest.numbers(results.slice(start, start + BLOCK));
    fingerprints[name].push(digest.hex);
  }
};

const singles = inputs(1);
const doubles = pairs(2);
for (const [name, run] of Object.entries(one)) save(name, singles.map(run));
for (const [name, run] of Object.entries(two)) save(name, doubles.map(([x, y]) => run(x, y)));

const fixed = createDigest();
const samples = [...singles.slice(0, 7000), ...singles.slice(7000, 200000).filter((_, i) => i % 7 === 0)];
for (const digits of [0, 1, 2, 3, 4, 6, 8]) for (const value of samples) fixed.text(value.toFixed(digits));
const shown = createDigest();
for (const value of singles) shown.text(String(value));
fingerprints.to_fixed = [fixed.hex];
fingerprints.to_text = [shown.hex];

const rows = Object.entries(fingerprints).map(([name, prints]) => `  ${JSON.stringify(name)}: ${JSON.stringify(prints.join(' '))}`);
writeFileSync(`${home}crates/shared/tests/js.json`, `{\n${rows.join(',\n')}\n}\n`);
console.log(`${Object.keys(fingerprints).length} функций, ${singles.length} чисел и ${doubles.length} пар`);
writeFileSync(`${home}reference/js/in1.f64`, new Float64Array(singles));
writeFileSync(`${home}reference/js/in2.f64`, new Float64Array(doubles.flat()));
