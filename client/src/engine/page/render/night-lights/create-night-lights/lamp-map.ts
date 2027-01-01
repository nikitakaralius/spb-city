import { Camera, GLSL3, Points, RGFormat, RawShaderMaterial, Scene, UnsignedByteType, Vector3, WebGLRenderTarget } from 'three';
import { vectorLength } from '../../../../shared/math/vector-length.ts';
import { LAMP_MAP_SIZE } from '../../../../shared/render/night-lights.ts';
import { additiveBlend, uniformOf } from './light-mesh.ts';
import lampMapFragment from './shaders/lamp-map.frag.glsl';
import lampMapVertex from './shaders/lamp-map.vert.glsl';
import type { BufferGeometry } from 'three';
import type { SharedUniforms } from '../../shared-uniforms.ts';
import type { Renderer } from '../../../gpu/renderer.ts';

/** карта света фонарей вокруг игрока: по ней светлеют дома и улицы */
export function createLampMap({ renderer, sharedUniforms }: { renderer: Renderer; sharedUniforms: SharedUniforms }) {
  let lampMapScene: Scene;
  let lampMapPoints: Points<BufferGeometry, RawShaderMaterial>;
  let lampMapCenter = [1000000000, 0];
  const lampMapCamera = new Camera();
  const lampMapTarget = new WebGLRenderTarget(2048, 2048, {
    depthBuffer: false,
    format: RGFormat,
    type: UnsignedByteType,
  });
  sharedUniforms.uLampF.value = lampMapTarget.texture;
  const fill = (geometry: BufferGeometry) => {
    lampMapScene = new Scene();
    lampMapPoints = new Points(
      geometry,
      new RawShaderMaterial({
        glslVersion: GLSL3,
        vertexShader: lampMapVertex,
        fragmentShader: lampMapFragment,
        uniforms: {
          uO3: uniformOf(new Vector3()),
        },
        ...additiveBlend,
        depthTest: false,
      }),
    );
    lampMapPoints.frustumCulled = false;
    lampMapScene.add(lampMapPoints);
  };
  const step = (x: number, y: number) => {
    if (vectorLength(x - lampMapCenter[0], y - lampMapCenter[1]) > 700) {
      lampMapCenter = [x, y];
      const mapOrigin = lampMapPoints.material.uniforms.uO3.value.set(x, -y, LAMP_MAP_SIZE);
      sharedUniforms.uLampG.value.set(x - LAMP_MAP_SIZE / 2, -y - LAMP_MAP_SIZE / 2, LAMP_MAP_SIZE);
      renderer.setRenderTarget(lampMapTarget);
      renderer.setClearColor(0, 1);
      renderer.clear();
      renderer.render(lampMapScene, lampMapCamera);
    }
  };
  return { fill, step };
}
