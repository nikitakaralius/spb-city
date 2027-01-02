/** Запись кадров старой игры без видеокарты: материалы ненастоящие, проходы записываются. Вторая половина это `game/crates/render/tests/support`. */
import { writeFileSync } from 'node:fs';
import type { createDigest } from './digest.ts';

type Value = { value: unknown };
type Values = Record<string, Value>;
type Digest = ReturnType<typeof createDigest>;
type Target = { texture: object; width: number; height: number; scissorTest: boolean; scissor: { toArray(): number[] } };

export type FakeMaterial = { id: number; vertexShader: string; fragmentShader: string; uniforms: Values; userData: { ok: { isReady: boolean } } };

/** Номера картинок в том порядке, в котором их увидели. 0: картинки нет. */
const createNumbers = () => {
  const seen = new Map<unknown, number>();
  return (thing: unknown) => {
    if (!thing) return 0;
    if (!seen.has(thing)) seen.set(thing, seen.size + 1);
    return seen.get(thing)!;
  };
};

/** Пишет числа в файл, если попросили: так ищут, где разошлись. */
const createDump = () => {
  const path = process.env.DUMP;
  const lines: string[] = [];
  if (path) process.on('exit', () => writeFileSync(path, lines.join('\n')));
  return (label: string, values: ArrayLike<number>) => {
    if (path) lines.push(`${label} ${Array.from(values).join(' ')}`);
  };
};
export const dump = createDump();

export const createRecorder = (shared: Values, isReady: (material: FakeMaterial) => boolean = () => true) => {
  const numberOf = createNumbers();
  const materials: FakeMaterial[] = [];
  const passes: number[] = [];
  const flatten = (value: any): number[] => {
    if (typeof value === 'number') return [value];
    if (value === null || value === undefined || value.isTexture) return [numberOf(value)];
    if (Array.isArray(value)) return value.flatMap(flatten);
    if (ArrayBuffer.isView(value)) return Array.from(value as Float32Array);
    return value.elements ? [...value.elements] : value.toArray();
  };
  const readValues = (values: Values) => Object.keys(values).sort().map((name): [string, number[]] => [name, flatten(values[name].value)]);
  return {
    materials,
    numberOf,
    createMaterial: (vertexShader: string, fragmentShader: string, uniforms: Values = {}) => {
      const material = { id: materials.length + 1, vertexShader, fragmentShader, uniforms, userData: { ok: { get isReady() { return isReady(material); } } } } as FakeMaterial;
      materials.push(material);
      return material;
    },
    /** Кадр проходов: чем, куда, какой слой и какая часть. */
    pass: (material: FakeMaterial | null, target: Target, layer = 0) => {
      const row = [material?.id ?? 0, numberOf(target.texture), target.width, target.height, layer, ...(target.scissorTest ? target.scissor.toArray() : [])];
      dump('pass', row);
      passes.push(...row);
      for (const [name, numbers] of material ? readValues(material.uniforms) : []) {
        dump(`  ${name}`, numbers);
        passes.push(...numbers);
      }
    },
    note: (digest: Digest, label: string, values: ArrayLike<number>) => {
      dump(label, values);
      digest.numbers(values);
    },
    /** Всё, что кадр отдал шейдерам. */
    frame: (digest: Digest, label: string) => {
      dump(`frame ${label}`, []);
      digest.numbers(passes);
      passes.length = 0;
      for (const [name, numbers] of readValues(shared)) {
        dump(name, numbers);
        digest.numbers(numbers);
      }
      for (const material of materials) {
        for (const [name, numbers] of readValues(material.uniforms)) {
          dump(`${material.id}.${name}`, numbers);
          digest.numbers(numbers);
        }
      }
    },
  };
};
