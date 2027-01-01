import {
  CHUNKED_MAGIC,
  MERGED_MESH_PARAMS,
  inflateToBuffer,
  meshColumnLayout,
  releaseBuffer,
  typedArrayByBytes,
  viewMeshBuffer,
} from '../../../shared/geometry/mesh-unpack.ts';
import { LAMP_MAP_SIZE } from '../../../shared/render/night-lights.ts';
import { bakeAmbientOcclusion } from '../../geometry/mesh-processing.ts';
import { MeshBuilder } from '../../../shared/geometry/mesh-builder.ts';
import { addCityLandmarks } from '../../landmarks/city-landmarks/add-city-landmarks.ts';
import { addNewMetroSites } from '../../landmarks/city-landmarks/add-new-metro-sites.ts';
import { buildOutskirtsSites } from '../../landmarks/city-landmarks/build-outskirts-sites.ts';
import { buildPalaceBridge } from '../../landmarks/city-landmarks/build-palace-bridge.ts';
import { buildScarletSailsShip } from '../../landmarks/city-landmarks/build-scarlet-sails-ship.ts';
import { projectLonLat } from '../../../shared/city/grid.ts';
import { buildHistoricLandmarks } from '../../landmarks/historic-buildings/build-historic-landmarks.ts';
import { decodeDistrictSync } from '../district-helpers.ts';
import { buildLandmarkGround, buildLandmarkShells, buildWesternDiameterMesh } from '../../landmarks/outer-landmarks.ts';
import { createTopsCollector } from '../../../shared/landmarks/tops.ts';
import { createCellCollector } from './create-cell-collector.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import type { PreparedLandmarkRequest } from '../../boot/worker.ts';
import type { CellCollector, CollectedCell, MeshViewSet, NearTest, PackedPart } from './create-cell-collector.ts';
import type { DiameterSection } from '../../landmarks/outer-landmarks.ts';
import type { DrawnPalaceBridgeReply, LandmarkPreviewPart, LandmarkReply, LandmarkTag, PackedCellMesh } from '../../../shared/landmarks/landmark-reply.ts';
import type { PackedGeometry } from '../../../shared/geometry/mesh-builder.ts';

type MeshSink = (mesh: MeshBuilder) => void;

/** отдаёт сетку и возвращает её стены */
type EmitMesh = (mesh: MeshBuilder) => number[][];

type GeometryRequest = Partial<Pick<PreparedLandmarkRequest, 'win' | 'sub' | 'diameterSections'>>;

type GeometrySource = (request: GeometryRequest, sink: MeshSink) => number[][][];

type PostLandmarkReply = (reply: LandmarkReply, transfer?: Transferable[]) => void;

/** разводной мост с пролётами, не только контур */
type DrawnPalaceBridge = Omit<DrawnPalaceBridgeReply, 'at'> & { at?: number[] } & Record<'fixedSpan' | 'startLeaf' | 'endLeaf', MeshBuilder>;

const packedByteLength = (sizes: number[]) => sizes[0] * 20 + sizes.slice(1).reduce((sum, count) => sum + count, 0) * (sizes[0] < 65536 ? 2 : 4);

/** дельта-кодирование и перестановка байтов перед сжатием */
function deltaShuffle(sizes: number[], buffer: ArrayBuffer) {
  const output = new Uint8Array(buffer.byteLength);
  let offset = 0;
  for (const [count, stride, bytesPer] of meshColumnLayout(sizes)) {
    const source = new typedArrayByBytes[bytesPer as 1 | 2 | 4](buffer, offset, count);
    for (let component = 0; component < stride; component++) {
      const rows = count / stride;
      const target = offset + component * rows * bytesPer;
      let previous = 0;
      for (let row = 0; row < rows; row++) {
        const entry = source[row * stride + component];
        let delta = entry - previous;
        previous = entry;
        delta =
          bytesPer == 1
            ? delta & 255
            : bytesPer == 2
              ? (((delta << 16) >> 31) ^ (delta << 1)) & 65535
              : ((delta >> 31) ^ (delta << 1)) >>> 0;
        for (let byte = 0; byte < bytesPer; byte++) {
          output[target + byte * rows + row] = delta >>> (byte * 8);
        }
      }
    }
    offset += count * bytesPer;
  }
  return output.buffer;
}

