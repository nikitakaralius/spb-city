import type { Vector3 } from 'three';
import aerialCloudFragment from '../../shaders/clouds/aerial-cloud.frag.wgsl';
import aerialCloudVertex from '../../shaders/clouds/aerial-cloud.vert.wgsl';
import { clamp } from '../../../shared/math/scalar.ts';
import { CLOUD_WIND } from './cloud-state.ts';
import type { Data3DTexture } from 'three';
import type { Uniform } from '../../render/shared-uniforms.ts';
import type { WeatherParts } from '../system.ts';

/** слой облаков под игроком на большой высоте */
export function createAerialClouds({ three, makeMaterial, qualityLevel, scene, weather, cloudUniforms, cloudParams, clouds, meshes }: WeatherParts) {
  const uniform = <T>(value: T): Uniform<T> => ({
    value,
  });
  const Vector3 = three.Vector3;
  const Vector4 = three.Vector4;
  const aerialUniforms = {
    uN3: uniform<Data3DTexture | null>(null),
    uK0: uniform(new Vector4()),
    uK1: uniform(new Vector4()),
    uO: uniform(new Vector3()),
    uNs: uniform(14),
    uUn: uniform(0),
    uJt: uniform(0),
  };
  return (dt: number, eye: Vector3) => {
    const cloudProximity = clamp((eye.y - 1430) / 350, 0, 1);
    weather.cloudProximity = cloudProximity;
    if (eye.y > 1150 && !meshes.aerial) {
      const geometry = new three.BufferGeometry().setAttribute(
        'position',
        new three.BufferAttribute(new Float32Array([-1, 0, -1, -1, 0, 1, 1, 0, -1, 1, 0, 1]), 3),
      );
      geometry.setIndex([0, 1, 2, 2, 1, 3]);
      meshes.aerial = new three.Mesh(
        geometry,
        makeMaterial(aerialCloudVertex, aerialCloudFragment, aerialUniforms, {
          transparent: true,
          depthWrite: false,
          blending: three.CustomBlending,
          blendSrc: three.SrcAlphaFactor,
          blendDst: three.OneMinusSrcAlphaFactor,
          blendSrcAlpha: three.ConstantAlphaFactor,
          blendAlpha: 0.03,
          blendDstAlpha: three.OneFactor,
        }),
      );
      meshes.aerial.frustumCulled = false;
      meshes.aerial.renderOrder = 7;
      meshes.aerial.visible = false;
      scene.add(meshes.aerial);
    }
    if (
      meshes.aerial &&
      ((meshes.aerial.on = cloudProximity > 0.004 && meshes.aerial.material.userData.ok.isReady && !!cloudUniforms.uN3.value),
      meshes.aerial.on)
    ) {
      const now = performance.now() / 1000;
      aerialUniforms.uN3.value = cloudUniforms.uN3.value;
      aerialUniforms.uK0.value.set(560, 1420, Math.min(cloudParams[2], 0.6) - (qualityLevel() ? 0 : 0.03), cloudParams[3] * 2.4);
      aerialUniforms.uK1.value.set(cloudParams[4] * 0.3, cloudParams[5] * (qualityLevel() ? 1 : 0.6), 0, 0);
      aerialUniforms.uO.value.set(clouds.offset[0] - CLOUD_WIND[0] * now, 0, clouds.offset[1] - CLOUD_WIND[1] * now);
      aerialUniforms.uNs.value = [18, 16, 20, 30][qualityLevel()] || 14;
      meshes.aerial.a = Math.min(1, (meshes.aerial.a || 0) + dt * 0.7);
      aerialUniforms.uUn.value = cloudProximity * cloudProximity * (3 - 2 * cloudProximity) * meshes.aerial.a;
      aerialUniforms.uJt.value = qualityLevel() ? (Math.max(aerialUniforms.uJt.value, 0) + 1) % 16 : -1;
    }
  };
}
