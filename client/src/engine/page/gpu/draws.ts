import type { BufferAttribute, BufferGeometry, InterleavedBuffer, InterleavedBufferAttribute, Material } from 'three';
import type { Buffers, Layout, StoredBuffer } from './buffers.ts';
import type { Program } from './programs.ts';
import type { Sliced } from './slicing.ts';

/** Чем одно рисование отличается от соседних: меняется, только когда игра поменяла саму сетку. */
export interface Draw {
  buffers: StoredBuffer[];
  /** откуда буферы взяты, null у постоянного нуля */
  sources: (BufferAttribute | InterleavedBuffer | null)[];
  /** шаг строк: по нему точки сдвигаются к своему началу, а гирлянда к своему дереву */
  strides: number[];
  isPerInstance: boolean[];
  index: StoredBuffer | null;
  indexSource: BufferAttribute | null;
  /** на сколько вершин и экземпляров хватает буферов */
  vertices: number;
  instances: number;
}

/** Сетка вместе с одним из своих материалов. */
export interface Pair<Use> {
  material: Material;
  use: Use;
  draw: Draw | null;
}

/** Всё, что известно о сетке: достаём один раз на рисование. */
export interface Known<Use> {
  layout: Layout;
  sliced: Sliced | null;
  pairs: Pair<Use>[];
}

/** Материалов у сетки немного: полный, упрощённый, тень, отражение. Больше значит, что старые уже не нужны. */
const PAIRS = 8;

/** Помнит подготовленные рисования: город стоит на месте, и собирать их каждый кадр заново незачем. */
export const createDraws = <Use extends { program: Program }>(buffers: Buffers, zero: StoredBuffer) => {
  const known = new WeakMap<BufferGeometry, Known<Use>>();

  const isFresh = (draw: Draw, geometry: BufferGeometry) => {
    if (draw.indexSource !== geometry.index) return false;
    const { buffers: stored, sources, index } = draw;
    if (index && (index.isGone || index.version !== draw.indexSource!.version)) return false;
    for (let i = 0; i < stored.length; i++) {
      const source = sources[i];
      if (source && (stored[i].isGone || stored[i].version !== source.version)) return false;
    }
    return true;
  };

  const make = ({ program }: Use, { columns }: Layout, geometry: BufferGeometry): Draw => {
    const draw: Draw = {
      buffers: [],
      sources: [],
      strides: [],
      isPerInstance: [],
      index: null,
      indexSource: geometry.index,
      vertices: Infinity,
      instances: Infinity,
    };
    for (const name of program.rowNames) {
      if (name === null) {
        draw.buffers.push(zero);
        draw.sources.push(null);
        draw.strides.push(0);
        draw.isPerInstance.push(false);
        continue;
      }
      const { source, isInstanced, stride } = columns[name];
      const attribute = geometry.attributes[name] as BufferAttribute | InterleavedBufferAttribute;
      const buffer = buffers.store(source, false, attribute.itemSize, attribute.normalized);
      draw.buffers.push(buffer);
      draw.sources.push(source);
      draw.strides.push(stride);
      draw.isPerInstance.push(isInstanced);
      if (isInstanced) draw.instances = Math.min(draw.instances, buffer.rows);
      else draw.vertices = Math.min(draw.vertices, buffer.rows);
    }
    if (geometry.index) draw.index = buffers.store(geometry.index, true, 1, false);
    return draw;
  };

  return {
    /** Сетка с раскладкой, верной сейчас. */
    knownOf: (geometry: BufferGeometry) => {
      const one = known.get(geometry);
      const layout = buffers.layoutOf(geometry, one?.layout);
      if (one && one.layout === layout) return one;
      const fresh: Known<Use> = { layout, sliced: one?.sliced ?? null, pairs: [] };
      known.set(geometry, fresh);
      return fresh;
    },
    pair: ({ pairs }: Known<Use>, material: Material, use: Use) => {
      if (pairs.length === PAIRS) pairs.shift();
      const pair: Pair<Use> = { material, use, draw: null };
      pairs.push(pair);
      return pair;
    },
    /** Рисование с буферами, свежими сейчас. */
    drawOf: (pair: Pair<Use>, { layout }: Known<Use>, geometry: BufferGeometry) => {
      if (!pair.draw || !isFresh(pair.draw, geometry)) pair.draw = make(pair.use, layout, geometry);
      return pair.draw;
    },
  };
};
