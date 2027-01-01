import type { DrawKit } from '../../src/world/instances.ts';

export interface MeshDouble {
  geometry: { attributes: Record<string, { array: Float32Array; itemSize: number }>; instanceCount: number; index?: unknown };
  vertex: string;
  fragment: string;
  uniforms: object;
  defines: object;
  options: object;
  userData: { on?: boolean; cut?: (pass: string) => unknown };
}

export type KitDouble = DrawKit & { meshes: MeshDouble[] };

class Attribute {
  declare array: Float32Array;
  declare itemSize: number;

  constructor(array: Float32Array, itemSize: number) {
    Object.assign(this, { array, itemSize });
  }
}

class InstancedAttribute extends Attribute {}

class Geometry {
  attributes: Record<string, Attribute> = {};
  declare index: unknown;
  setAttribute(name: string, attribute: Attribute) {
    this.attributes[name] = attribute;
  }
  setIndex(index: unknown) {
    this.index = index;
  }
}

/** Поддельный набор движка для отрисовки: add запоминает добавленные в сцену сетки. */
export const createKit = (): KitDouble => {
  const meshes: MeshDouble[] = [];
  const add = (geometry: MeshDouble['geometry'], vertex: string, fragment: string, uniforms: object, defines: object, options: object) => {
    const mesh = { geometry, vertex, fragment, uniforms, defines, options, userData: {} };
    meshes.push(mesh);
    return mesh;
  };
  return { meshes, add, Geometry, Attribute, InstancedAttribute, isInSight: () => true } as unknown as KitDouble;
};

/** Экземпляры сетки: первая и вторая четвёрки чисел каждого экземпляра. */
export const instancesOf = ({ geometry }: MeshDouble): number[][][] => {
  const { iA, iB } = geometry.attributes;
  const four = ({ array }: { array: Float32Array }, i: number) => Array.from(array.subarray(i * 4, i * 4 + 4));
  return Array.from({ length: geometry.instanceCount }, (_, i) => [four(iA, i), four(iB, i)]);
};