const deflate = (bytes: BlobPart) => new Response(new Blob([bytes]).stream().pipeThrough(new CompressionStream('deflate-raw'))).arrayBuffer();

let blockCheckPromise: Promise<boolean> | null = null;

const needsBlockCompression = () =>
  (blockCheckPromise ||= (async () => {
    const probe = new Uint8Array(60000);
    let seed = 7;
    for (let i = 0; i < probe.length; i++) {
      probe[i] = ((seed = (seed * 16807) % 2147483647) >> 8) & 3;
    }
    try {
      return (await inflateToBuffer(await deflate(probe))).byteLength != probe.length;
    } catch {
      return true;
    }
  })());

async function deflateInBlocks(buffer: ArrayBuffer) {
  const blocks: ArrayBuffer[] = [];
  for (let offset = 0; offset < buffer.byteLength; offset += LAMP_MAP_SIZE) {
    blocks.push(await deflate(new Uint8Array(buffer, offset, Math.min(LAMP_MAP_SIZE, buffer.byteLength - offset))));
  }
  const header = new Uint32Array(2 + blocks.length);
  header[0] = CHUNKED_MAGIC;
  header[1] = blocks.length;
  blocks.forEach((block, i) => (header[2 + i] = block.byteLength));
  return new Blob([header, ...blocks]).arrayBuffer();
}

const packMesh = async (sizes: number[], buffer: ArrayBuffer) => {
  const filtered = deltaShuffle(sizes, buffer);
  const packed = await ((await needsBlockCompression()) ? deflateInBlocks(filtered) : deflate(filtered));
  releaseBuffer(filtered);
  return packed;
};

/** находит высшую точку геометрии у каждой метки */
const trackTagHeights = (tags: LandmarkTag[]) => {
  const grid = new Map<number, LandmarkTag[]>();
  for (const tag of tags) {
    for (let x = Math.floor((tag.x - tag.r) / 64); x <= (tag.x + tag.r) / 64; x++) {
      for (let y = Math.floor((tag.y - tag.r) / 64); y <= (tag.y + tag.r) / 64; y++) {
        const key = x * 8192 + y;
        if (grid.has(key)) {
          grid.get(key)!.push(tag);
        } else {
          grid.set(key, [tag]);
        }
      }
    }
  }
  return (positions: Float32Array) => {
    for (let i = 0; i < positions.length; i += 4) {
      if (positions[i + 1] > 9) {
        for (const tag of grid.get(Math.floor(positions[i] / 64) * 8192 + Math.floor(-positions[i + 2] / 64)) || []) {
          const dx = positions[i] - tag.x;
          const dy = -positions[i + 2] - tag.y;
          if (positions[i + 1] > tag.topHeight && dx < tag.r && dx > -tag.r && dy < tag.r && dy > -tag.r) {
            tag.topHeight = positions[i + 1];
            tag.topX = positions[i];
            tag.topZ = positions[i + 2];
          }
        }
      }
    }
  };
};

/** сливает упакованные части клетки в один буфер */
function mergePackedParts(parts: PackedPart[]) {
  let vertexCount = 0;
  const indexCounts = parts[0].indices.map(() => 0);
  for (const part of parts) {
    vertexCount += part.normals.length / 4;
    part.indices.forEach((indices, i) => (indexCounts[i] += indices.length));
  }
  const sizes = [vertexCount, ...indexCounts];
  const [positions, normals, colors, uvs, ...indexArrays] = viewMeshBuffer(sizes, new ArrayBuffer(packedByteLength(sizes)));
  let vertexOffset = 0;
  const cursors = indexCounts.map(() => 0);
  for (const part of parts) {
    positions.set(part.positions, vertexOffset * 4);
    normals.set(part.normals, vertexOffset * 4);
    colors.set(part.colors, vertexOffset * 4);
    uvs.set(part.uvs, vertexOffset * 2);
    part.indices.forEach((indices, i) => {
      const target = indexArrays[i];
      let cursor = cursors[i];
      for (let k = 0; k < indices.length; k++) {
        target[cursor++] = indices[k] + vertexOffset;
      }
      cursors[i] = cursor;
    });
    vertexOffset += part.normals.length / 4;
    for (const array of [part.positions, part.normals, part.colors, part.uvs, ...part.indices]) {
      releaseBuffer(array.buffer);
    }
  }
  return {
    meshCounts: sizes,
    b: positions.buffer,
  };
}

