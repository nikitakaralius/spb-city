import { Vector3 } from 'three';
import { bakePoseTexture } from '../../crowd-animation.ts';
import { buildFarPersonMesh } from '../../far-person.ts';
import { buildPersonMesh } from '../../body.ts';
import { pedestrianTypes } from '../pedestrian-types.ts';
import { buildCombinedPerson } from './combined-person.ts';
import { makePersonGeometry } from './person-geometry.ts';
import crowdFragment from './shaders/crowd.frag.wgsl';
import crowdVertex from './shaders/crowd.vert.wgsl';
import type { DataTexture, InstancedInterleavedBuffer, InterleavedBufferAttribute } from 'three';
import type { addMesh } from '../../../render/mesh-registry.ts';
import type { EngineMesh } from '../../../render/draw-batching.ts';
import type { BodyOptions } from '../../body/outfit.ts';
import type { SkinMeshBuilder } from '../../mesh-builder.ts';

/** сетка одного вида людей: место под cap человек, занято n, по 20 чисел на каждого в D */
export interface PersonMesh extends EngineMesh {
  cap: number;
  n: number;
  D: InstancedInterleavedBuffer;
  /** треугольников в модели */
  tr: number;
  /** сколько индексов без зонтов */
  dry: number;
}

/** так толпа добавляет сетки: в городе свои, в метро свои */
export type AddMesh = typeof addMesh;

const TYPE_MESH_CAPACITY = 48;

let cachedPoseTexture: DataTexture | null = null;

/** меши прохожих: lodMeshes по подробности (0 вблизи, 2 вдали), typeMeshes по типу человека и сезону */
export function createCrowdMeshes(addMesh: AddMesh) {
  const poseUniform = {
    value: (cachedPoseTexture ||= bakePoseTexture()),
  };
  const typeMeshes: Record<number, PersonMesh> = {};
  const lodMeshes: PersonMesh[] = [];
  const makeMesh = (model: SkinMeshBuilder, capacity: number) => {
    const origin = {
      value: new Vector3(),
    };
    const geometry = makePersonGeometry(model, capacity);
    const mesh = addMesh(
      geometry,
      crowdVertex,
      crowdFragment,
      {
        uO: origin,
        uBn: poseUniform,
      },
      '',
      {},
    ) as PersonMesh;
    mesh.userData.originUniform = origin;
    mesh.userData.on = false;
    mesh.userData.lastShadowCascade = 1;
    mesh.cap = capacity;
    mesh.n = 0;
    mesh.D = (geometry.attributes.iA as InterleavedBufferAttribute).data as InstancedInterleavedBuffer;
    mesh.tr = model.indices.length / 3;
    mesh.dry = model.dry || 0;
    return mesh;
  };
  const getLodMesh = (level: number) => {
    if (lodMeshes[level]) {
      return lodMeshes[level];
    }
    if (level == 2) {
      return (lodMeshes[2] = makeMesh(buildFarPersonMesh(), 260));
    }
    return (lodMeshes[level] = makeMesh(buildCombinedPerson(level), level ? 160 : 60));
  };
  const getTypeMesh = (typeIndex: number, winterFlag: number) => {
    const key = typeIndex * 2 + winterFlag;
    let mesh = typeMeshes[key];
    if (!mesh) {
      const type = pedestrianTypes[typeIndex];
      const options: BodyOptions = {
        opts: 1,
        phone: 1,
        umbrella: 1,
        isFemale: type.isFemale,
        ...(winterFlag ? type.x : type.summerOutfit),
      };
      const model = buildPersonMesh(options, 1);
      model.kid = options.kid;
      mesh = typeMeshes[key] = makeMesh(model, TYPE_MESH_CAPACITY);
    }
    return mesh;
  };
  return { lodMeshes, typeMeshes, getLodMesh, getTypeMesh };
}
