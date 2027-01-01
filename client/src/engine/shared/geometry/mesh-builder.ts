import { vectorLength } from '../math/vector-length.ts';
import { releaseBuffer } from './mesh-unpack.ts';
import { addCapital, addColumnShaft, addHorse, addLion, addRoofFigure, addSphinx, addStatue } from '../landmarks/statues.ts';
import type { Flag } from '../math/scalar.ts';
import type { Vec3 } from '../math/vec3.ts';
import type { Vec2 } from '../math/vec3.ts';
import type { StatueOptions } from '../landmarks/statues/kit.ts';

/** рисует пролёт решётки между двумя краями */
export type LatticePanelDrawer = (
  builder: MeshBuilder,
  leftX: number,
  rightX: number,
  baseY: number,
  z: number,
  height: number,
  patternIndex?: number,
  color?: Color,
) => void;

/** цвет: красный, зелёный, синий от 0 до 255 */
export type Color = number[];

/** тело вращения: профиль [радиус, высота][] крутится вокруг оси */
export interface LatheOptions {
  segments?: number;
  scaleX?: number;
  scaleZ?: number;
  startAngle?: number;
  arc?: number;
  twist?: number;
  alpha?: number;
  flat?: Flag;
  hard?: Flag;
  uv?: 'turn';
  uRepeats?: number;
  vRepeats?: number;
  /** сюда складываются номера первых вершин колец */
  ringStarts?: number[];
}

export interface OnionOptions extends LatheOptions {
  withoutCross?: Flag;
}

/** труба по сечениям [x, y, z, радиус, второй радиус][] */
export interface TubeOptions {
  segments?: number;
  /** промежуточных сечений между заданными */
  sub?: number;
  open?: Flag;
  uRepeats?: number;
  referenceAxis?: number[];
}

export interface HullOptions {
  belowWaterlineColor?: Color;
  deck?: Color;
}

export interface ArchOptions {
  in?: Color;
  trimColor?: Color;
}

/** готовая сетка в массивах своего размера */
export interface PackedGeometry {
  positions: Float32Array<ArrayBuffer>;
  normals: Int8Array<ArrayBuffer>;
  colors: Uint8Array<ArrayBuffer>;
  uvs: Float32Array<ArrayBuffer>;
  indices: Uint32Array<ArrayBuffer>;
}

/** параметры функции(сетка, ...) без самой сетки */
type AfterMesh<Build> = Build extends (mesh: MeshBuilder, ...rest: infer Rest) => unknown ? Rest : never;

class IndexBuffer {
  declare a: Uint32Array<ArrayBuffer>;
  declare length: number;
  declare farIndices: IndexBuffer | null;
  declare isMuted: number;
  declare all: number;
  declare isOutOfRange?: boolean;
  constructor() {
    this.a = new Uint32Array(4096);
    this.length = 0;
    this.farIndices = null;
    this.isMuted = this.all = 0;
  }
  push(...indices: number[]) {
    if (!this.isOutOfRange) {
      if (this.farIndices && !this.isMuted) {
        this.farIndices.push(...indices);
      }
      if (this.length + indices.length > this.a.length) {
        const grown = new Uint32Array(this.a.length * 2);
        grown.set(this.a);
        this.a = grown;
      }
      for (let i = 0; i < indices.length; i++) {
        this.a[this.length++] = indices[i];
      }
    }
  }
}

const isTinyBox = (sizeX: number, sizeY: number, sizeZ: number) => {
  const largest = Math.max(sizeX, sizeY, sizeZ);
  const smallest = Math.min(sizeX, sizeY, sizeZ);
  const middle = sizeX + sizeY + sizeZ - largest - smallest;
  const lowFactor = +MeshBuilder.farDetailFactor;
  return largest < 1.2 * lowFactor || (middle < 0.35 * lowFactor && largest < 5 * lowFactor) || (middle < 0.16 * lowFactor && largest < 20);
};

