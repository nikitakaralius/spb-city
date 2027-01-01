import { BufferAttribute, BufferGeometry, DataTexture, DynamicDrawUsage, FloatType, Matrix4, RGBAFormat, Sphere, Vector3 } from 'three';
import personFragment from '../../../people/shaders/person.frag.wgsl';
import personVertex from '../../../people/shaders/person.vert.wgsl';
import type { addMesh as AddMeshFunction } from '../../../render/mesh-registry.ts';
import type { MergedVertices, createSlotGeometry } from './slot-geometry.ts';

/** Ставит слот: поворот девятью числами, место и масштаб. */
export type SetSlotTransform = (slot: number, rotation: ArrayLike<number>, x: number, y: number, z: number, scale?: number) => void;

export type HideSlot = (slot: number) => void;

const createVertexGeometry = (merged: MergedVertices) => {
  const geometry = new BufferGeometry();
  const setFloatAttribute = (attributeName: string, source: number[], itemSize: number) =>
    geometry.setAttribute(attributeName, new BufferAttribute(new Float32Array(source), itemSize));
  const vertexCount = merged.pos.length / 3;
  setFloatAttribute('position', merged.pos, 3);
  setFloatAttribute('normal', merged.normals, 3);
  setFloatAttribute('color', merged.colors, 4);
  setFloatAttribute('aB', merged.boneIndices, 3);
  setFloatAttribute('aT', new Array(vertexCount * 2).fill(-1), 2);
  if (vertexCount > 65535) {
    throw Error('предметы: больше 65535 вершин');
  }
  geometry.boundingSphere = new Sphere(new Vector3(), 160);
  return geometry;
};

/** рисует все слоты одной сеткой: матрицы лежат в текстуре, спрятанные слоты выпадают из индексов */
export function createSlotMesh({ merged, indexStart, indexEnd, slotCount }: ReturnType<typeof createSlotGeometry>, addMesh: typeof AddMeshFunction) {
  const boneData = new Float32Array(slotCount * 16);
  const boneTexture = new DataTexture(boneData, 4, slotCount, RGBAFormat, FloatType);
  boneTexture.needsUpdate = true;
  const whiteTexture = new DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1);
  whiteTexture.needsUpdate = true;
  const geometry = createVertexGeometry(merged);
  const vertexCount = geometry.attributes.position.count;
  const totalIndexCount = merged.indices.length;
  const allIndices = new Uint16Array(merged.indices);
  const drawIndices = new Uint16Array(allIndices.length);
  const indexAttribute = new BufferAttribute(drawIndices, 1);
  const isSlotVisible = new Uint8Array(slotCount);
  indexAttribute.setUsage(DynamicDrawUsage);
  geometry.setIndex(indexAttribute);
  const view = {
    originX: 0,
    originZ: 0,
    triangleCount: 0,
    needsReindex: true,
    needsBoneUpload: true,
  };
  const rebuildIndices = () => {
    view.needsReindex = false;
    let written = 0;
    for (let slot = 1; slot < slotCount; slot++) {
      if (isSlotVisible[slot]) {
        drawIndices.set(allIndices.subarray(indexStart[slot], indexEnd[slot]), written);
        written += indexEnd[slot] - indexStart[slot];
      }
    }
    view.triangleCount = written / 3;
    geometry.setDrawRange(0, written);
    indexAttribute.clearUpdateRanges();
    indexAttribute.addUpdateRange(0, written);
    indexAttribute.needsUpdate = true;
    mesh.userData.on = written > 0;
  };
  for (const key in merged) {
    merged[key as keyof MergedVertices] = null as unknown as number[];
  }
  const worldMatrix = new Matrix4();
  const mesh = addMesh(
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
        value: whiteTexture,
      },
    },
    '',
    {
      refl: false,
    },
  );
  const setSlotTransform: SetSlotTransform = (slot, rotation, x, y, z, scale = 1) => {
    const offset = slot * 16;
    boneData[offset] = rotation[0] * scale;
    boneData[offset + 1] = rotation[3] * scale;
    boneData[offset + 2] = rotation[6] * scale;
    boneData[offset + 3] = 0;
    boneData[offset + 4] = rotation[1] * scale;
    boneData[offset + 5] = rotation[4] * scale;
    boneData[offset + 6] = rotation[7] * scale;
    boneData[offset + 7] = 0;
    boneData[offset + 8] = rotation[2] * scale;
    boneData[offset + 9] = rotation[5] * scale;
    boneData[offset + 10] = rotation[8] * scale;
    boneData[offset + 11] = 0;
    boneData[offset + 12] = x - view.originX;
    boneData[offset + 13] = y;
    boneData[offset + 14] = z - view.originZ;
    boneData[offset + 15] = 1;
    view.needsBoneUpload = true;
    if (!isSlotVisible[slot]) {
      isSlotVisible[slot] = 1;
      view.needsReindex = true;
    }
  };
  const hideSlot: HideSlot = (slot) => {
    if (isSlotVisible[slot]) {
      isSlotVisible[slot] = 0;
      view.needsReindex = true;
      boneData[slot * 16 + 15] = 0;
    }
  };
  const moveOriginTo = (player: { x: number; y: number }) => {
    if (Math.abs(player.x - view.originX) > 300 || Math.abs(-player.y - view.originZ) > 300) {
      const originX = Math.round(player.x);
      const originZ = Math.round(-player.y);
      for (let slot = 0; slot < slotCount; slot++) {
        if (boneData[slot * 16 + 15]) {
          boneData[slot * 16 + 12] += view.originX - originX;
          boneData[slot * 16 + 14] += view.originZ - originZ;
        }
      }
      view.originX = originX;
      view.originZ = originZ;
      worldMatrix.makeTranslation(originX, 0, originZ);
      view.needsBoneUpload = true;
    }
  };
  const uploadChanges = () => {
    if (view.needsReindex) {
      rebuildIndices();
    }
    if (view.needsBoneUpload) {
      view.needsBoneUpload = false;
      boneTexture.needsUpdate = true;
    }
  };
  const getSizes = () => [totalIndexCount / 3, view.triangleCount, slotCount, vertexCount];
  return { mesh, geometry, view, setSlotTransform, hideSlot, moveOriginTo, uploadChanges, getSizes };
}
