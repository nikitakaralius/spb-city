import { Matrix4, Vector3 } from 'three';
import wallVertex from '../shaders/wall.vert.wgsl';
import genericVertex from '../shaders/surface/generic.vert.wgsl';
import instancedVertex from '../shaders/surface/instanced.vert.wgsl';
import grassVertex from '../props/shaders/grass.vert.wgsl';
import { findSeen, sliceThings, sliceTriangles, sliceTufts, sliceWalls, writeLocalPlanes } from './chunks.ts';
import type { Chunks } from './chunks.ts';
import type { Layout } from './buffers.ts';
import type { BufferAttribute, BufferGeometry, InstancedBufferGeometry, Mesh } from 'three';

export type Kind = 'walls' | 'mesh' | 'things' | 'grass';

/** Сетка, нарезанная на куски. */
export interface Sliced {
  chunks: Chunks | null;
  version: number;
  /** проход, в котором нарезали */
  madeIn: number;
  /** сколько проходов подряд данные менялись: такие сетки не режем */
  changes: number;
}

/** Где лежит нарезка сетки. */
interface Holder {
  layout: Layout;
  sliced: Sliced | null;
}

interface Uniforms {
  [name: string]: { value: unknown };
}

const TRIANGLES = 128 * 3;
const WALLS = 32;
const THINGS = 16;
const TUFTS = 32;
const TUFT_REACH = 1.6;
/** ветер, провода и дрожь младших битов двигают вершины не дальше, м */
const SWAY = 0.5;
const RESTLESS = 12;

/** По шейдеру видно, что лежит в строках сетки; незнакомые сетки рисуем целиком. */
const SOURCES: [Kind, string][] = [
  ['walls', wallVertex],
  ['mesh', genericVertex],
  ['things', instancedVertex],
  ['grass', grassVertex],
];

/** Начало шейдера игра дописывает и правит, а конец оставляет как есть. */
const TAIL = 200;

const tailOf = (source: string) => source.trim().slice(-TAIL);

const arrayOf = (geometry: BufferGeometry, name: string) => geometry.attributes[name]?.array as ArrayLike<number> | undefined;

const radiusOf = (geometry: BufferGeometry) => {
  const places = geometry.attributes.position as BufferAttribute;
  let far = 0;
  for (let i = 0; i < places.count; i++) far = Math.max(far, Math.hypot(places.getX(i), places.getY(i), places.getZ(i)));
  return far;
};

const make = (kind: Kind, geometry: BufferGeometry): Chunks | null => {
  const rows = (geometry as InstancedBufferGeometry).instanceCount;
  if (kind === 'mesh') {
    const places = geometry.attributes.aP as BufferAttribute;
    if (!geometry.index?.array.length || !places.array.length) return null;
    return sliceTriangles(geometry.index.array, places.array, places.itemSize, TRIANGLES);
  }
  if (kind === 'walls') {
    const ends = arrayOf(geometry, 'aE');
    const heights = arrayOf(geometry, 'aY');
    return ends?.length && heights?.length ? sliceWalls(ends, heights, ends.length / 4, WALLS) : null;
  }
  const places = arrayOf(geometry, 'iA');
  const sizes = arrayOf(geometry, 'iB');
  if (!places?.length || !sizes?.length || !isFinite(rows)) return null;
  if (kind === 'grass') return sliceTufts(places, rows, TUFT_REACH, TUFTS);
  return arrayOf(geometry, 'position')?.length ? sliceThings(places, sizes, rows, radiusOf(geometry), THINGS) : null;
};

const versionOf = (geometry: BufferGeometry, attributes: Layout['attributes']) => {
  let version = geometry.index?.version ?? 0;
  for (const attribute of attributes) version += (attribute as BufferAttribute).version;
  const rows = (geometry as InstancedBufferGeometry).instanceCount;
  return version * 1e6 + (isFinite(rows) ? rows : 0);
};

/** Режет сетки города на куски и говорит, какие из них видит камера. */
export const createSlicing = () => {
  const kinds = new Map<string, Kind | null>();
  const planes = new Float32Array(24);
  const place = new Matrix4();
  const unit = new Vector3();
  /** соседние сетки обычно с одной плитки: плоскости обзора у них те же */
  const last = { pass: -1, matrix: null as Matrix4 | null, scale: 0, margin: 0, x: 0, y: 0, z: 0 };
  const tails = SOURCES.map(([kind, source]) => [kind, tailOf(source)] as const);

  const kindOf = (vertex: string) => {
    let kind = kinds.get(vertex);
    if (kind === undefined) kinds.set(vertex, (kind = tails.find(([, tail]) => vertex.includes(tail))?.[0] ?? null));
    return kind;
  };

  const slicedOf = (kind: Kind, geometry: BufferGeometry, holder: Holder, pass: number) => {
    const version = versionOf(geometry, holder.layout.attributes);
    const { sliced } = holder;
    if (sliced?.version === version) return sliced.chunks;
    const changes = sliced && pass - sliced.madeIn < RESTLESS ? sliced.changes + 1 : 0;
    const chunks = changes > RESTLESS ? null : make(kind, geometry);
    holder.sliced = { chunks, version, madeIn: pass, changes };
    return chunks;
  };

  return {
    kindOf,
    /** Нарезать, пока сетку не видно. */
    slice: (kind: Kind, geometry: BufferGeometry, holder: Holder, pass: number) => void slicedOf(kind, geometry, holder, pass),
    /** Участки строк сетки, которые надо рисовать; null: рисовать целиком. */
    seen: (kind: Kind, object: Mesh, geometry: BufferGeometry, holder: Holder, uniforms: Uniforms, toScreen: Matrix4, pass: number, first: number, count: number) => {
      const chunks = slicedOf(kind, geometry, holder, pass);
      if (!chunks) return null;
      const origin = object.matrixWorld.elements;
      const matrix = kind === 'mesh' ? (uniforms.uMat.value as Matrix4) : null;
      const isLast = last.pass === pass && last.matrix === matrix && last.x === origin[12] && last.y === origin[13] && last.z === origin[14];
      const scale = matrix ? (uniforms.uS.value as number) : 1;
      if (isLast && last.scale === scale) return findSeen(chunks, planes, last.margin, first, first + count);
      place.identity();
      let margin = SWAY;
      if (matrix) {
        place.copy(matrix).scale(unit.setScalar(scale));
        const size = Math.hypot(place.elements[0], place.elements[1], place.elements[2]);
        margin = SWAY / Math.max(1e-6, size);
      }
      for (let i = 12; i < 15; i++) place.elements[i] += origin[i];
      last.pass = pass;
      last.matrix = matrix;
      last.scale = scale;
      last.margin = margin;
      last.x = origin[12];
      last.y = origin[13];
      last.z = origin[14];
      writeLocalPlanes(planes, toScreen.elements, place.elements);
      return findSeen(chunks, planes, margin, first, first + count);
    },
  };
};