/** построитель сетки: бруски, тела вращения, трубы, колонны, арки */
export const MeshBuilder = class MeshBuilderClass {
  declare positions: Float32Array<ArrayBuffer>;
  declare normals: Int8Array<ArrayBuffer>;
  declare colors: Uint8Array<ArrayBuffer>;
  declare uvs: Float32Array<ArrayBuffer>;
  declare indices: IndexBuffer;
  declare vertexCount: number;
  /** отрезки препятствий [x0, y0, x1, y1] */
  declare solids: number[][];
  declare originX: number;
  declare originY: number;
  declare a: number;
  declare cosAngle: number;
  declare sinAngle: number;
  declare isOutOfRange: boolean;
  /** строить только в круге [x, y, радиус] */
  /** решётка ограды, её подставляет страница перед сборкой деталей */
  declare buildLatticePanel?: LatticePanelDrawer;
  declare static near: number[] | null;
  /** множитель упрощения дальней сетки, false: дальняя не строится */
  declare static farDetailFactor: number | false;
  declare static cap: number;
  /** зовётся, когда вершин больше cap */
  declare static big: ((mesh: MeshBuilderClass) => void) | null;
  constructor() {
    this.positions = new Float32Array(4096);
    this.normals = new Int8Array(4096);
    this.colors = new Uint8Array(4096);
    this.uvs = new Float32Array(2048);
    this.indices = new IndexBuffer();
    if (MeshBuilderClass.farDetailFactor) {
      this.indices.farIndices = new IndexBuffer();
    }
    this.vertexCount = 0;
    this.solids = [];
    this.at(0, 0, 0);
  }
  at(x: number, y: number, degrees = 0): this {
    if (this.vertexCount > MeshBuilderClass.cap) {
      MeshBuilderClass.big!(this);
    }
    const nearLimit = MeshBuilderClass.near;
    this.indices.isOutOfRange = this.isOutOfRange =
      !!nearLimit && (x || y) !== 0 && vectorLength(x - nearLimit[0], y - nearLimit[1]) > nearLimit[2];
    this.originX = x;
    this.originY = y;
    this.a = (degrees * Math.PI) / 180;
    this.cosAngle = Math.cos(this.a);
    this.sinAngle = Math.sin(this.a);
    return this;
  }
  w(localX: number, localY: number) {
    return [
      this.originX + localX * this.cosAngle + localY * this.sinAngle,
      -this.originY - localX * this.sinAngle + localY * this.cosAngle,
    ];
  }
  addVertex(x: number, y: number, z: number, nx: number, ny: number, nz: number, material: number, color: Color, u: number, v: number, alpha = 255) {
    if (this.isOutOfRange) {
      return 0;
    }
    const offset = this.vertexCount * 4;
    if (offset == this.positions.length) {
      for (const key of ['positions', 'normals', 'colors', 'uvs'] as const) {
        const source = this[key];
        const grown = new (source.constructor as Float32ArrayConstructor)(source.length * 2);
        grown.set(source);
        (this as Record<typeof key, unknown>)[key] = grown;
      }
    }
    const { positions, normals, colors, uvs, cosAngle: cosA, sinAngle: sinA } = this;
    const normalLength = vectorLength(nx, ny, nz) || 1;
    positions[offset] = this.originX + x * cosA + z * sinA;
    positions[offset + 1] = y;
    positions[offset + 2] = -this.originY - x * sinA + z * cosA;
    positions[offset + 3] = material;
    normals[offset] = ((nx * cosA + nz * sinA) / normalLength) * 127;
    normals[offset + 1] = (ny / normalLength) * 127;
    normals[offset + 2] = ((-nx * sinA + nz * cosA) / normalLength) * 127;
    colors[offset] = color[0];
    colors[offset + 1] = color[1];
    colors[offset + 2] = color[2];
    colors[offset + 3] = alpha;
    uvs[offset / 2] = u;
    uvs[offset / 2 + 1] = v;
    return this.vertexCount++;
  }
  addQuad(a: number, b: number, c: number, d: number) {
    const indices = this.indices;
    if (indices.farIndices && !indices.isMuted && !indices.all && !this.isOutOfRange) {
      const positions = this.positions;
      const edgeLength = (from: number, to: number) =>
        vectorLength(
          positions[from * 4] - positions[to * 4],
          positions[from * 4 + 1] - positions[to * 4 + 1],
          positions[from * 4 + 2] - positions[to * 4 + 2],
        );
      if (Math.max(edgeLength(a, b), edgeLength(b, c)) < 0.5) {
        indices.isMuted = 1;
        indices.push(a, b, c, a, c, d);
        indices.isMuted = 0;
        return;
      }
    }
    indices.push(a, b, c, a, c, d);
  }
  mute(build: () => void): this {
    const indices = this.indices;
    const wasMuted = indices.isMuted;
    indices.isMuted = 1;
    build();
    indices.isMuted = wasMuted;
    return this;
  }
  post(firstVertex: number): void {
    const { indices, positions } = this;
    const farIndices = indices.farIndices;
    if (!farIndices || indices.isMuted || indices.isOutOfRange || this.isOutOfRange || this.vertexCount <= firstVertex) {
      return;
    }
    let minX = 1000000000;
    let minY = 1000000000;
    let minZ = 1000000000;
    let maxX = -1000000000;
    let maxY = -1000000000;
    let maxZ = -1000000000;
    for (let offset = firstVertex * 4; offset < this.vertexCount * 4; offset += 4) {
      minX = Math.min(minX, positions[offset]);
      maxX = Math.max(maxX, positions[offset]);
      minY = Math.min(minY, positions[offset + 1]);
      maxY = Math.max(maxY, positions[offset + 1]);
      minZ = Math.min(minZ, positions[offset + 2]);
      maxZ = Math.max(maxZ, positions[offset + 2]);
    }
    if (Math.max(maxX - minX, maxY - minY, maxZ - minZ) < 1.6) {
      return;
    }
    const material = positions[firstVertex * 4 + 3];
    const color = this.colors.subarray(firstVertex * 4, firstVertex * 4 + 3);
    const midX = (minX + maxX) / 2;
    const midZ = (minZ + maxZ) / 2;
    const halfX = (maxX - minX) * 0.32;
    const halfZ = (maxZ - minZ) * 0.32;
    const relX = midX - this.originX;
    const relZ = midZ + this.originY;
    const localX = relX * this.cosAngle - relZ * this.sinAngle;
    const localZ = relX * this.sinAngle + relZ * this.cosAngle;
    const toLocal = (x: number, z: number) => [x * this.cosAngle - z * this.sinAngle, x * this.sinAngle + z * this.cosAngle];
    const boxCorner = (signX: number, signZ: number, isTop: number, faceX: number, faceY: number, faceZ: number) => {
      const taper = isTop ? 0.7 : 1;
      const [shiftX, shiftZ] = toLocal(signX * halfX * taper, signZ * halfZ * taper);
      const [normalX, normalZ] = toLocal(faceX, faceZ);
      return this.addVertex(
        localX + shiftX,
        isTop ? maxY - (maxY - minY) * 0.04 : minY,
        localZ + shiftZ,
        normalX,
        faceY,
        normalZ,
        material,
        [color[0], color[1], color[2]],
        0,
        isTop,
      );
    };
    for (const [signAx, signAz, signBx, signBz] of [
      [-1, 1, 1, 1],
      [1, 1, 1, -1],
      [1, -1, -1, -1],
      [-1, -1, -1, 1],
    ]) {
      const sideNx = (signAx + signBx) / 2;
      const sideNz = (signAz + signBz) / 2;
      const corners = [
        boxCorner(signAx, signAz, 0, sideNx, 0, sideNz),
        boxCorner(signBx, signBz, 0, sideNx, 0, sideNz),
        boxCorner(signBx, signBz, 1, sideNx, 0, sideNz),
        boxCorner(signAx, signAz, 1, sideNx, 0, sideNz),
      ];
      farIndices.push(corners[0], corners[1], corners[2], corners[0], corners[2], corners[3]);
    }
    const roof = [boxCorner(-1, 1, 1, 0, 1, 0), boxCorner(1, 1, 1, 0, 1, 0), boxCorner(1, -1, 1, 0, 1, 0), boxCorner(-1, -1, 1, 0, 1, 0)];
    farIndices.push(roof[0], roof[1], roof[2], roof[0], roof[2], roof[3]);
  }
  solid(x: number, y: number, width: number, depth: number): this {
    const corners = [
      [-width / 2, -depth / 2],
      [width / 2, -depth / 2],
      [width / 2, depth / 2],
      [-width / 2, depth / 2],
    ].map(([dx, dy]) => this.w(x + dx, y + dy));
    for (let i = 0; i < 4; i++) {
      const next = (i + 1) % 4;
      this.solids.push([corners[i][0], -corners[i][1], corners[next][0], -corners[next][1]]);
    }
    return this;
  }
  round(x: number, y: number, radius: number): this {
    let previous: number[] | null = null;
    for (let i = 0; i <= 12; i++) {
      const angle = (i * Math.PI) / 6;
      const point = this.w(x + Math.cos(angle) * radius, y + Math.sin(angle) * radius);
      if (previous) {
        this.solids.push([previous[0], -previous[1], point[0], -point[1]]);
      }
      previous = point;
    }
    return this;
  }
  box(x: number, y: number, z: number, width: number, height: number, depth: number, material: number, color: number[], alpha?: number): this {
    if (this.isOutOfRange) {
      return this;
    }
    if (this.indices.farIndices && !this.indices.isMuted && isTinyBox(width, height, depth)) {
      return this.mute(() => this.box(x, y, z, width, height, depth, material, color, alpha));
    }
    const halfWidth = width / 2;
    const halfDepth = depth / 2;
    const sides = [
      [0, 0, 1, width],
      [0, 0, -1, width],
      [1, 0, 0, depth],
      [-1, 0, 0, depth],
    ];
    for (const [nx, , nz, sideWidth] of sides) {
      const tangentX = nz;
      const tangentZ = -nx;
      const offsetX = nx * halfWidth + nz * 0;
      const offsetZ = nz * halfDepth;
      const halfSide = sideWidth / 2;
      const corner = (along: number, up: number) =>
        this.addVertex(
          x + nx * halfWidth + tangentX * along * halfSide,
          y + up * height,
          z + nz * halfDepth + tangentZ * along * halfSide,
          nx,
          0,
          nz,
          material,
          color,
          (along + 1) * halfSide,
          up * height,
          alpha,
        );
      this.addQuad(corner(-1, 0), corner(1, 0), corner(1, 1), corner(-1, 1));
    }
    const topCorner = (signX: number, signZ: number) =>
      this.addVertex(
        x + signX * halfWidth,
        y + height,
        z + signZ * halfDepth,
        0,
        1,
        0,
        material,
        color,
        signX * halfWidth,
        signZ * halfDepth,
        alpha,
      );
    this.addQuad(topCorner(-1, 1), topCorner(1, 1), topCorner(1, -1), topCorner(-1, -1));
    if (y > 1.5 && width > 1.2 && depth > 1.2) {
      const bottomCorner = (signX: number, signZ: number) =>
        this.addVertex(
          x + signX * halfWidth,
          y,
          z + signZ * halfDepth,
          0,
          -1,
          0,
          material,
          color,
          signX * halfWidth,
          signZ * halfDepth,
          alpha,
        );
      this.addQuad(bottomCorner(-1, -1), bottomCorner(1, -1), bottomCorner(1, 1), bottomCorner(-1, 1));
    }
    return this;
  }
  lathe(x: number, y: number, z: number, profile: number[][], material: number, color: number[], options: LatheOptions = {}): this {
    if (this.isOutOfRange) {
      return this;
    }
    if (this.indices.farIndices && !this.indices.isMuted) {
      const segments = options.segments || 24;
      const ringStarts: number[] = [];
      this.mute(() =>
        this.lathe(x, y, z, profile, material, color, {
          ...options,
          ringStarts,
        }),
      );
      const widestScale = Math.max(options.scaleX || 1, options.scaleZ || 1);
      let maxRadius = 0;
      let minY = 1000000000;
      let maxY = -1000000000;
      for (const [radius, height] of profile) {
        maxRadius = Math.max(maxRadius, radius * widestScale);
        minY = Math.min(minY, height);
        maxY = Math.max(maxY, height);
      }
      if (Math.max(maxRadius * 2, maxY - minY) < 1.4 || maxRadius < 0.13 || (maxRadius < 0.3 && maxY - minY < 4) || !ringStarts.length) {
        return this;
      }
      const tolerance = Math.min(0.3, Math.max(0.1, maxRadius * 0.2));
      const keptRings = [0];
      const simplifyProfile = (from: number, to: number) => {
        let worst = tolerance;
        let worstIndex = -1;
        const [fromRadius, fromY] = profile[from];
        const [toRadius, toY] = profile[to];
        const dr = (toRadius - fromRadius) * widestScale;
        const dy = toY - fromY;
        const chordLength = vectorLength(dr, dy) || 1;
        for (let i = from + 1; i < to; i++) {
          const deviation = Math.abs((profile[i][0] - fromRadius) * widestScale * dy - (profile[i][1] - fromY) * dr) / chordLength;
          if (deviation > worst) {
            worst = deviation;
            worstIndex = i;
          }
        }
        if (worstIndex > 0) {
          simplifyProfile(from, worstIndex);
          simplifyProfile(worstIndex, to);
        } else {
          keptRings.push(to);
        }
      };
      simplifyProfile(0, profile.length - 1);
      const farSegments = Math.min(
        segments,
        Math.max(
          options.arc ? 2 : 4,
          Math.round(((maxRadius > 12 ? 20 : maxRadius > 5 ? 12 : maxRadius > 1.5 ? 8 : 6) * (options.arc || 6.2832)) / 6.2832),
        ),
      );
      const farIndices = this.indices.farIndices;
      for (let k = 0; k < keptRings.length - 1; k++) {
        let first = keptRings[k];
        let last = keptRings[k + 1] - 1;
        for (; first <= last && ringStarts[first] === undefined;) {
          first++;
        }
        for (; last >= first && ringStarts[last] === undefined;) {
          last--;
        }
        if (first > last) {
          continue;
        }
        const startBase = ringStarts[first];
        const endBase = ringStarts[last];
        for (let s = 0; s < farSegments; s++) {
          const fromSegment = Math.round((s * segments) / farSegments);
          const toSegment = Math.round(((s + 1) * segments) / farSegments);
          const corners = options.flat
            ? [
                startBase + fromSegment * 4,
                startBase + (toSegment - 1) * 4 + 1,
                endBase + (toSegment - 1) * 4 + 2,
                endBase + fromSegment * 4 + 3,
              ]
            : [startBase + fromSegment * 2, startBase + toSegment * 2, endBase + toSegment * 2 + 1, endBase + fromSegment * 2 + 1];
          farIndices.push(corners[0], corners[1], corners[2], corners[0], corners[2], corners[3]);
        }
      }
      return this;
    }
    const segments = options.segments || 24;
    const scaleX = options.scaleX || 1;
    const scaleZ = options.scaleZ || 1;
    const startAngle = options.startAngle || 0;
    const alpha = options.alpha ?? 255;
    const arc = options.arc || Math.PI * 2;
    const twist = options.twist || 0;
    for (let ring = 0; ring < profile.length - 1; ring++) {
      const [radius0, y0] = profile[ring];
      const [radius1, y1] = profile[ring + 1];
      if (radius0 == radius1 && y0 == y1) {
        continue;
      }
      if (options.ringStarts) {
        options.ringStarts[ring] = this.vertexCount;
      }
      const rise = y1 - y0;
      const inset = radius0 - radius1;
      const previousSlope =
        ring > 0 && !options.hard ? [profile[ring][1] - profile[ring - 1][1], profile[ring - 1][0] - profile[ring][0]] : null;
      const nextSlope =
        ring < profile.length - 2 && !options.hard
          ? [profile[ring + 2][1] - profile[ring + 1][1], profile[ring + 1][0] - profile[ring + 2][0]]
          : null;
      const smoothNormal = (neighbour: number[] | null) => {
        if (!neighbour) {
          return [rise, inset];
        }
        const slopeLength = vectorLength(rise, inset);
        const otherLength = vectorLength(...(neighbour as Vec2)) || 1;
        return (rise * neighbour[0] + inset * neighbour[1]) / slopeLength / otherLength > 0.6
          ? [rise / slopeLength + neighbour[0] / otherLength, inset / slopeLength + neighbour[1] / otherLength]
          : [rise, inset];
      };
      const lowerNormal = smoothNormal(previousSlope);
      const upperNormal = smoothNormal(nextSlope);
      let previousColumn: number[] | null = null;
      for (let s = 0; s <= segments; s++) {
        const t = s / segments;
        const angle0 = startAngle + t * arc + twist * y0;
        const angle1 = startAngle + t * arc + twist * y1;
        const cos0 = Math.cos(angle0);
        const sin0 = Math.sin(angle0);
        const cos1 = Math.cos(angle1);
        const sin1 = Math.sin(angle1);
        const _flatNormal = options.flat
          ? (() => {
              const middle = startAngle + ((Math.floor(Math.min(s, segments - 1)) + 0.5) / segments) * arc;
              return [Math.cos(middle), Math.sin(middle)];
            })()
          : null;
        const uv =
          options.uv === 'turn'
            ? [
                t * (options.uRepeats || 8),
                (ring / (profile.length - 1)) * (options.vRepeats || 1),
                t * (options.uRepeats || 8),
                ((ring + 1) / (profile.length - 1)) * (options.vRepeats || 1),
              ]
            : [t * arc * Math.max(radius0, radius1, 0.1), y0, t * arc * Math.max(radius0, radius1, 0.1), y1];
        if (options.flat && s < segments) {
          const middle = startAngle + ((s + 0.5) / segments) * arc;
          const faceX = Math.cos(middle + twist * y0);
          const faceZ = Math.sin(middle + twist * y0);
          const nextAngle0 = startAngle + ((s + 1) / segments) * arc + twist * y0;
          const nextAngle1 = startAngle + ((s + 1) / segments) * arc + twist * y1;
          const faceWidth = 2 * Math.max(radius0, radius1) * Math.sin(arc / segments / 2);
          this.addQuad(
            this.addVertex(
              x + radius0 * cos0 * scaleX,
              y + y0,
              z + radius0 * sin0 * scaleZ,
              faceX * rise,
              inset,
              faceZ * rise,
              material,
              color,
              s * faceWidth,
              y0,
              alpha,
            ),
            this.addVertex(
              x + radius0 * Math.cos(nextAngle0) * scaleX,
              y + y0,
              z + radius0 * Math.sin(nextAngle0) * scaleZ,
              faceX * rise,
              inset,
              faceZ * rise,
              material,
              color,
              (s + 1) * faceWidth,
              y0,
              alpha,
            ),
            this.addVertex(
              x + radius1 * Math.cos(nextAngle1) * scaleX,
              y + y1,
              z + radius1 * Math.sin(nextAngle1) * scaleZ,
              faceX * rise,
              inset,
              faceZ * rise,
              material,
              color,
              (s + 1) * faceWidth,
              y1,
              alpha,
            ),
            this.addVertex(
              x + radius1 * cos1 * scaleX,
              y + y1,
              z + radius1 * sin1 * scaleZ,
              faceX * rise,
              inset,
              faceZ * rise,
              material,
              color,
              s * faceWidth,
              y1,
              alpha,
            ),
          );
        } else if (!options.flat) {
          const column = [
            this.addVertex(
              x + radius0 * cos0 * scaleX,
              y + y0,
              z + radius0 * sin0 * scaleZ,
              (cos0 * lowerNormal[0]) / scaleX,
              lowerNormal[1],
              (sin0 * lowerNormal[0]) / scaleZ,
              material,
              color,
              uv[0],
              uv[1],
              alpha,
            ),
            this.addVertex(
              x + radius1 * cos1 * scaleX,
              y + y1,
              z + radius1 * sin1 * scaleZ,
              (cos1 * upperNormal[0]) / scaleX,
              upperNormal[1],
              (sin1 * upperNormal[0]) / scaleZ,
              material,
              color,
              uv[2],
              uv[3],
              alpha,
            ),
          ];
          if (previousColumn) {
            this.addQuad(previousColumn[0], column[0], column[1], previousColumn[1]);
          }
          previousColumn = column;
        }
      }
    }
    return this;
  }
  addPediment(x: number, y: number, z: number, width: number, rise: number, depth: number, material: number, color: Color, turn = 0): this {
    if (this.indices.farIndices && !this.indices.isMuted && width < 2.5 && !this.isOutOfRange) {
      return this.mute(() => this.addPediment(x, y, z, width, rise, depth, material, color, turn));
    }
    const cosTurn = Math.cos(turn);
    const sinTurn = Math.sin(turn);
    const place = (a: number, b: number) => [x + a * cosTurn + b * sinTurn, z - a * sinTurn + b * cosTurn];
    const rotate = (a: number, b: number) => [a * cosTurn + b * sinTurn, -a * sinTurn + b * cosTurn];
    for (const side of [1, -1]) {
      const [normalX, normalZ] = rotate(0, side);
      const triangle = [
        [-width / 2, 0],
        [width / 2, 0],
        [0, rise],
      ].map(([dx, dy]) => {
        const [px, pz] = place(dx, (side * depth) / 2);
        return this.addVertex(px, y + dy, pz, normalX, 0, normalZ, material, color, dx, dy);
      });
      this.indices.push(...triangle);
    }
    for (const side of [1, -1]) {
      const [normalX, normalZ] = rotate(side * rise, 0);
      const normal: Vec3 = [normalX, width / 2, normalZ];
      const slope: number[] = [
        [(side * width) / 2, 0, 1],
        [0, rise, 1],
        [0, rise, -1],
        [(side * width) / 2, 0, -1],
      ].map(([dx, dy, depthSign]) => {
        const [px, pz] = place(dx * 1.03, ((depthSign * depth) / 2) * 1.03);
        return this.addVertex(px, y + dy + 0.15, pz, ...normal, 3, [120, 124, 122], (depthSign * depth) / 2, dy);
      });
      this.addQuad(...(slope as [number, number, number, number]));
    }
    return this;
  }
  col(x: number, y: number, z: number, radius: number, height: number, material = 16, color = [214, 206, 190]): this {
    return this.lathe(
      x,
      y,
      z,
      [
        [radius * 1.35, 0],
        [radius * 1.35, radius * 0.5],
        [radius * 1.05, radius * 0.8],
        [radius, radius * 1.1],
        [radius * 0.98, height * 0.4],
        [radius * 0.84, height - radius * 2.2],
        [radius * 1, height - radius * 1.7],
        [radius * 1.35, height - radius * 0.35],
        [radius * 1.35, height],
      ],
      material,
      color,
      {
        segments: 12,
      },
    );
  }
  cols(x0: number, z0: number, x1: number, z1: number, count: number, y: number, radius: number, height: number, material: number, color: Color): this {
    for (let i = 0; i < count; i++) {
      const t = count > 1 ? i / (count - 1) : 0.5;
      this.col(x0 + (x1 - x0) * t, y, z0 + (z1 - z0) * t, radius, height, material, color);
    }
    return this;
  }
  dome(x: number, y: number, z: number, radius: number, height: number, material: number, color: number[], options: LatheOptions = {}): this {
    const profile = [];
    for (let i = 0; i <= 12; i++) {
      const angle = ((i / 12) * Math.PI) / 2;
      profile.push([Math.cos(angle) * radius + 0.001, Math.sin(angle) * height]);
    }
    return this.lathe(x, y, z, profile, material, color, {
      segments: options.segments || 32,
      ...options,
    });
  }
  onion(x: number, y: number, z: number, radius: number, height: number, material: number, color: number[], options: OnionOptions = {}): this {
    const profile = [
      [0.72, 0],
      [0.86, 0.05],
      [0.98, 0.12],
      [1.04, 0.2],
      [1.03, 0.28],
      [0.93, 0.38],
      [0.74, 0.48],
      [0.5, 0.58],
      [0.3, 0.67],
      [0.17, 0.77],
      [0.08, 0.88],
      [0.03, 1],
    ].map(([radiusShare, heightShare]) => [radiusShare * radius, heightShare * height]);
    this.lathe(x, y, z, profile, material, color, {
      segments: options.segments || 24,
      ...options,
    });
    return options.withoutCross ? this : this.cross(x, y + height, z, radius * 0.75);
  }
  cross(x: number, y: number, z: number, size: number): this {
    size = Math.max(0.7, size);
    const gold = [255, 190, 70];
    this.lathe(
      x,
      y - 0.1,
      z,
      [
        [0.01, 0],
        [size * 0.13, size * 0.13],
        [0.01, size * 0.26],
      ],
      11,
      gold,
      {
        segments: 8,
      },
    );
    this.box(x, y, z, size * 0.07, size * 1.5, size * 0.07, 11, gold);
    this.box(x, y + size * 0.95, z, size * 0.8, size * 0.07, size * 0.07, 11, gold);
    this.box(x, y + size * 1.2, z, size * 0.4, size * 0.06, size * 0.06, 11, gold);
    return this;
  }
  man(x: number, baseY: number, z: number, scale: number, material = 23, color = [78, 86, 74], options: StatueOptions = {}): MeshBuilder {
    return this.isOutOfRange ? this : addRoofFigure(this, x, baseY, z, scale, material, color, Math.round(x * 3 + z) & 1, options);
  }
  face(corners: number[][], outward: number[], material: number, color: Color): this {
    if (this.isOutOfRange) {
      return this;
    }
    const edgeU = corners[1].map((coord: number, axis: number) => coord - corners[0][axis]);
    const edgeV = corners[3].map((coord: number, axis: number) => coord - corners[0][axis]);
    let normal = [
      edgeU[1] * edgeV[2] - edgeU[2] * edgeV[1],
      edgeU[2] * edgeV[0] - edgeU[0] * edgeV[2],
      edgeU[0] * edgeV[1] - edgeU[1] * edgeV[0],
    ];
    const normalLength = vectorLength(...(normal as Vec3)) || 1;
    normal = normal.map((component) => component / normalLength);
    if (normal[0] * outward[0] + normal[1] * outward[1] + normal[2] * outward[2] < 0) {
      corners = [corners[1], corners[0], corners[3], corners[2]];
      normal = normal.map((component) => -component);
    }
    const width = vectorLength(...(edgeU as Vec3));
    const height = vectorLength(...(edgeV as Vec3));
    this.addQuad(
      this.addVertex(...(corners[0] as Vec3), ...(normal as Vec3), material, color, 0, 0),
      this.addVertex(...(corners[1] as Vec3), ...(normal as Vec3), material, color, width, 0),
      this.addVertex(...(corners[2] as Vec3), ...(normal as Vec3), material, color, width, height),
      this.addVertex(...(corners[3] as Vec3), ...(normal as Vec3), material, color, 0, height),
    );
    return this;
  }
  beam(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, halfX0: number, halfZ0: number, halfX1: number, halfZ1: number, material: number, color: Color): this {
    const sectionCorners = (x: number, y: number, z: number, halfX: number, halfZ: number) => [
      [x - halfX, y, z - halfZ],
      [x + halfX, y, z - halfZ],
      [x + halfX, y, z + halfZ],
      [x - halfX, y, z + halfZ],
    ];
    const bottom = sectionCorners(x0, y0, z0, halfX0, halfZ0);
    const topSection = sectionCorners(x1, y1, z1, halfX1, halfZ1);
    const sideNormals = [
      [0, 0, -1],
      [1, 0, 0],
      [0, 0, 1],
      [-1, 0, 0],
    ];
    for (let i = 0; i < 4; i++) {
      const next = (i + 1) & 3;
      this.face([bottom[i], bottom[next], topSection[next], topSection[i]], sideNormals[i], material, color);
    }
    return this.face(topSection, [0, 1, 0], material, color);
  }
  plate(corners: number[][], material: number, color: number[]): this {
    const edgeU = [0, 1, 2].map((axis) => corners[1][axis] - corners[0][axis]);
    const edgeV = [0, 1, 2].map((axis) => corners[3][axis] - corners[0][axis]);
    const normal = [
      edgeU[1] * edgeV[2] - edgeU[2] * edgeV[1],
      edgeU[2] * edgeV[0] - edgeU[0] * edgeV[2],
      edgeU[0] * edgeV[1] - edgeU[1] * edgeV[0],
    ];
    return this.face(corners, normal, material, color).face(
      corners,
      normal.map((component) => -component),
      material,
      color,
    );
  }
  plane(liveryColor: number[]): this {
    const white = [232, 235, 238];
    const grey = [176, 182, 188];
    this.tube(
      [
        [18.6, 3.1, 0, 0.3, 0.3],
        [17.2, 3.3, 0, 1.15, 1.15],
        [13.8, 3.6, 0, 1.95, 1.95],
        [2, 3.6, 0, 1.98, 1.98],
        [-9, 3.7, 0, 1.95, 1.95],
        [-14.5, 4.4, 0, 1.15, 1.15],
        [-18.6, 4.9, 0, 0.25, 0.3],
      ],
      17,
      white,
      {
        segments: 14,
      },
    );
    this.box(2, 4, 0, 22, 0.34, 3.97, 18, [44, 54, 66]).box(16.2, 3.95, 0, 1.5, 0.55, 1.9, 18, [30, 36, 44]);
    for (const side of [1, -1]) {
      this.plate(
        [
          [4, 2.5, side * 1.2],
          [-3.6, 2.5, side * 1.2],
          [-6.9, 4.1, side * 17],
          [-5.3, 4.1, side * 17],
        ],
        17,
        grey,
      )
        .plate(
          [
            [-5.2, 4.1, side * 17],
            [-7, 4.1, side * 17],
            [-7.8, 6.2, side * 17.4],
            [-6.9, 6.2, side * 17.4],
          ],
          17,
          liveryColor,
        )
        .plate(
          [
            [-14.2, 4.7, side * 0.6],
            [-17.6, 4.7, side * 0.6],
            [-19, 5.2, side * 6.2],
            [-17.6, 5.2, side * 6.2],
          ],
          17,
          grey,
        )
        .tube(
          [
            [4.6, 1.7, side * 5.6, 1.05, 1.05],
            [3, 1.7, side * 5.6, 1.2, 1.2],
            [0.6, 1.8, side * 5.6, 0.75, 0.75],
          ],
          17,
          white,
          {
            segments: 12,
          },
        )
        .ball(4.5, 1.7, side * 5.6, 0.12, 0.9, 0.9, 17, [40, 44, 50], 10)
        .box(-1.6, 0, side * 3.4, 1.1, 1.1, 0.5, 17, [34, 34, 36])
        .box(-1.6, 1, side * 3.4, 0.3, 1.6, 0.3, 17, grey)
        .box(0.1, 2.1, side * 5.6, 3.2, 0.85, 0.28, 17, grey);
    }
    this.plate(
      [
        [-12.2, 5.3, 0],
        [-17.8, 5.1, 0],
        [-19.6, 11.6, 0],
        [-17.2, 11.6, 0],
      ],
      17,
      liveryColor,
    )
      .box(13.2, 0, 0, 0.7, 0.8, 0.5, 17, [34, 34, 36])
      .box(13.2, 0.7, 0, 0.25, 1.4, 0.25, 17, grey);
    return this.solid(0, 0, 34, 4);
  }
  bar(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, radius: number, material: number, color: number[], endRadius?: number): this {
    if (this.isOutOfRange) {
      return this;
    }
    if (this.indices.farIndices && !this.indices.isMuted) {
      const firstVertex = this.vertexCount;
      const barLength = vectorLength(x1 - x0, y1 - y0, z1 - z0);
      const thickest = Math.max(radius, endRadius || 0);
      this.mute(() => this.bar(x0, y0, z0, x1, y1, z1, radius, material, color, endRadius));
      if (barLength > 1.5 && (thickest > 0.14 || (thickest > 0.07 && barLength > 8)) && this.vertexCount > firstVertex) {
        for (let k = 0; k < 8; k += 2) {
          this.indices.farIndices.push(
            firstVertex + k * 2,
            firstVertex + k * 2 + 4,
            firstVertex + k * 2 + 5,
            firstVertex + k * 2,
            firstVertex + k * 2 + 5,
            firstVertex + k * 2 + 1,
          );
        }
      }
      return this;
    }
    const dx = x1 - x0;
    const dy = y1 - y0;
    const dz = z1 - z0;
    const barLength = vectorLength(dx, dy, dz) || 1;
    const axis = [dx / barLength, dy / barLength, dz / barLength];
    const helper = Math.abs(axis[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0];
    const side: Vec3 = [
      axis[1] * helper[2] - axis[2] * helper[1],
      axis[2] * helper[0] - axis[0] * helper[2],
      axis[0] * helper[1] - axis[1] * helper[0],
    ];
    const sideLength = vectorLength(...side);
    side[0] /= sideLength;
    side[1] /= sideLength;
    side[2] /= sideLength;
    const up = [axis[1] * side[2] - axis[2] * side[1], axis[2] * side[0] - axis[0] * side[2], axis[0] * side[1] - axis[1] * side[0]];
    let previous: number[] | null = null;
    endRadius = endRadius ?? radius;
    for (let k = 0; k <= 8; k++) {
      const angle = (k * Math.PI) / 4;
      const normal = [0, 1, 2].map((component) => side[component] * Math.cos(angle) + up[component] * Math.sin(angle));
      const pair = [
        this.addVertex(x0 + normal[0] * radius, y0 + normal[1] * radius, z0 + normal[2] * radius, ...(normal as Vec3), material, color, k * 0.2, 0),
        this.addVertex(
          x1 + normal[0] * endRadius,
          y1 + normal[1] * endRadius,
          z1 + normal[2] * endRadius,
          ...(normal as Vec3),
          material,
          color,
          k * 0.2,
          barLength,
        ),
      ];
      if (previous) {
        this.addQuad(previous[0], pair[0], pair[1], previous[1]);
      }
      previous = pair;
    }
    return this;
  }
  ball(x: number, y: number, z: number, radiusX: number, radiusY: number, radiusZ: number, material: number, color: number[], segments = 14): this {
    const profile = [];
    for (let i = 0; i <= 10; i++) {
      const angle = -Math.PI / 2 + (i / 10) * Math.PI;
      profile.push([Math.cos(angle) + 0.0005, Math.sin(angle) * radiusY]);
    }
    return this.lathe(x, y, z, profile, material, color, {
      segments,
      scaleX: radiusX,
      scaleZ: radiusZ,
    });
  }
  tube(sections: number[][], material: number, color: number[], options: TubeOptions = {}): this {
    if (this.isOutOfRange) {
      return this;
    }
    if (this.indices.farIndices && !this.indices.isMuted) {
      const firstVertex = this.vertexCount;
      const segments = options.segments || 10;
      this.mute(() => this.tube(sections, material, color, options));
      const ringCount = (this.vertexCount - firstVertex) / (segments + 1);
      const start = sections[0];
      const end = sections[sections.length - 1];
      const span = vectorLength(start[0] - end[0], start[1] - end[1], start[2] - end[2]);
      let maxRadius = 0;
      for (const section of sections) {
        maxRadius = Math.max(maxRadius, section[3], section[4] || 0);
      }
      if (Math.max(span, maxRadius * 2) < 1.6 || maxRadius < 0.15 || ringCount < 2) {
        return this;
      }
      const subdivisions = options.sub || 3;
      const capRings = options.open ? 0 : 2;
      const ringBases: number[] = [];
      for (let i = 0; i < sections.length; i++) {
        ringBases.push(firstVertex + Math.min(ringCount - 1, capRings + i * subdivisions) * (segments + 1));
      }
      if (capRings) {
        ringBases.unshift(firstVertex);
        ringBases.push(firstVertex + (ringCount - 1) * (segments + 1));
      }
      const farSegments = Math.min(6, segments);
      for (let k = 0; k < ringBases.length - 1; k++) {
        for (let s = 0; s < farSegments; s++) {
          const fromSegment = Math.round((s * segments) / farSegments);
          const toSegment = Math.round(((s + 1) * segments) / farSegments);
          const base = ringBases[k];
          const nextBase = ringBases[k + 1];
          this.indices.farIndices.push(
            base + fromSegment,
            nextBase + fromSegment,
            nextBase + toSegment,
            base + fromSegment,
            nextBase + toSegment,
            base + toSegment,
          );
        }
      }
      return this;
    }
    sections = sections.map((section) => (section.length > 4 ? section : [...section, section[3]]));
    const segments = options.segments || 10;
    const subdivisions = options.sub || 3;
    const spline: number[][] = [];
    const catmullRom = (p0: number, p1: number, p2: number, p3: number, t: number) =>
      0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t);
    for (let i = 0; i < sections.length - 1; i++) {
      for (let step = 0; step < subdivisions; step++) {
        const before = sections[Math.max(0, i - 1)];
        const from = sections[i];
        const to = sections[i + 1];
        const after = sections[Math.min(sections.length - 1, i + 2)];
        spline.push(
          [0, 1, 2, 3, 4].map((component) =>
            catmullRom(before[component], from[component], to[component], after[component], step / subdivisions),
          ),
        );
      }
    }
    spline.push(sections[sections.length - 1]);
    const uStep = options.uRepeats ? options.uRepeats / segments : 0.2;
    const start = sections[0];
    const end = sections[sections.length - 1];
    const reference =
      options.referenceAxis || Math.abs(end[2] - start[2]) > vectorLength(end[0] - start[0], end[1] - start[1]) * 1.3
        ? [1, 0, 0]
        : [0, 0, 1];
    let previousRing: number[] | null = null;
    const _unused = 0;
    let vDistance = 0;
    const makeRing = (section: number[], tangent: number[], capTilt?: number) => {
      const dot = tangent[0] * reference[0] + tangent[1] * reference[1] + tangent[2] * reference[2];
      let side: Vec3 = [reference[0] - tangent[0] * dot, reference[1] - tangent[1] * dot, reference[2] - tangent[2] * dot];
      const sideLength = vectorLength(...side) || 1;
      side = side.map((component) => component / sideLength) as Vec3;
      const other = [
        side[1] * tangent[2] - side[2] * tangent[1],
        side[2] * tangent[0] - side[0] * tangent[2],
        side[0] * tangent[1] - side[1] * tangent[0],
      ];
      const ring = [];
      for (let i = 0; i <= segments; i++) {
        const angle = (i / segments) * Math.PI * 2;
        const cosAngle = Math.cos(angle);
        const sinAngle = Math.sin(angle);
        const radiusA = Math.max(0.001, section[3]);
        const radiusB = Math.max(0.001, section[4]);
        const normal = [0, 1, 2].map(
          (axis) =>
            ((other[axis] * cosAngle) / radiusA + (side[axis] * sinAngle) / radiusB) * Math.min(radiusA, radiusB) +
            (capTilt || 0) * tangent[axis] * 2,
        );
        ring.push(
          this.addVertex(
            section[0] + other[0] * cosAngle * radiusA + side[0] * sinAngle * radiusB,
            section[1] + other[1] * cosAngle * radiusA + side[1] * sinAngle * radiusB,
            section[2] + other[2] * cosAngle * radiusA + side[2] * sinAngle * radiusB,
            ...(normal as Vec3),
            material,
            color,
            i * uStep,
            vDistance,
          ),
        );
      }
      return ring;
    };
    for (let index = 0; index < spline.length; index++) {
      const section = spline[index];
      const previous: number[] | null = spline[Math.max(0, index - 1)];
      const next = spline[Math.min(spline.length - 1, index + 1)];
      let tangent = [next[0] - previous[0], next[1] - previous[1], next[2] - previous[2]];
      const stepLength = vectorLength(...(tangent as Vec3)) || 1;
      tangent = tangent.map((component) => component / stepLength);
      const stitch = (ring: number[]) => {
        if (previousRing) {
          for (let i = 0; i < segments; i++) {
            this.addQuad(previousRing[i], ring[i], ring[i + 1], previousRing[i + 1]);
          }
        }
        previousRing = ring;
      };
      const minRadius = Math.min(section[3], section[4]);
      if (index == 0 && !options.open) {
        const behind = (distance: number) => [
          section[0] - tangent[0] * minRadius * distance,
          section[1] - tangent[1] * minRadius * distance,
          section[2] - tangent[2] * minRadius * distance,
        ];
        stitch(makeRing([...behind(0.7), section[3] * 0.05, section[4] * 0.05], tangent, -1));
        stitch(makeRing([...behind(0.45), section[3] * 0.7, section[4] * 0.7], tangent, -0.35));
      }
      stitch(makeRing(section, tangent));
      vDistance += stepLength / 2;
      if (index == spline.length - 1 && !options.open) {
        const ahead = (distance: number) => [
          section[0] + tangent[0] * minRadius * distance,
          section[1] + tangent[1] * minRadius * distance,
          section[2] + tangent[2] * minRadius * distance,
        ];
        stitch(makeRing([...ahead(0.45), section[3] * 0.7, section[4] * 0.7], tangent, 0.35));
        stitch(makeRing([...ahead(0.7), section[3] * 0.05, section[4] * 0.05], tangent, 1));
      }
    }
    return this;
  }
  horse(...args: AfterMesh<typeof addHorse>): MeshBuilder {
    return this.isOutOfRange ? this : addHorse(this, ...args);
  }
  hero(...args: AfterMesh<typeof addStatue>): MeshBuilder {
    return this.isOutOfRange ? this : addStatue(this, ...args);
  }
  corinth(...args: AfterMesh<typeof addCapital>): MeshBuilder {
    return this.isOutOfRange ? this : addCapital(this, ...args);
  }
  shaft(...args: AfterMesh<typeof addColumnShaft>): MeshBuilder {
    return this.isOutOfRange ? this : addColumnShaft(this, ...args);
  }
  lion(...args: AfterMesh<typeof addLion>): MeshBuilder {
    return this.isOutOfRange ? this : addLion(this, ...args);
  }
  sphinx(...args: AfterMesh<typeof addSphinx>): MeshBuilder {
    return this.isOutOfRange ? this : addSphinx(this, ...args);
  }
  hull(stations: number[][], waterlineY: number, color: number[], options: HullOptions = {}): this {
    for (const side of [1, -1]) {
      let previous: number[] | null = null;
      for (let i = 0; i < stations.length; i++) {
        const [x, halfBeam, deckHalfWidth, deckY] = stations[i];
        const before = stations[Math.max(0, i - 1)];
        const after = stations[Math.min(stations.length - 1, i + 1)];
        const normalX = -(after[2] - before[2]) / (after[0] - before[0] || 1);
        const crossSection = [
          [halfBeam * 0.8, -6],
          [halfBeam, waterlineY - 0.55],
          [halfBeam, waterlineY + 0.45],
          [(halfBeam * 2 + deckHalfWidth) / 3, waterlineY + (deckY - waterlineY) * 0.45],
          [deckHalfWidth, deckY],
        ];
        const ring = crossSection.map(([halfWidth, y], i) =>
          this.addVertex(
            x,
            y,
            side * halfWidth,
            normalX,
            0.04,
            side,
            40,
            i < 3 ? options.belowWaterlineColor || [60, 84, 76] : color,
            x,
            y,
          ),
        );
        const seam = [
          this.addVertex(x, crossSection[2][1], side * crossSection[2][0], normalX, 0.04, side, 40, color, x, crossSection[2][1]),
        ];
        if (previous) {
          for (let k = 0; k < 4; k++) {
            if (k == 2) {
              this.addQuad(previous[5], seam[0], ring[3], previous[3]);
            } else {
              this.addQuad(previous[k], ring[k], ring[k + 1], previous[k + 1]);
            }
          }
        }
        previous = [...ring, seam[0]];
      }
    }
    const deckColor = options.deck || [150, 122, 88];
    for (let i = 0; i < stations.length - 1; i++) {
      const aft = stations[i];
      const fore = stations[i + 1];
      this.addQuad(
        this.addVertex(aft[0], aft[3], -aft[2], 0, 1, 0, 15, deckColor, aft[0], 0),
        this.addVertex(fore[0], fore[3], -fore[2], 0, 1, 0, 15, deckColor, fore[0], 0),
        this.addVertex(fore[0], fore[3], fore[2], 0, 1, 0, 15, deckColor, fore[0], 9),
        this.addVertex(aft[0], aft[3], aft[2], 0, 1, 0, 15, deckColor, aft[0], 9),
      );
    }
    for (const [index, normalX] of [
      [0, -1],
      [stations.length - 1, 1],
    ]) {
      const station = stations[index];
      this.addQuad(
        this.addVertex(station[0], waterlineY, -station[1], normalX, 0, 0, 15, color, 0, 0),
        this.addVertex(station[0], waterlineY, station[1], normalX, 0, 0, 15, color, 9, 0),
        this.addVertex(station[0], station[3], station[2], normalX, 0, 0, 15, color, 9, 9),
        this.addVertex(station[0], station[3], -station[2], normalX, 0, 0, 15, color, 0, 9),
      );
    }
    return this;
  }
  rail(path: number[][], y: number, railHeight = 1.05, color = [190, 192, 188]): this {
    for (let i = 0; i < path.length - 1; i++) {
      const [x0, z0] = path[i];
      const [x1, z1] = path[i + 1];
      const lengthM = vectorLength(x1 - x0, z1 - z0);
      this.bar(x0, y + railHeight, z0, x1, y + railHeight, z1, 0.035, 23, color);
      this.bar(x0, y + railHeight * 0.5, z0, x1, y + railHeight * 0.5, z1, 0.02, 23, color);
      const posts = Math.max(1, Math.round(lengthM / 2.2));
      for (let j = 0; j < posts; j++) {
        this.box(x0 + ((x1 - x0) * j) / posts, y, z0 + ((z1 - z0) * j) / posts, 0.05, railHeight, 0.05, 23, color);
      }
    }
    return this;
  }
  arch(x: number, y: number, z: number, width: number, height: number, depth: number, openingWidth: number, openingHeight: number, material: number, color: Color, options: ArchOptions = {}): this {
    const archRadius = openingWidth / 2;
    const springY = openingHeight - archRadius;
    const steps = 16;
    const outline = [[-archRadius, 0]];
    for (let i = 0; i <= steps; i++) {
      const angle = Math.PI * (1 - i / steps);
      outline.push([Math.cos(angle) * archRadius, springY + Math.sin(angle) * archRadius]);
    }
    outline.push([archRadius, 0]);
    const halfWidth = width / 2;
    const halfDepth = depth / 2;
    const innerColor = options.in || color;
    for (const side of [1, -1]) {
      const point = (px: number, py: number) => this.addVertex(x + px, y + py, z + side * halfDepth, 0, 0, side, material, color, px, py);
      this.addQuad(point(-halfWidth, 0), point(-archRadius, 0), point(-archRadius, height), point(-halfWidth, height));
      this.addQuad(point(archRadius, 0), point(halfWidth, 0), point(halfWidth, height), point(archRadius, height));
      for (let i = 1; i < outline.length - 2; i++) {
        this.addQuad(point(...(outline[i] as Vec2)), point(...(outline[i + 1] as Vec2)), point(outline[i + 1][0], height), point(outline[i][0], height));
      }
      for (let i = 0; i < outline.length - 1; i++) {
        const [x0, y0] = outline[i];
        const [x1, y1] = outline[i + 1];
        const offsetOutward = (px: number, py: number, distance: number) => {
          const _clampedY = Math.max(py, springY);
          const dx = px;
          const dy = py > springY ? py - springY : 0;
          const lengthM = vectorLength(dx, dy) || 1;
          return [px + (dx / lengthM) * distance, py + (dy / lengthM) * distance];
        };
        const [outerX0, outerY0] = offsetOutward(x0, y0, 0.55);
        const [outerX1, outerY1] = offsetOutward(x1, y1, 0.55);
        const trimPoint = (px: number, py: number) =>
          this.addVertex(x + px, y + py, z + side * (halfDepth + 0.18), 0, 0, side, material, options.trimColor || [232, 228, 216], px, py);
        this.addQuad(trimPoint(x0, y0), trimPoint(x1, y1), trimPoint(outerX1, outerY1), trimPoint(outerX0, outerY0));
      }
    }
    for (let i = 0; i < outline.length - 1; i++) {
      const [x0, y0] = outline[i];
      const [x1, y1] = outline[i + 1];
      const normal = i == 0 ? [1, 0] : i == outline.length - 2 ? [-1, 0] : [-(x0 + x1) / 2, springY - (y0 + y1) / 2];
      const point = (px: number, py: number, depthSign: number) =>
        this.addVertex(
          x + px,
          y + py,
          z + depthSign * (halfDepth + 0.18),
          normal[0],
          normal[1],
          0,
          material,
          innerColor,
          depthSign * halfDepth,
          py + px * 0.3,
        );
      this.addQuad(point(x0, y0, -1), point(x0, y0, 1), point(x1, y1, 1), point(x1, y1, -1));
    }
    for (const side of [1, -1]) {
      const point = (py: number, depthSign: number) =>
        this.addVertex(x + side * halfWidth, y + py, z + depthSign * halfDepth, side, 0, 0, material, color, depthSign * halfDepth, py);
      this.addQuad(point(0, -1), point(0, 1), point(height, 1), point(height, -1));
    }
    const topPoint = (signX: number, signZ: number) =>
      this.addVertex(
        x + signX * halfWidth,
        y + height,
        z + signZ * halfDepth,
        0,
        1,
        0,
        material,
        color,
        signX * halfWidth,
        signZ * halfDepth,
      );
    this.addQuad(topPoint(-1, 1), topPoint(1, 1), topPoint(1, -1), topPoint(-1, -1));
    for (const side of [1, -1]) {
      this.solid(x + (side * (halfWidth + archRadius)) / 2, z, halfWidth - archRadius, depth);
    }
    return this;
  }
  packGeometry(copyMethod: 'slice' | 'subarray' = 'slice'): PackedGeometry {
    const floatCount = this.vertexCount * 4;
    const indices = this.indices;
    const result = {
      positions: this.positions[copyMethod](0, floatCount),
      normals: this.normals[copyMethod](0, floatCount),
      colors: this.colors[copyMethod](0, floatCount),
      uvs: this.uvs[copyMethod](0, floatCount / 2),
      indices: indices.a[copyMethod](0, indices.length),
    };
    if (copyMethod == 'slice') {
      for (const array of [this.positions, this.normals, this.colors, this.uvs, indices.a]) {
        releaseBuffer(array.buffer);
      }
    }
    return result;
  }
};

export type MeshBuilder = InstanceType<typeof MeshBuilder>;

MeshBuilder.near = null;

MeshBuilder.farDetailFactor = false;

MeshBuilder.cap = 1 / 0;
