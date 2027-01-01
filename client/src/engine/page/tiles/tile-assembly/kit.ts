import { meshes, tilesAwaitingUpload, withBoundingSphere } from '../../render/mesh-registry.ts';
import { releaseBuffer } from '../../../shared/geometry/mesh-unpack.ts';
import {
  BufferAttribute,
  BufferGeometry,
  DataTexture,
  LinearFilter,
  LinearMipmapLinearFilter,
  RGBAFormat,
  UnsignedByteType,
  UnsignedShort5551Type,
} from 'three';
import type { EngineGeometry, EngineMesh } from '../../render/draw-batching.ts';
import type { MaterialOptions } from '../../render/materials.ts';
import type { CorniceArray, NearCornices } from '../../render/near-cornices.ts';
import type { PackedGeometry } from '../../../shared/geometry/mesh-builder.ts';
import type { TypedArray, Vector3 } from 'three';
import type { Uniform } from '../../render/shared-uniforms.ts';
import type { unpackTrees } from '../../city/spatial-queries.ts';
import type { TileSitters } from '../../people/sitters.ts';

/** Одно размножение предметов плитки: виды от подробного к дальнему и места экземпляров. */
export interface LodGroup {
  levels: LodLevel[];
  levelMeshes: (EngineMesh | null)[];
  placements: Float32Array;
  parameters: Float32Array;
  instanceCount: number;
  originUniform: Uniform<Vector3>;
  defines: string;
  options: MaterialOptions;
  originX: number;
  originY: number;
  /** где стоял игрок при прошлом распределении */
  x: number;
  y: number;
  z: number;
  lodKey: number;
  isLampGroup?: number;
}

/** геометрия, дальности для трёх уровней качества и последний каскад теней, куда она попадает */
export type LodLevel = [geometry: EngineGeometry, distances: number[], lastShadowCascade: number];

/** Общее у дальней и подробной плитки. */
export interface BaseTile {
  tileIndex: number;
  originX: number;
  originY: number;
  meshes: EngineMesh[];
  lodGroups?: LodGroup[];
  top?: number;
  /** середина x, y, z и половина высоты */
  cullBox?: number[];
  /** 1: сетки доехали до видеокарты */
  isReady?: number;
  isOccluded?: boolean;
  groundTexture?: DataTexture;
  tex2?: DataTexture;
}

export interface RoofGeometry {
  positions: Int16Array;
  normals: Int8Array;
  indices: Uint16Array | Uint32Array;
}

export type RoofArray = Int16Array | Int8Array | Uint16Array | Uint32Array;

/** Крыша, по которой ходят: своя копия геометрии уже отдана. */
export interface RoofReadback {
  roofIndexCount: number;
  roofIndexStart: number;
  positions?: RoofArray;
  normals?: RoofArray;
  indices?: RoofArray;
}

/** Дальняя плитка: дома, крыши, земля, фонари и деревья. */
export interface Tile extends BaseTile, ReturnType<typeof unpackTrees> {
  top: number;
  lampN: number;
  lamps: Float32Array;
  parapets: Float32Array;
  waterStairs: Float32Array;
  /** стены */
  w?: EngineMesh;
  corn?: EngineMesh;
  nearCornices?: NearCornices;
  /** преграды на крыше: x, z, поворот, половины сторон, верх */
  solid: number[][];
  roof?: EngineMesh;
  roofReadback?: RoofReadback;
  roofGeometry?: RoofGeometry;
  land?: EngineMesh;
  chimneys?: EngineMesh;
  shortRangeMeshes?: EngineMesh[];
  /** посаженные деревья, заводит props/greenery */
  treePlacements?: Float32Array;
  treeParameters?: Float32Array;
  /** кусты и цветы: вид, x, z, поворот, масштаб, разброс */
  plants?: Float32Array;
  /** плоские деревья для дали */
  impostorMesh?: EngineMesh;
}

/** Подробная плитка вокруг игрока: дворы, предметы, вывески, припаркованные машины. */
export interface DetailTile extends BaseTile {
  solidCells: DetailTilePayload['solidCells'];
  vases: DetailTilePayload['vases'];
  grassMask: Uint8Array | undefined;
  loose: DetailTilePayload['loose'];
  facadeLights: Float32Array | undefined;
  /** к чему крепится бельё или растяжка, по номеру места; null: крепить не к чему */
  clothMounts: Map<number, number[] | null> | undefined;
  /** какой предмет стоит на каждом месте loose: -1 никакой, -2 уничтожен */
  spotUnits?: Int16Array;
  /** люди на скамейках и площадках этой плитки, заводит people/sitters.ts */
  sittersCache: TileSitters | undefined;
  drawnParkedCars?: Float32Array;
  balconyMeshes?: EngineMesh[];
  park: Float32Array;
  yardPaths: YardPath[];
  inst: Record<string, Float32Array> | undefined;
  seat: Float32Array;
  origin: number[];
}