const occlusionScratch = {};

/** запекает затенение в упакованные вершины клетки */
const bakePackedOcclusion = (cell: CollectedCell, packed: PackedCellMesh) => {
  const [positions, normals, , , indices] = viewMeshBuffer(packed.meshCounts, packed.b);
  const vertexCount = packed.meshCounts[0];
  const world = new Float32Array(vertexCount * 4);
  for (let i = 0; i < vertexCount * 4; i += 4) {
    world[i] = positions[i] * MERGED_MESH_PARAMS.unitSize + cell.x;
    world[i + 1] = positions[i + 1] * MERGED_MESH_PARAMS.unitSize + MERGED_MESH_PARAMS.originY;
    world[i + 2] = positions[i + 2] * MERGED_MESH_PARAMS.unitSize + cell.z;
    world[i + 3] = positions[i + 3];
  }
  const occlusion = bakeAmbientOcclusion(world, normals, indices, 18, occlusionScratch);
  for (let i = 0; i < vertexCount; i++) {
    positions[i * 4 + 3] |= occlusion[i * 4] << 6;
  }
  releaseBuffer(world.buffer);
  releaseBuffer(occlusion.buffer);
};

const buildWithSink = (capacity: number, sink: MeshSink, build: (emit: EmitMesh) => number[][][]) => {
  MeshBuilder.big = (mesh) => {
    sink(mesh);
    mesh.vertexCount = 0;
    mesh.indices.length = 0;
    if (mesh.indices.farIndices) {
      mesh.indices.farIndices.length = 0;
    }
  };
  MeshBuilder.cap = capacity;
  try {
    return build((mesh) => {
      sink(mesh);
      for (const array of [mesh.positions, mesh.normals, mesh.colors, mesh.uvs, mesh.indices.a]) {
        releaseBuffer(array.buffer);
      }
      return mesh.solids;
    });
  } finally {
    MeshBuilder.big = null;
    MeshBuilder.cap = 1 / 0;
  }
};

const meshViews = (mesh: MeshBuilder): MeshViewSet => ({
  positions: mesh.positions.subarray(0, mesh.vertexCount * 4),
  normals: mesh.normals.subarray(0, mesh.vertexCount * 4),
  colors: mesh.colors.subarray(0, mesh.vertexCount * 4),
  uvs: mesh.uvs.subarray(0, mesh.vertexCount * 2),
  indices: mesh.indices.a.subarray(0, mesh.indices.length),
  farIndices: mesh.indices.farIndices && mesh.indices.farIndices.a.subarray(0, mesh.indices.farIndices.length),
});

/** шесть источников геометрии для воркера */
const geometrySources: GeometrySource[] = [
  (request, sink) =>
    buildWithSink(MERGED_MESH_PARAMS.vertexLimit, sink, (emit) => [
      emit(
        addCityLandmarks({
          projectLonLat,
          winter: request.win!,
        }),
      ),
      emit(buildHistoricLandmarks()),
    ]),
  (request, sink) =>
    buildWithSink(MERGED_MESH_PARAMS.vertexLimit, sink, (emit) => {
      const mesh = new MeshBuilder();
      addNewMetroSites(mesh);
      return [emit(mesh)];
    }),
  (request, sink) =>
    buildWithSink(MERGED_MESH_PARAMS.vertexLimit, sink, (emit) => [emit(buildOutskirtsSites(decodeDistrictSync(request.sub!)))]),
  (request, sink) => buildWithSink(MERGED_MESH_PARAMS.vertexLimit, sink, (emit) => [emit(buildLandmarkShells())]),
  (request, sink) => buildWithSink(MERGED_MESH_PARAMS.vertexLimit, sink, (emit) => [emit(buildLandmarkGround())]),
  (request, sink) =>
    buildWithSink(MERGED_MESH_PARAMS.vertexLimit, sink, (emit) => [emit(buildWesternDiameterMesh(request.diameterSections!))]),
];

/** у этих источников есть стены: пригород и дома-памятники; земля и ЗСД полёту не мешают */
const STANDING_SOURCES = new Set([2, 3]);

