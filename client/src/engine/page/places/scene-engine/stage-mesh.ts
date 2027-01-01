import { BufferAttribute, BufferGeometry, DataTexture, FloatType, Matrix4, RGBAFormat, Sphere, Vector3 } from 'three';
import { POSE_BONE_COUNT } from '../../people/arm-reach.ts';
import personFragment from '../../people/shaders/person.frag.wgsl';
import personVertex from '../../people/shaders/person.vert.wgsl';
import type { Player } from '../../player/placement.ts';
import type { Scene, SceneTools } from '../scene-engine.ts';
import type { MeshBuffers } from './mesh-buffers.ts';
import type { Stage } from './stage.ts';
import type { EngineMaterial } from '../../render/materials.ts';

const releaseAfterUpload = (attribute: BufferAttribute) => {
  attribute.onUpload(function (this: BufferAttribute) {
    this.array = new (this.array.constructor as Float32ArrayConstructor)(0);
  });
  return attribute;
};

/** картинка обрезана по высоте: растягивает координаты под неё */
const fitUvsToAtlas = (uvs: number[], atlasHeight: number) => {
  if (atlasHeight < 1024) {
    for (let i = 1; i < uvs.length; i += 2) {
      if (uvs[i] >= 0 && uvs[i - 1] >= 0) {
        uvs[i] *= 1024 / atlasHeight;
      }
    }
  }
};

/** переносит накопленные массивы в геометрию и опустошает их */
const takeGeometries = (buffers: MeshBuffers) => {
  const { positions, normals, colors, boneAttr, uvs, indices, airIndices } = buffers;
  const geometry = new BufferGeometry();
  const setFloatAttribute = (attributeName: string, source: number[], itemSize: number) =>
    geometry.setAttribute(attributeName, releaseAfterUpload(new BufferAttribute(new Float32Array(source), itemSize)));
  setFloatAttribute('position', positions, 3);
  setFloatAttribute('normal', normals, 3);
  setFloatAttribute('color', colors, 4);
  setFloatAttribute('aB', boneAttr, 3);
  setFloatAttribute('aT', uvs, 2);
  const solidIndexCount = indices.length;
  const airGeometry = airIndices.length ? new BufferGeometry() : null;
  if (airGeometry) {
    for (const attributeName in geometry.attributes) {
      airGeometry.setAttribute(attributeName, geometry.attributes[attributeName]);
    }
    airGeometry.setIndex(releaseAfterUpload(new BufferAttribute(new Uint32Array(airIndices), 1)));
  }
  geometry.setIndex(releaseAfterUpload(new BufferAttribute(new Uint32Array(indices), 1)));
  for (const buffer of [positions, normals, colors, boneAttr, uvs, indices, airIndices]) {
    buffer.length = 0;
  }
  return { geometry, airGeometry, solidIndexCount };
};

interface StageBones {
  stage: Stage;
  bones: Matrix4[];
  baseZ: number;
  player: Player;
  motionSlot?: SceneTools['motionSlot'];
}

interface BoneFlushOptions extends StageBones {
  boneData: Float32Array;
  boneTexture: DataTexture;
}

/** пишет кости в текстуру, а движущимся рядом с игроком даёт номер для сглаживания */
const createBoneFlush = ({ stage, bones, boneData, boneTexture, baseZ, player, motionSlot }: BoneFlushOptions) => {
  const boneCount = boneData.length / 16;
  const assignMotion = (target: { motionTrack?: number[] }, firstBone: number, boneSpan: number, x: number, y: number, z: number) => {
    const worldPoint = stage.world(x, z);
    const slot = motionSlot!(target, worldPoint[0], worldPoint[1], baseZ + y);
    if (slot) {
      stage.hasMotionSlots = 1;
      for (let i = 0; i < boneSpan; i++) {
        boneData[(firstBone + i) * 16 + 7] = slot;
      }
    }
  };
  return () => {
    if (!stage.dirty) {
      if (stage.hasMotionSlots) {
        stage.hasMotionSlots = 0;
        for (let i = 0; i < boneCount; i++) {
          boneData[i * 16 + 7] = 0;
        }
        boneTexture.needsUpdate = true;
      }
      return;
    }
    stage.dirty = false;
    for (let i = 0; i < boneCount; i++) {
      boneData.set(bones[i].elements, i * 16);
    }
    stage.hasMotionSlots = 0;
    if (motionSlot) {
      const [camX, camZ] = stage.at(player.x, player.y);
      for (const bubble of stage.bubbles) {
        if (bubble.b) {
          const elements = bones[bubble.b.boneIndex].elements;
          if (Math.abs(elements[12] - camX) < 24 && Math.abs(elements[14] - camZ) < 24) {
            assignMotion(bubble, bubble.b.boneIndex, 1, elements[12], elements[13], elements[14]);
          }
        }
      }
      for (const man of stage.people) {
        const elements = bones[man.firstBone].elements;
        if (Math.abs(elements[12] - camX) < 12 && Math.abs(elements[14] - camZ) < 12) {
          assignMotion(man, man.firstBone, POSE_BONE_COUNT, elements[12], elements[13], elements[14]);
        }
      }
    }
    boneTexture.needsUpdate = true;
  };
};

interface FinishOptions extends StageBones {
  def: Scene;
  yawRad: number;
  buffers: MeshBuffers;
  texture: DataTexture;
  atlasHeight: number;
  addMesh: SceneTools['addMesh'];
}

/** собирает меш сценки из накопленных массивов */
export function finishStage({ stage, def, baseZ, yawRad, bones, buffers, texture, atlasHeight, addMesh, player, motionSlot }: FinishOptions) {
  fitUvsToAtlas(buffers.uvs, atlasHeight);
  const { geometry, airGeometry, solidIndexCount } = takeGeometries(buffers);
  geometry.boundingSphere = new Sphere(new Vector3(def.x, baseZ + 4, -def.y), def.size || 30);
  const boneCount = bones.length;
  const boneData = new Float32Array(boneCount * 16);
  const boneTexture = new DataTexture(boneData, 4, boneCount, RGBAFormat, FloatType);
  boneTexture.needsUpdate = true;
  const uniforms = {
    uW: {
      value: new Matrix4().makeTranslation(def.x, baseZ, -def.y).multiply(new Matrix4().makeRotationY(Math.PI - yawRad)),
    },
    uBn: {
      value: boneTexture,
    },
    uAt: {
      value: texture,
    },
    uSn: {
      value: def.level || (def.z || 0) < -1 ? 0 : 1,
    },
  };
  const mesh = addMesh(geometry, personVertex, personFragment, uniforms, '', {
    refl: !!def.refl,
  });
  mesh.userData.lastShadowCascade = def.lastShadowCascade ?? 1;
  (mesh.material as EngineMaterial).userData.ok?.want(3);
  stage.airMesh = null;
  if (airGeometry) {
    airGeometry.boundingSphere = geometry.boundingSphere;
    stage.airMesh = addMesh(
      airGeometry,
      personVertex,
      personFragment,
      uniforms,
      `#define AIR
`,
      {
        refl: false,
        noShadow: true,
        transparent: true,
        depthWrite: false,
        renderOrder: 3,
      },
    );
  }
  stage.flush = createBoneFlush({ stage, bones, boneData, boneTexture, baseZ, player, motionSlot });
  stage.sceneMesh = mesh;
  stage.tris = solidIndexCount / 3;
  stage.free = () => {
    boneTexture.dispose();
    texture.dispose();
  };
  stage.act.tick?.(-1, 0, stage);
  stage.flush();
  return stage;
}