/** Дорожка двора, похожая на дорогу города. */
export interface YardPath {
  roadClass: number;
  w: number;
  laneCount: number;
  nameIndex: number;
  z: null;
  points: Float32Array;
}

/** Сетка плитки, как её прислал воркер. */
export interface TileMeshData {
  positions: Int16Array<ArrayBuffer>;
  normals: Int8Array<ArrayBuffer>;
  colors: Uint8Array<ArrayBuffer>;
  uvs: Int16Array<ArrayBuffer>;
  indices: Uint16Array<ArrayBuffer> | Uint32Array<ArrayBuffer>;
  /** где кончаются крупные предметы */
  b?: number;
  blockStarts?: ArrayLike<number>;
  top?: number;
}

type TilePixels = Uint8Array<ArrayBuffer> | Uint16Array<ArrayBuffer>;

/** Дальняя плитка от воркера. */
export interface TilePayload {
  kind?: 0;
  tileIndex: number;
  originX: number;
  originY: number;
  top: number;
  wallCount: number;
  walls: TypedArray[];
  corn: CorniceArray[];
  roof: TileMeshData | null;
  roofIndexCount: number;
  roofIndexStart: number;
  fullRangeEnd: number;
  startWithoutTiny: number;
  startWithoutSmall: number;
  startWithoutMedium: number;
  compactRangeStart: number;
  roofCapRange: number[] | null;
  land: TileMeshData | null;
  groundImage: TilePixels;
  trees: Float32Array;
  lamps: Float32Array;
  parapets: Float32Array;
  waterStairs: Float32Array;
  chimneys: Float32Array;
  dormersAndAntennas: Float32Array;
  fences: Float32Array;
}

/** Подробная плитка от воркера. */
export interface DetailTilePayload {
  kind: 1;
  tileIndex: number;
  originX: number;
  originY: number;
  ground: TileMeshData | null;
  prop: TileMeshData | null;
  snow: TileMeshData | null;
  decals: TileMeshData | null;
  sign: TileMeshData | null;
  groundImage: TilePixels;
  grassMask?: Uint8Array;
  /** рисунок вывесок */
  simg: Uint16Array<ArrayBuffer>;
  signImageHeight: number;
  park: Float32Array;
  inst?: Record<string, Float32Array>;
  statueGeometries?: Record<string, PackedGeometry>;
  yardPaths?: Float32Array;
  facadeLights?: Float32Array;
  seat: Float32Array;
  /** занятые клетки 20 на 20 см по возрастанию; нечётные зимой не мешают */
  solidCells: Uint32Array | null;
  vases: Float32Array;
  /** места свободных предметов: вид, x, y, поворот, разброс */
  loose: Float32Array;
}

export type ArrivedTile = TilePayload | DetailTilePayload;

export const finishTile = (tile: BaseTile, firstMeshIndex: number) => {
  meshes.length = firstMeshIndex;
  tilesAwaitingUpload.push(tile);
  if (!tile.meshes.length && !tile.lodGroups) {
    return;
  }
  const halfHeight = Math.max(tile.top || 0, 90) / 2 + 10;
  tile.cullBox = [tile.originX + 250, halfHeight - 15, -tile.originY - 250, halfHeight + 15];
};

/** Память такого столбца после загрузки отдаётся. */
export interface OwnedAttribute extends BufferAttribute {
  own?: number;
}

export const releaseAfterUpload = <Attribute extends BufferAttribute>(attribute: Attribute) => {
  (attribute as OwnedAttribute).own = 1;
  attribute.onUpload(function (this: BufferAttribute) {
    const buffer = this.array.buffer;
    this.array = new (this.array.constructor as Float32ArrayConstructor)(0);
    releaseBuffer(buffer);
  });
  return attribute;
};

export const tileGeometry = (meshData: TileMeshData, originX: number, originY: number, height: number) => {
  const managed = releaseAfterUpload;
  const geometry = new BufferGeometry();
  geometry.setAttribute('aP', managed(new BufferAttribute(meshData.positions, 4)));
  geometry.setAttribute('aN', managed(new BufferAttribute(meshData.normals, 4)));
  geometry.setAttribute('aK', managed(new BufferAttribute(meshData.colors, 4)));
  geometry.setAttribute('aT', managed(new BufferAttribute(meshData.uvs, 2)));
  geometry.setIndex(managed(new BufferAttribute(meshData.indices, 1)));
  return withBoundingSphere(geometry, originX + 250, height / 2, -originY - 250, 420 + height / 2);
};

export const tileTexture = (pixels: TilePixels, size: number) => {
  const texture = new DataTexture(pixels, size, size, RGBAFormat, pixels instanceof Uint16Array ? UnsignedShort5551Type : UnsignedByteType);
  texture.magFilter = LinearFilter;
  texture.minFilter = LinearMipmapLinearFilter;
  texture.generateMipmaps = true;
  texture.anisotropy = 8;
  texture.needsUpdate = true;
  texture.onUpdate = () => {
    releaseBuffer(texture.image.data?.buffer);
    texture.image.data = null;
  };
  return texture;
};
