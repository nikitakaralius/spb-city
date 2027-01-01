import { vectorLength } from '../../shared/math/vector-length.ts';
import { releaseBuffer } from '../../shared/geometry/mesh-unpack.ts';
import { workerCityState } from './worker-city.ts';
import { PooledArray } from './grid-index.ts';

/** вершины четырёхугольника против часовой стрелки */
export type QuadCorners = [a: number, b: number, c: number, d: number];

/** готовый меш тайла: ушёл из построителя и летит на страницу */
export interface PackedTileMesh {
  positions: Int16Array<ArrayBuffer>;
  normals: Int8Array<ArrayBuffer>;
  colors: Uint8Array<ArrayBuffer>;
  uvs: Int16Array<ArrayBuffer>;
  indices: Uint32Array<ArrayBuffer> | Uint16Array<ArrayBuffer>;
  /** сколько индексов в главном слое, дальше мелочи */
  b?: number;
  /** начала шестнадцати частей плитки, отдельно для каждого слоя */
  blockStarts?: Uint32Array<ArrayBuffer>;
  top?: number;
}

/** массивы вершин, которые построители берут друг у друга */
interface VertexStore {
  capacity: number;
  positions: Int16Array<ArrayBuffer>;
  normals: Int8Array<ArrayBuffer>;
  colors: Uint8Array<ArrayBuffer>;
  uvs: Int16Array<ArrayBuffer>;
}

export const tileGeometryState = {
  obstacleCells: undefined as Uint8Array | undefined,
};

export const POSITION_SCALE = 20;

