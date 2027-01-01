import { DynamicDrawUsage } from 'three';
import treeFragment from '../shaders/tree.frag.wgsl';
import treeVertex from '../shaders/tree.vert.wgsl';
import type { Player } from '../../player/placement.ts';
import type { Uniform } from '../../render/shared-uniforms.ts';
import type { PlantSpecies, TreeUniforms } from '../greenery.ts';
import type { MeshTools } from './falling-leaves.ts';
import type { PlantBucket } from './plant-buckets.ts';
import type { BufferAttribute, Vector3 } from 'three';

const isSphereVisible = (planes: ArrayLike<number>, x: number, y: number, z: number, radius: number) => {
  for (let plane = 0; plane < 16; plane += 4) {
    if (planes[plane] * x + planes[plane + 1] * y + planes[plane + 2] * z + planes[plane + 3] < -radius) {
      return false;
    }
  }
  return true;
};

/** сдвинулся ли взгляд настолько, что отсев пора повторить */
const hasFrustumMoved = (planes: ArrayLike<number>, savedPlanes: ArrayLike<number>, player: Player) => {
  const eyeX = player.x;
  const eyeY = player.cameraHeight || 0;
  const eyeZ = -player.y;
  let isChanged = false;
  for (let planeOffset = 0; planeOffset < 16 && !isChanged; planeOffset += 4) {
    const deltaX = planes[planeOffset] - savedPlanes[planeOffset];
    const deltaY = planes[planeOffset + 1] - savedPlanes[planeOffset + 1];
    const deltaZ = planes[planeOffset + 2] - savedPlanes[planeOffset + 2];
    isChanged =
      Math.abs(deltaX) + Math.abs(deltaY) + Math.abs(deltaZ) > 0.03 ||
      Math.abs(deltaX * eyeX + deltaY * eyeY + deltaZ * eyeZ + planes[planeOffset + 3] - savedPlanes[planeOffset + 3]) > 1.5;
  }
  return isChanged;
};

const uploadVisible = (buckets: PlantBucket[], passIndex: number) => {
  for (const bucket of buckets) {
    const mesh = bucket.passMeshes[passIndex];
    if (!mesh) {
      continue;
    }
    const visibleCount = mesh.userData.visibleCount;
    const geometry = mesh.geometry;
    geometry.instanceCount = visibleCount;
    if (visibleCount) {
      for (const attributeKey of ['iA', 'iB']) {
        const attribute = geometry.attributes[attributeKey] as BufferAttribute;
        attribute.clearUpdateRanges();
        attribute.addUpdateRange(0, visibleCount * 4);
        attribute.needsUpdate = true;
      }
    }
  }
};

interface CullingParts extends MeshTools {
  player: Player;
  treeUniforms: TreeUniforms;
  originUniform: Uniform<Vector3>;
  species: PlantSpecies[];
  buckets: PlantBucket[];
}

/** Проход: кадр или один из двух каскадов тени; savedPlanes: взгляд прошлого отсева. */
interface CullPass {
  passIndex: number;
  savedPlanes: Float64Array;
  layoutVersion: number;
}