/** строит основные достопримечательности, разводной мост и корабль */
function buildCoreScene(request: PreparedLandmarkRequest, isNear: NearTest) {
  const trackTags = trackTagHeights(request.tags);
  const nearCollector = createCellCollector(0);
  const farCollector = createCellCollector(1);
  const tops = createTopsCollector();
  nearCollector.near = farCollector.near = isNear;
  MeshBuilder.farDetailFactor = 1;
  const solids = [
    ...geometrySources[0](request, (mesh) => {
      const views = meshViews(mesh);
      trackTags(views.positions);
      tops.add(views);
      nearCollector.addMesh(views);
    }),
    ...geometrySources[1](request, (mesh) => {
      const views = meshViews(mesh);
      tops.add(views);
      farCollector.addMesh(views);
    }),
  ];
  MeshBuilder.farDetailFactor = false;
  const geometryWithSolids = (mesh: MeshBuilder) => ({
    g: mesh.packGeometry(),
    solids: mesh.solids,
  });
  const { fixedSpan: bridgeSpan, startLeaf: firstLeaf, endLeaf: secondLeaf, ...bridge } = buildPalaceBridge(request.prof) as DrawnPalaceBridge;
  bridge.at = [bridgeSpan.originX, bridgeSpan.originY, bridgeSpan.cosAngle, bridgeSpan.sinAngle];
  return {
    nearCollector,
    farCollector,
    solids,
    tops: tops.pack(),
    palaceBridge: bridge as DrawnPalaceBridgeReply,
    fixedSpan: geometryWithSolids(bridgeSpan),
    startLeaf: geometryWithSolids(firstLeaf),
    endLeaf: geometryWithSolids(secondLeaf),
    ship: geometryWithSolids(buildScarletSailsShip()),
    tags: request.tags,
  };
}

function buildDistantSource(subset: string, isNear: NearTest, sourceIndex = 2, zones?: DiameterSection[]) {
  const collector = createCellCollector(sourceIndex > 3 ? sourceIndex - 2 : 1);
  collector.near = isNear;
  const tops = createTopsCollector();
  MeshBuilder.farDetailFactor = sourceIndex == 2 ? 3 : 1;
  const solids = geometrySources[sourceIndex](
    {
      sub: subset,
      diameterSections: zones,
    },
    (mesh) => {
      const views = meshViews(mesh);
      if (STANDING_SOURCES.has(sourceIndex)) {
        tops.add(views);
      }
      collector.addMesh(views);
    },
  )[0];
  MeshBuilder.farDetailFactor = false;
  return {
    collector,
    solids,
    tops: tops.pack(),
  };
}

