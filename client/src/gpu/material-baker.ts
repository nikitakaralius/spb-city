import { BufferGeometry, Camera, Color, GLSL3, LinearFilter, LinearMipmapLinearFilter, Mesh, NearestFilter, NoBlending, RawShaderMaterial, RepeatWrapping, Scene, UnsignedByteType, Vector2, Vector4, WebGLArrayRenderTarget, WebGLRenderTarget } from 'three';
import { bakeShaders, layerCount, layerNumbers } from '../engine/page/render/material-bake.ts';
import type { MaterialBaker } from '../engine/page/render/material-bake.ts';
import type { Texture, WebGLRenderer } from 'three';

const FLAT_LAYER = 13;
const ALL = [13, 3, 0, 4, 5, 2, 1, 6, 9, 8, 10, 12, 16, 7, 11, 14, 15];

/** Печёт слои узоров (штукатурка, гранит, асфальт) по одному за вызов. */
export const createGpuMaterialBaker = (renderer: WebGLRenderer, done: (texture: Texture) => void) => {
  const scene = new Scene();
  const camera = new Camera();
  const triangle = new BufferGeometry();
  triangle.setDrawRange(0, 3);
  const mesh = new Mesh(triangle);
  mesh.frustumCulled = false;
  scene.add(mesh);
  const blank = new Color();
  const size = { value: new Vector2() };
  const strength = { value: new Vector4() };
  const height: { value: Texture | null } = { value: null };
  const create = (fragmentShader: string) =>
    new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: bakeShaders.vertex,
      fragmentShader,
      uniforms: { uZ: size, uK: strength, tH: height },
      blending: NoBlending,
      depthTest: false,
      depthWrite: false,
    });
  const slopes = create(bakeShaders.slopes);
  const layers: RawShaderMaterial[] = [];
  let baked: WebGLArrayRenderTarget | null = null;
  let heights: WebGLRenderTarget | null = null;
  let queue: number[] = [];

  const draw = (material: RawShaderMaterial, target: WebGLRenderTarget, layer = 0) => {
    mesh.material = material;
    renderer.setRenderTarget(target, layer);
    renderer.render(scene, camera);
  };

  const createTargets = (pixels: number) => {
    baked?.dispose();
    heights?.dispose();
    baked = new WebGLArrayRenderTarget(pixels, pixels, layerCount, {
      depthBuffer: false,
      type: UnsignedByteType,
      generateMipmaps: true,
      minFilter: LinearMipmapLinearFilter,
      magFilter: LinearFilter,
      wrapS: RepeatWrapping,
      wrapT: RepeatWrapping,
    });
    heights = new WebGLRenderTarget(pixels, pixels, { depthBuffer: false, minFilter: NearestFilter, magFilter: NearestFilter, wrapS: RepeatWrapping, wrapT: RepeatWrapping });
    for (let layer = 0; layer < layerCount; layer++) {
      const alpha = layer === 16 ? 1 : 0.5;
      renderer.setRenderTarget(baked, layer);
      // рендер сам умножит цвет на прозрачность
      renderer.setClearColor(blank.setRGB(0.5 / alpha, 0.5 / alpha, 1 / alpha), alpha);
      renderer.clear();
    }
  };

  const setAnisotropy = (anisotropy: number) => {
    if (baked) baked.texture.anisotropy = anisotropy;
  };

  const baker = {
    start: (pixels: number, anisotropy: number) => {
      if (baked?.width !== pixels) {
        createTargets(pixels);
        size.value.x = pixels;
        queue = ALL.slice();
      }
      setAnisotropy(anisotropy);
    },
    step: () => {
      const layer = queue.shift();
      if (layer === undefined) return false;
      const { tile, depth, occlusion, slope } = layerNumbers(layer);
      size.value.y = depth;
      const material = (layers[layer] ??= create(bakeShaders.layer(layer)));
      if (layer === FLAT_LAYER) {
        draw(material, baked!, layer);
      } else {
        draw(material, heights!);
        strength.value.set(tile, occlusion, slope, 0);
        height.value = heights!.texture;
        draw(slopes, baked!, layer);
      }
      done(baked!.texture);
      return true;
    },
    get left() {
      return queue.length;
    },
    get texture() {
      return baked?.texture ?? null;
    },
    setAnisotropy,
  };
  return baker as unknown as MaterialBaker;
};
