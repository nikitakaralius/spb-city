import cloudDomeFragment from '../../shaders/clouds/cloud-dome.frag.wgsl';
import cloudNoiseFragment from '../../shaders/clouds/cloud-noise.frag.wgsl';
import cloudShadowMapFragment from '../../shaders/clouds/cloud-shadow-map.frag.wgsl';
import lensDropsFragment from '../../shaders/precipitation/lens-drops.frag.wgsl';
import type { EngineMaterial } from '../../render/materials.ts';
import type { WeatherParts } from '../system.ts';

/** материалы облаков и капель на стекле, собираются при первом шаге полной погоды */
export type WeatherMaterials = ReturnType<typeof createWeatherMaterials>['materials'];

type WeatherMaterialsParts = Pick<
  WeatherParts,
  'three' | 'makeMaterial' | 'compileFirst' | 'uniforms' | 'cloudUniforms' | 'fullscreenVertex' | 'noDepth'
>;

export function createWeatherMaterials({ three, makeMaterial, compileFirst, uniforms, cloudUniforms, fullscreenVertex, noDepth }: WeatherMaterialsParts) {
  const materials = {
    noise: undefined as EngineMaterial | undefined,
    dome: undefined as EngineMaterial | undefined,
    shadow: undefined as EngineMaterial | undefined,
    drops: undefined as EngineMaterial | undefined,
    aspect: { value: 1.8 },
    dropsAmount: { value: 0 },
    noiseSlice: { value: 0 },
    shadowArea: { value: new three.Vector4() },
  };
  const buildMaterials = () => {
    materials.noise = makeMaterial(
      fullscreenVertex,
      cloudNoiseFragment,
      {
        uZ: materials.noiseSlice,
      },
      noDepth,
    );
    materials.dome = makeMaterial(fullscreenVertex, cloudDomeFragment, cloudUniforms, noDepth);
    materials.shadow = makeMaterial(
      fullscreenVertex,
      cloudShadowMapFragment,
      {
        ...cloudUniforms,
        uSp: materials.shadowArea,
      },
      noDepth,
    );
    materials.drops = makeMaterial(
      fullscreenVertex,
      lensDropsFragment,
      {
        uAs: materials.aspect,
        uDk: materials.dropsAmount,
      },
      noDepth,
    );
    if (compileFirst) {
      compileFirst([materials.noise, materials.dome, materials.shadow]);
    }
    const pixel = new Uint8Array([0, 0, 0, 0]);
    const blankTexture = new three.DataTexture(pixel, 1, 1);
    blankTexture.needsUpdate = true;
    uniforms.uClA.value = uniforms.uClB.value = uniforms.uClS.value = blankTexture;
  };
  return { materials, buildMaterials };
}
