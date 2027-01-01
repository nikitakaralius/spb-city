import { BufferAttribute, BufferGeometry, DataTexture, DynamicDrawUsage, FloatType, Matrix4, RGBAFormat, Sphere, Vector3 } from 'three';
import personFragment from '../../people/shaders/person.frag.wgsl';
import personVertex from '../../people/shaders/person.vert.wgsl';
import { clothAtlasRects, paintClothAtlas } from './atlas.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { EngineMesh } from '../../render/draw-batching.ts';
import type { addMesh as addEngineMesh } from '../../render/mesh-registry.ts';
import type { ClothPart, ClothParts, ClothSheet } from './parts.ts';

/** Вершины ткани и начало их координат. */
export interface ClothView {
  positions: Float32Array;
  normals: Float32Array;
  originX: number;
  originZ: number;
  triangleCount: number;
  /** какие-то части включились или выключились */
  needsReindex: boolean;
  mesh: EngineMesh | null;
}

/** Рисует на полотне картинку из атласа, при нужде зеркально. */
export type SetSheetArt = (sheet: ClothSheet, artKey: string, isMirrored?: Flag) => void;

/** меш ткани: в индекс попадают только включённые части, текстура рисуется по кадрам при первом показе */
export function createClothMesh(parts: ClothParts, addMesh: typeof addEngineMesh) {
  const { sheets, rods, umbrellas, colors, uvs, indices, vertexCount } = parts;
  const geometry = new BufferGeometry();
  const positions = new Float32Array(vertexCount * 3);
  const normals = new Float32Array(vertexCount * 3);
  const positionAttribute = new BufferAttribute(positions, 3);
  const normalAttribute = new BufferAttribute(normals, 3);
  positionAttribute.setUsage(DynamicDrawUsage);
  normalAttribute.setUsage(DynamicDrawUsage);
  geometry.setAttribute('position', positionAttribute);
  geometry.setAttribute('normal', normalAttribute);
  geometry.setAttribute('color', new BufferAttribute(new Float32Array(colors), 4));
  geometry.setAttribute('aB', new BufferAttribute(new Float32Array(vertexCount * 3), 3));
  geometry.setAttribute('aT', new BufferAttribute(new Float32Array(uvs), 2));
  const allIndices = new Uint16Array(indices);
  const drawIndices = new Uint16Array(allIndices.length);
  const indexAttribute = new BufferAttribute(drawIndices, 1);
  indexAttribute.setUsage(DynamicDrawUsage);
  geometry.setIndex(indexAttribute);
  geometry.setDrawRange(0, 0);
  geometry.boundingSphere = new Sphere(new Vector3(), 150);
  const boneTexture = new DataTexture(new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]), 4, 1, RGBAFormat, FloatType);
  boneTexture.needsUpdate = true;
  const worldMatrix = new Matrix4();
  const view: ClothView = { positions, normals, originX: 0, originZ: 0, triangleCount: 0, needsReindex: true, mesh: null };
  let minVertex = 0;
  let maxVertex = 0;
  let atlasJob: ReturnType<typeof paintClothAtlas> | 0 | null = null;
  const setSheetArt: SetSheetArt = (sheet, artKey, isMirrored) => {
    const [x, y, w, h] = clothAtlasRects[artKey];
    const uvAttribute = geometry.attributes.aT as BufferAttribute;
    for (let j = 0; j < sheet.rows; j++) {
      for (let i = 0; i < sheet.columns; i++) {
        uvAttribute.setXY(
          sheet.firstVertex + j * sheet.columns + i,
          (x + 1 + (w - 2) * (isMirrored ? 1 - i / (sheet.columns - 1) : i / (sheet.columns - 1))) / 1024,
          (y + 1 + ((h - 2) * j) / (sheet.rows - 1)) / 512,
        );
      }
    }
    uvAttribute.needsUpdate = true;
  };
  const moveOriginTo = (player: { x: number; y: number }) => {
    if (Math.abs(player.x - view.originX) > 300 || Math.abs(player.y + view.originZ) > 300) {
      view.originX = Math.round(player.x);
      view.originZ = Math.round(-player.y);
      worldMatrix.makeTranslation(view.originX, 0, view.originZ);
    }
  };
  const buildMesh = () => {
    atlasJob = atlasJob || paintClothAtlas();
    const atlasStep = atlasJob.next();
    if (!atlasStep.done) {
      return false;
    }
    atlasJob = 0;
    view.mesh = addMesh(
      geometry,
      personVertex,
      personFragment,
      {
        uW: {
          value: worldMatrix,
        },
        uBn: {
          value: boneTexture,
        },
        uAt: {
          value: atlasStep.value,
        },
      },
      '',
      {
        refl: false,
      },
    );
    return true;
  };
  const isMeshNeeded = () => !view.mesh && atlasJob !== 0;
  const writeIndex = () => {
    let written = 0;
    minVertex = vertexCount;
    maxVertex = 0;
    const appendRange = (part: ClothPart) => {
      if (part.on) {
        minVertex = Math.min(minVertex, part.firstVertex);
        maxVertex = Math.max(
          maxVertex,
          part.endVertex ||
            (part.endVertex =
              allIndices.subarray(part.firstIndex, part.endIndex).reduce((maxIndex, index) => Math.max(maxIndex, index), 0) + 1),
        );
        drawIndices.set(allIndices.subarray(part.firstIndex, part.endIndex), written);
        written += part.endIndex - part.firstIndex;
      }
    };
    sheets.forEach(appendRange);
    rods.forEach(appendRange);
    umbrellas.forEach(appendRange);
    view.triangleCount = written / 3;
    geometry.setDrawRange(0, written);
    indexAttribute.needsUpdate = true;
  };
  const uploadChanges = () => {
    if (view.needsReindex) {
      view.needsReindex = false;
      writeIndex();
    }
    if (view.triangleCount) {
      for (const attribute of [positionAttribute, normalAttribute]) {
        attribute.clearUpdateRanges();
        attribute.addUpdateRange(minVertex * 3, (maxVertex - minVertex) * 3);
        attribute.needsUpdate = true;
      }
    }
  };
  return { view, geometry, setSheetArt, moveOriginTo, isMeshNeeded, buildMesh, uploadChanges };
}
