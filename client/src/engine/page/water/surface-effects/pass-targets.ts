import {
  BufferGeometry,
  LinearFilter,
  LinearMipmapLinearFilter,
  Mesh,
  RepeatWrapping,
  Scene,
  UnsignedByteType,
  WebGLRenderTarget,
} from 'three';
import type { RawShaderMaterial, RenderTargetOptions } from 'three';
import type { Renderer } from '../../gpu/renderer.ts';

export const makeByteTarget = (width: number, height: number, options: RenderTargetOptions = {}) =>
  new WebGLRenderTarget(width, height, {
    depthBuffer: false,
    type: UnsignedByteType,
    minFilter: LinearFilter,
    magFilter: LinearFilter,
    ...options,
  });

/** повторяющаяся текстура ряби */
export const makeRippleTarget = () =>
  makeByteTarget(512, 512, {
    wrapS: RepeatWrapping,
    wrapT: RepeatWrapping,
    minFilter: LinearMipmapLinearFilter,
    generateMipmaps: true,
    anisotropy: 4,
  });

export const clearTarget = (renderer: Renderer, target: WebGLRenderTarget | null) => {
  renderer.setRenderTarget(target);
  renderer.setClearColor(0, 0);
  renderer.clear();
};

/** сцена из одного меша для отрисовки в текстуру */
export const makeSingleMeshScene = (material: RawShaderMaterial): [Scene, Mesh] => {
  const scene = new Scene();
  const mesh = new Mesh(new BufferGeometry(), material);
  mesh.frustumCulled = false;
  scene.add(mesh);
  return [scene, mesh];
};