/** построитель меша тайла в целочисленных массивах */
export const TileMeshBuilder = class TileMeshBuilder {
  declare capacity: number;
  declare positions: Int16Array<ArrayBuffer>;
  declare normals: Int8Array<ArrayBuffer>;
  declare colors: Uint8Array<ArrayBuffer>;
  declare uvs: Int16Array<ArrayBuffer>;
  declare indices: PooledArray;
  declare vertexCount: number;
  /** описания стен домов, по ним страница рисует фасады */
  declare wallData?: PooledArray<Float64Array>;
  /** пары: номер треугольника и класс размера, пишет слой фасадов */
  declare voLod?: number[];
  constructor() {
    Object.assign(this, TileMeshBuilder.free.pop() || TileMeshBuilder.make(16384));
    this.indices = new PooledArray(Uint32Array, 16384);
    this.vertexCount = 0;
  }
  static free: VertexStore[] = [];
  static make(capacity: number): VertexStore {
    return {
      capacity,
      positions: new Int16Array(capacity * 4),
      normals: new Int8Array(capacity * 4),
      colors: new Uint8Array(capacity * 4),
      uvs: new Int16Array(capacity * 2),
    };
  }
  grow() {
    const bigger = TileMeshBuilder.make(this.capacity * 2);
    for (const field of ['positions', 'normals', 'colors', 'uvs'] as const) {
      bigger[field].set(this[field]);
      releaseBuffer(this[field].buffer);
    }
    Object.assign(this, bigger);
  }
  addVertex(x: number, y: number, z: number, material: number, nx: number, ny: number, nz: number, r: number, g: number, b: number, u = 0, v = 0, alpha = 255) {
    if (this.vertexCount == this.capacity) {
      this.grow();
    }
    const offset = this.vertexCount * 4;
    const { positions, normals, colors, uvs } = this;
    positions[offset] = Math.round(x * POSITION_SCALE);
    positions[offset + 1] = Math.round(y * POSITION_SCALE);
    positions[offset + 2] = Math.round(z * POSITION_SCALE);
    positions[offset + 3] = material;
    normals[offset] = nx * 127;
    normals[offset + 1] = ny * 127;
    normals[offset + 2] = nz * 127;
    normals[offset + 3] = 0;
    colors[offset] = r;
    colors[offset + 1] = g;
    colors[offset + 2] = b;
    colors[offset + 3] = alpha;
    uvs[offset / 2] = Math.max(-32767, Math.min(32767, u * POSITION_SCALE));
    uvs[offset / 2 + 1] = Math.max(-32767, Math.min(32767, v * POSITION_SCALE));
    return this.vertexCount++;
  }
  join(other: TileMeshBuilder) {
    for (; this.capacity < this.vertexCount + other.vertexCount;) {
      this.grow();
    }
    const base = this.vertexCount;
    for (const field of ['positions', 'normals', 'colors', 'uvs'] as const) {
      this[field].set(other[field].subarray(0, other.vertexCount * (field == 'uvs' ? 2 : 4)), base * (field == 'uvs' ? 2 : 4));
    }
    this.vertexCount += other.vertexCount;
    this.put(other.indices.a, other.indices.count, base);
    other.indices.count = 0;
    other.out();
    return this;
  }
  put(source: ArrayLike<number>, count: number, base: number) {
    const indices = this.indices;
    for (; indices.count + count > indices.a.length;) {
      indices.need(count);
    }
    const target = indices.a;
    let cursor = indices.count;
    for (let i = 0; i < count; i++) {
      target[cursor++] = source[i] + base;
    }
    indices.count = cursor;
  }
  add(part: PackedTileMesh) {
    const base = this.vertexCount;
    const count = part.positions.length / 4;
    for (; this.capacity < base + count;) {
      this.grow();
    }
    this.positions.set(part.positions, base * 4);
    this.normals.set(part.normals, base * 4);
    this.colors.set(part.colors, base * 4);
    this.uvs.set(part.uvs, base * 2);
    this.vertexCount += count;
    this.put(part.indices, part.indices.length, base);
  }
  quad(cornerA: number, cornerB: number, cornerC: number, cornerD: number) {
    this.indices.pushTriangle(cornerA, cornerB, cornerC);
    this.indices.pushTriangle(cornerA, cornerC, cornerD);
  }
  out(transfers?: ArrayBuffer[]): PackedTileMesh | null {
    const count = this.vertexCount;
    const { capacity, positions, normals, colors, uvs } = this;
    const isReusable = capacity < 1 << 17 && TileMeshBuilder.free.length < 10;
    const release = () => {
      this.indices.done();
      if (isReusable) {
        TileMeshBuilder.free.push({
          capacity,
          positions,
          normals,
          colors,
          uvs,
        });
      } else {
        for (const array of [positions, normals, colors, uvs]) {
          releaseBuffer(array.buffer);
        }
      }
    };
    if (!this.indices.length) {
      release();
      return null;
    }
    const result = {
      positions: positions.slice(0, count * 4),
      normals: normals.slice(0, count * 4),
      colors: colors.slice(0, count * 4),
      uvs: uvs.slice(0, count * 2),
      indices:
        this.vertexCount > 65535
          ? this.indices.a.slice(0, this.indices.count)
          : new Uint16Array(this.indices.a.subarray(0, this.indices.count)),
    };
    release();
    transfers!.push(result.positions.buffer, result.normals.buffer, result.colors.buffer, result.uvs.buffer, result.indices.buffer);
    return result;
  }
};

export type TileMeshBuilder = InstanceType<typeof TileMeshBuilder>;

