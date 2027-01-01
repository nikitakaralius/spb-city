import exposureVertex from './shaders/exposure.vert.wgsl';
import exposureFragment from './shaders/exposure.frag.wgsl';
import { HalfFloatType, NearestFilter, RawShaderMaterial, Vector4, WebGLRenderTarget } from 'three';
import type { Material, Texture } from 'three';

/** плавная подстройка экспозиции по яркости кадра */
/** Рисует прямоугольник во весь экран данным материалом в данную цель. */
export type ScreenPass = (material: Material, target: WebGLRenderTarget | null) => void;

export class ExposureAdapter {
  /** рисует материалом во весь экран */
  declare pass: ScreenPass;
  declare r: WebGLRenderTarget[];
  declare targetIndex: number;
  declare material: RawShaderMaterial;

  constructor(pass: ScreenPass) {
    this.pass = pass;
    const targetOptions = {
      type: HalfFloatType,
      depthBuffer: false,
      minFilter: NearestFilter,
      magFilter: NearestFilter,
    };
    this.r = [0, 1].map(() => new WebGLRenderTarget(1, 1, targetOptions));
    this.targetIndex = 0;
    this.material = new RawShaderMaterial({
      vertexShader: exposureVertex,
      fragmentShader:
        exposureFragment,
      uniforms: {
        tC: {
          value: null,
        },
        tP: {
          value: null,
        },
        uK: {
          value: new Vector4(),
        },
      },
      depthTest: false,
      depthWrite: false,
    });
  }
  get texture() {
    return this.r[this.targetIndex].texture;
  }
  step(sceneTexture: Texture, keyA: number, keyB: number, dt: number, isInstant: boolean) {
    const uniforms = this.material.uniforms;
    uniforms.tC.value = sceneTexture;
    uniforms.tP.value = this.texture;
    uniforms.uK.value.set(keyA, keyB, isInstant ? 1 : 1 - Math.exp(-dt * 1.6), 0);
    this.targetIndex ^= 1;
    this.pass(this.material, this.r[this.targetIndex]);
  }
}
