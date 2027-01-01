import { BufferAttribute, BufferGeometry, Camera, GLSL3, Mesh, RawShaderMaterial, Scene } from 'three';
import screenVertex from '../../shaders/postprocess/screen.vert.glsl';
import postPrecisionPrefix from '../../shaders/post-effects/precision.glsl';
import type { Material, ShaderMaterialParameters, WebGLRenderTarget } from 'three';
import type { PostUniforms } from './uniforms.ts';
import type { UniformMap } from '../three-internals.ts';
import type { Renderer } from '../../gpu/renderer.ts';

/** рисование на весь экран и кэш материалов: собирает шейдер заранее и держит прежний, пока новый не готов */
export type ScreenMaterials = ReturnType<typeof createScreenMaterials>;

interface PassMaterialConfig {
  vertexShader?: string;
  materialOptions?: ShaderMaterialParameters;
}

interface ScreenMaterialsParts {
  renderer: Renderer;
  uniforms: PostUniforms;
}

export function createScreenMaterials({ renderer, uniforms }: ScreenMaterialsParts) {
  const quadScene = new Scene();
  const quadMesh = new Mesh(
    new BufferGeometry().setAttribute('position', new BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3)),
  );
  const quadCamera = new Camera();
  quadMesh.frustumCulled = false;
  quadScene.add(quadMesh);
  const materialCache = new Map<string, RawShaderMaterial>();
  const getMaterial = (key: string, fragmentSource: string | (() => string), makeUniforms: () => UniformMap, config: PassMaterialConfig = {}) => {
    let material = materialCache.get(key);
    if (!material) {
      material = new RawShaderMaterial({
        glslVersion: GLSL3,
        vertexShader: postPrecisionPrefix + (config.vertexShader || screenVertex),
        fragmentShader: typeof fragmentSource == 'function' ? fragmentSource() : fragmentSource,
        uniforms: {
          ...uniforms,
          ...makeUniforms(),
        },
        depthTest: false,
        depthWrite: false,
        ...config.materialOptions,
      });
      material.userData.cacheKey = key;
      materialCache.set(key, material);
    }
    return material;
  };
  const isCompiled = (material: RawShaderMaterial): number => {
    const info = material.userData;
    if (info.r === undefined) {
      info.r = 0;
      const compileScene = new Scene();
      compileScene.add(new Mesh(quadMesh.geometry, material));
      renderer.compileAsync(compileScene).then(
        () => {
          info.r = 1;
        },
        () => {},
      );
    }
    return info.r;
  };
  const stickyMaterials: Record<string, RawShaderMaterial> = {};
  const keepCompiled = (slot: string, material: RawShaderMaterial) =>
    isCompiled(material) || !stickyMaterials[slot] ? (stickyMaterials[slot] = material) : stickyMaterials[slot];
  const drawPass = (material: Material, target: WebGLRenderTarget | null) => {
    quadMesh.material = material;
    renderer.setRenderTarget(target);
    renderer.render(quadScene, quadCamera);
  };
  const drawFresh = (material: Material, target: WebGLRenderTarget | null) => {
    quadMesh.material = material;
    renderer.setRenderTarget(target);
    if (target) {
      renderer.forgetColor();
    }
    renderer.render(quadScene, quadCamera);
  };
  return { quadScene, quadMesh, quadCamera, getMaterial, isCompiled, keepCompiled, drawPass, drawFresh };
}