/** построитель тайла с двумя слоями, поделённый на части */
export class SubTileMeshBuilder extends TileMeshBuilder {
  /** мелочи, которые вдали не рисуются */
  declare detailIndices?: PooledArray | null;
  fn(draw: () => void) {
    this.detailIndices ??= new PooledArray(Uint32Array, 4096);
    const main = this.indices;
    this.indices = this.detailIndices;
    draw();
    this.detailIndices = this.indices;
    this.indices = main;
  }
  out(transfers?: ArrayBuffer[]) {
    const mainCount = this.indices.count;
    if (this.detailIndices) {
      this.put(this.detailIndices.a, this.detailIndices.count, 0);
      this.detailIndices.done();
      this.detailIndices = null;
    }
    const result = super.out(transfers);
    if (result) {
      result.b = mainCount;
      this.split(result, mainCount);
      transfers!.push(result.blockStarts!.buffer);
    }
    return result;
  }
  split(result: PackedTileMesh, mainCount: number) {
    const indices = result.indices;
    const positions = result.positions;
    const indexCount = indices.length;
    const triangleTile = new Uint8Array(indexCount / 3);
    const starts = new Uint32Array(34);
    const quarterOf = (coordinate: number) => Math.max(0, Math.min(3, ((coordinate / 100 + 250) / 125) | 0));
    let highest = 0;
    for (let i = 0; i < indexCount; i += 3) {
      const vertex = indices[i] * 4;
      const tile = quarterOf(positions[vertex + 2]) * 4 + quarterOf(positions[vertex]);
      triangleTile[i / 3] = tile;
      starts[(i < mainCount ? 0 : 17) + tile + 1] += 3;
      highest = Math.max(highest, positions[vertex + 1]);
    }
    starts[17] = mainCount;
    for (let i = 1; i < 34; i++) {
      if (i != 17) {
        starts[i] += starts[i - 1];
      }
    }
    const cursors = starts.slice();
    const sorted = new (indices.constructor as new (size: number) => PackedTileMesh['indices'])(indexCount);
    for (let i = 0; i < indexCount; i += 3) {
      const bucket = (i < mainCount ? 0 : 17) + triangleTile[i / 3];
      const cursor = cursors[bucket];
      sorted[cursor] = indices[i];
      sorted[cursor + 1] = indices[i + 1];
      sorted[cursor + 2] = indices[i + 2];
      cursors[bucket] = cursor + 3;
    }
    indices.set(sorted);
    releaseBuffer(sorted.buffer);
    result.blockStarts = starts;
    result.top = highest / 100;
  }
  addVertex(x: number, y: number, z: number, material: number, nx: number, ny: number, nz: number, r: number, g: number, b: number, u = 0, v = 0, alpha = 255) {
    const index = super.addVertex(0, 0, 0, material, nx, ny, nz, r, g, b, 0, 0, alpha);
    const { positions, uvs } = this;
    positions[index * 4] = Math.round((x - 250) * 100);
    positions[index * 4 + 1] = Math.round(y * 100);
    positions[index * 4 + 2] = Math.round((z + 250) * 100);
    uvs[index * 2] = Math.max(-32767, Math.min(32767, u * 100));
    uvs[index * 2 + 1] = Math.max(-32767, Math.min(32767, v * 100));
    return index;
  }
}

export const buildingRings = (building: number): number[][] => {
  const buildings = workerCityState.workerCity.buildings;
  const rings: number[][] = [];
  for (let ring = buildings.firstRing[building]; ring < buildings.firstRing[building + 1]; ring++) {
    const points: number[] = [];
    for (let i = buildings.ring[ring]; i < buildings.ring[ring + 1]; i++) {
      points.push(buildings.pointX[i], buildings.pointY[i]);
    }
    rings.push(points);
  }
  return rings;
};

export const roadSegmentsAt = (key: number, unusedX?: number, unusedY?: number) => {
  const segments: number[] = [];
  for (const road of workerCityState.roadsByTileWorkerCity.get(key) || []) {
    if (!(road.roadClass > 5)) {
      for (let i = 0; i < road.points.length - 2; i += 2) {
        segments.push(road.points[i], road.points[i + 1], road.points[i + 2], road.points[i + 3], road.w / 2, road.roadClass);
      }
    }
  }
  return segments;
};

export const nearestRoad = (segments: ArrayLike<number>, x: number, y: number, maxDistance: number): [distance: number, kind: number] | null => {
  let best = maxDistance;
  let bestKind = -1;
  for (let i = 0; i < segments.length; i += 6) {
    const ax = segments[i];
    const ay = segments[i + 1];
    const dx = segments[i + 2] - ax;
    const dy = segments[i + 3] - ay;
    let t = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy + 0.000001);
    t = t < 0 ? 0 : t > 1 ? 1 : t;
    const distance = vectorLength(ax + dx * t - x, ay + dy * t - y) - segments[i + 4];
    if (distance < best) {
      best = distance;
      bestKind = segments[i + 5];
    }
  }
  return bestKind < 0 ? null : [best, bestKind];
};