/** отсекает растения отдельно для кадра и двух теней и держит их меши */
export function createPassCulling({ addToScene, setBoundingSphere, makeInstanced, player, treeUniforms, originUniform, species, buckets }: CullingParts) {
  const culling = {
    layoutVersion: 0,
    createBucketMesh,
  };
  const cullPasses = [0, 1, 2].map((passIndex): CullPass => ({
    passIndex,
    savedPlanes: new Float64Array(16),
    layoutVersion: -1,
  }));
  function createBucketMesh(bucket: PlantBucket, pass: number, count: number) {
    const capacity = Math.max(64, 1 << Math.ceil(Math.log2(count + 8)));
    const instancedGeometry = makeInstanced(
      species[bucket.kind].g[bucket.lodLevel],
      new Float32Array(capacity * 4),
      new Float32Array(capacity * 4),
      0,
    );
    (instancedGeometry.attributes.iA as BufferAttribute).setUsage(DynamicDrawUsage);
    (instancedGeometry.attributes.iB as BufferAttribute).setUsage(DynamicDrawUsage);
    setBoundingSphere(instancedGeometry, 0, 0, 0, 1000000);
    if ((pass || bucket.lodLevel) && bucket.kind == 6) {
      instancedGeometry.setDrawRange(0, 30);
    }
    let bucketMesh = bucket.passMeshes[pass];
    if (bucketMesh) {
      const oldGeometry = bucketMesh.geometry;
      bucketMesh.geometry = instancedGeometry;
      for (const attributeName in oldGeometry.attributes) {
        if (attributeName != 'iA' && attributeName != 'iB') {
          oldGeometry.deleteAttribute(attributeName);
        }
      }
      oldGeometry.index = null;
      oldGeometry.dispose();
      bucketMesh.userData.cap = capacity;
      return bucketMesh;
    }
    const cullPass = cullPasses[pass];
    bucketMesh = bucket.passMeshes[pass] = addToScene(
      instancedGeometry,
      treeVertex,
      treeFragment,
      {
        uO: originUniform,
        ...treeUniforms,
      },
      '',
      {
        refl: false,
        alphaToCoverage: true,
      },
    );
    if (!pass) {
      bucket.mainMesh = bucketMesh;
    }
    Object.assign(bucketMesh.userData, {
      lastShadowCascade: 1,
      cap: capacity,
      visibleCount: 0,
      cut: (renderKind: string, cascade: number, frustum: ArrayLike<number>) =>
        (pass ? renderKind == 'd' && cascade == pass - 1 : renderKind == 'm') &&
        (cullForPass(cullPass, frustum), bucketMesh.userData.visibleCount > 0),
    });
    return bucketMesh;
  }
  function copyVisible(sourceBucket: PlantBucket, passIndex: number, planes: ArrayLike<number>) {
    const originX = originUniform.value.x;
    const originZ = originUniform.value.z;
    const targetBucket = passIndex == 2 && sourceBucket.kind < 6 ? buckets[sourceBucket.kind * 2 + 1] : sourceBucket;
    const sourceA = sourceBucket.placements!;
    const sourceB = sourceBucket.parameters!;
    const plantType = sourceBucket.kind;
    const targetMesh = targetBucket.passMeshes[passIndex];
    if (!targetMesh) {
      return;
    }
    const targetGeometry = targetMesh.geometry;
    const dataA = targetGeometry.attributes.iA.array;
    const dataB = targetGeometry.attributes.iB.array;
    let written = targetMesh.userData.visibleCount;
    for (let sourceOffset = 0; sourceOffset < sourceBucket.plantCount * 4; sourceOffset += 4) {
      const treeScale = sourceB[sourceOffset];
      const radius = 6.5 + (plantType < 6 ? treeScale * 0.8 : plantType == 6 ? 2 : plantType == 7 ? 6 : 3);
      const worldX = sourceA[sourceOffset] + originX;
      const worldY = sourceA[sourceOffset + 1] + (plantType < 6 ? treeScale * 0.5 : plantType == 7 ? 4 : 1);
      const worldZ = sourceA[sourceOffset + 2] + originZ;
      if (!isSphereVisible(planes, worldX, worldY, worldZ, radius)) {
        continue;
      }
      const writeOffset = written++ * 4;
      for (let component = 0; component < 4; component++) {
        dataA[writeOffset + component] = sourceA[sourceOffset + component];
        dataB[writeOffset + component] = sourceB[sourceOffset + component];
      }
    }
    targetMesh.userData.visibleCount = written;
  }
  function cullForPass(pass: CullPass, planes: ArrayLike<number>) {
    const savedPlanes = pass.savedPlanes;
    if (pass.layoutVersion == culling.layoutVersion && !hasFrustumMoved(planes, savedPlanes, player)) {
      return;
    }
    pass.layoutVersion = culling.layoutVersion;
    for (let i = 0; i < 16; i++) {
      savedPlanes[i] = planes[i];
    }
    for (const bucket of buckets) {
      if (bucket.passMeshes[pass.passIndex]) {
        bucket.passMeshes[pass.passIndex]!.userData.visibleCount = 0;
      }
    }
    for (const sourceBucket of buckets) {
      if (sourceBucket.plantCount) {
        copyVisible(sourceBucket, pass.passIndex, planes);
      }
    }
    uploadVisible(buckets, pass.passIndex);
  }
  return culling;
}