/** обрабатывает запрос воркеру и шлёт части */
export async function handleBuildRequest(request: PreparedLandmarkRequest, post: PostLandmarkReply) {
  const { at: viewPoint } = request;
  const isNear: NearTest = (cell, level) =>
    vectorLength(Math.max(0, Math.abs(cell.x - viewPoint[0]) - 110), Math.max(0, Math.abs(cell.z + viewPoint[1]) - 110)) <
    request.near![level];
  if (request.more) {
    const collector = createCellCollector(0);
    const cellIds = new Map(request.more.map(([id, cellKey]) => [cellKey, id]));
    collector.wantedCells = new Set(cellIds.keys());
    MeshBuilder.near = request.nearCircle || null;
    try {
      geometrySources[request.src!](request, (mesh) => collector.addMesh(meshViews(mesh)));
    } finally {
      MeshBuilder.near = null;
    }
    for (const [key, cell] of collector.cells) {
      for (const level of [0, 1]) {
        if (cell.partsByLevel[level].length) {
          const merged = mergePackedParts(cell.partsByLevel[level]);
          cell.partsByLevel[level] = 0 as unknown as PackedPart[];
          if (request.needsOcclusion) {
            bakePackedOcclusion(cell, merged);
          }
          const packed = await packMesh(merged.meshCounts, merged.b);
          releaseBuffer(merged.b);
          post(
            {
              cellId: cellIds.get(key)!,
              level,
              counts: merged.meshCounts,
              z: packed,
            },
            [packed],
          );
        }
      }
    }
    post({
      end: 1,
    });
    return;
  }
  if (request.preview) {
    const collector = createCellCollector(0);
    const results: LandmarkPreviewPart[] = [];
    const transfers: ArrayBuffer[] = [];
    const ranges = [130, 900];
    collector.near = (cell, level) => {
      const distance = vectorLength(Math.max(0, Math.abs(cell.x - viewPoint[0]) - 90), Math.max(0, Math.abs(cell.z + viewPoint[1]) - 90));
      return level ? distance >= ranges[0] && distance < ranges[1] : distance < ranges[0];
    };
    MeshBuilder.near = [...viewPoint, request.preview];
    try {
      geometrySources[0](request, (mesh) => collector.addMesh(meshViews(mesh)));
    } finally {
      MeshBuilder.near = null;
    }
    for (const cell of collector.cells.values()) {
      for (const level of [0, 1]) {
        if (cell.partsByLevel[level].length) {
          for (const part of cell.partsByLevel[level]) {
            part.indices = [part.indices.at(-1)!];
          }
          const merged = mergePackedParts(cell.partsByLevel[level]);
          results.push({
            x: cell.x,
            z: cell.z,
            b: cell.b,
            counts: merged.meshCounts,
            buffer: merged.b,
          });
          transfers.push(merged.b);
        }
      }
    }
    post(
      {
        preview: results,
      },
      transfers,
    );
    return;
  }
  if (request.box) {
    const boxes: [source: number, bounds: number[][]][] = [];
    for (const source of request.diameterSections ? [2, 3, 4, 5] : [2, 3, 4]) {
      const boundsByTile = new Map<number, number[]>();
      geometrySources[source](request, (mesh) => {
        for (let i = 0; i < mesh.vertexCount * 4; i += 4) {
          const x = mesh.positions[i];
          const z = mesh.positions[i + 2];
          const key = Math.floor(x / 500) * 4096 + Math.floor(z / 500);
          let bounds = boundsByTile.get(key);
          if (!bounds) {
            boundsByTile.set(key, (bounds = [1000000000, -1000000000, 1000000000, -1000000000]));
          }
          if (x < bounds[0]) {
            bounds[0] = x;
          }
          if (x > bounds[1]) {
            bounds[1] = x;
          }
          if (z < bounds[2]) {
            bounds[2] = z;
          }
          if (z > bounds[3]) {
            bounds[3] = z;
          }
        }
      });
      boxes.push([source, [...boundsByTile.values()]]);
    }
    post({
      sbox: boxes,
    });
    post({
      end: 1,
    });
    return;
  }
  let nextId = request.no || 0;
  const transfers: ArrayBuffer[] = [];
  const pending: [id: number, cell: CollectedCell][] = [];
  const describeCells = (collector: CellCollector, source: number) =>
    [...collector.cells.values()].map((cell) => {
      const extra = cell.partsByLevel[2].length ? mergePackedParts(cell.partsByLevel[2]) : null;
      if (extra) {
        transfers.push(extra.b);
      }
      pending.push([nextId, cell]);
      nextId++;
      return {
        y: cell.y,
        indexCount: cell.indexCount,
        src: source,
        x: cell.x,
        z: cell.z,
        b: cell.b,
        rangeClass: collector.distanceClass,
        packedMesh: extra,
      };
    });
  if (request.far) {
    const distant = buildDistantSource(request.sub, isNear, request.far, request.diameterSections);
    post(
      {
        cells: describeCells(distant.collector, request.far),
        landmarkSegments: distant.solids,
        tops: distant.tops,
      },
      transfers,
    );
  } else {
    const { nearCollector, farCollector, ...rest } = buildCoreScene(request, isNear);
    for (const key of ['fixedSpan', 'startLeaf', 'endLeaf', 'ship'] as const) {
      for (const attribute in rest[key].g) {
        transfers.push(rest[key].g[attribute as keyof PackedGeometry].buffer);
      }
    }
    post(
      {
        ...rest,
        cells: [...describeCells(nearCollector, 0), ...describeCells(farCollector, 1)],
      },
      transfers,
    );
  }
  for (const [id, cell] of pending) {
    for (const level of [0, 1]) {
      if (cell.partsByLevel[level].length) {
        const merged = mergePackedParts(cell.partsByLevel[level]);
        cell.partsByLevel[level] = 0 as unknown as PackedPart[];
        post(
          {
            cellId: id,
            level,
            counts: merged.meshCounts,
            b: merged.b,
          },
          [merged.b],
        );
      }
    }
  }
  post({
    near: 1,
  });
  post({
    end: 1,
  });
}
