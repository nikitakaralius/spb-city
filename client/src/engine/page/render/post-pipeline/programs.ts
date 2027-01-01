import { CustomBlending, OneFactor, Vector2 } from 'three';
import ambientOcclusionFragment from '../../shaders/postprocess/ambient-occlusion.frag.wgsl';
import occlusionBlurFragment from '../../shaders/postprocess/occlusion-blur.frag.wgsl';
import { deviceModeFlags, gs } from '../../ui/graphics-settings.ts';
import average16Fragment from '../../shaders/post-effects/average16.frag.wgsl';
import bloomDownsampleFragment from '../../shaders/post-effects/bloom-downsample.frag.wgsl';
import bloomUpsampleFragment from '../../shaders/post-effects/bloom-upsample.frag.wgsl';
import downsampleColorDepthFragment from '../../shaders/post-effects/downsample-color-depth.frag.wgsl';
import halfResOcclusionFragment from '../../shaders/post-effects/half-res-occlusion.frag.wgsl';
import indirectBlurFragment from '../../shaders/post-effects/indirect-blur.frag.wgsl';
import indirectLightFragment from '../../shaders/post-effects/indirect-light.frag.wgsl';
import lightShaftsFragment from '../../shaders/post-effects/light-shafts.frag.wgsl';
import screenReflectionFragment from '../../shaders/post-effects/screen-reflection.frag.wgsl';
import shaftsBlurFragment from '../../shaders/post-effects/shafts-blur.frag.wgsl';
import starburstFragment from '../../shaders/post-effects/starburst.frag.wgsl';
import temporalAntialiasFragment from '../../shaders/post-effects/temporal-antialias.frag.wgsl';
import wideBloomFragment from '../../shaders/post-effects/wide-bloom.frag.wgsl';
import { makeUniform } from '../shared-uniforms.ts';
import type { ScreenMaterials } from './screen-materials.ts';
import type { SharedUniforms } from '../shared-uniforms.ts';

/** материалы проходов по текущим настройкам графики */
export type PostPrograms = ReturnType<typeof createPrograms>;

interface PostProgramsParts {
  getMaterial: ScreenMaterials['getMaterial'];
  sharedUniforms: SharedUniforms;
}

export const createPrograms = ({ getMaterial, sharedUniforms }: PostProgramsParts) => {
  const sharedOnly = () => ({
    ...sharedUniforms,
  });
  const blurUniforms = () => ({
    tA: makeUniform(null),
    uD: makeUniform(new Vector2()),
    uT: makeUniform(1),
  });
  return {
    bloomAverage: () => getMaterial('wd', average16Fragment, blurUniforms),
    wideBloom: () => getMaterial('wb', wideBloomFragment, blurUniforms),
    cheapOcclusion: () =>
      deviceModeFlags.mid()
        ? getMaterial(
            'ao5',
            `#define G4
` + halfResOcclusionFragment,
            () => ({
              uPx: makeUniform(new Vector2()),
            }),
          )
        : getMaterial(
            'ao4',
            `#define G4
` + ambientOcclusionFragment,
            () => ({
              uPx: makeUniform(new Vector2()),
            }),
          ),
    occlusion: () =>
      gs.ao > 1
        ? getMaterial('gtao', halfResOcclusionFragment, () => ({
            uPx: makeUniform(new Vector2()),
          }))
        : getMaterial('ao', ambientOcclusionFragment, () => ({
            uPx: makeUniform(new Vector2()),
          })),
    occlusionBlur: () => getMaterial('bl', occlusionBlurFragment, blurUniforms),
    lightShafts: () => {
      const highShafts = gs.shafts > 1 ? 1 : 0;
      return getMaterial(
        'sh' + highShafts,
        () =>
          `#define NLM 32
#define STN ${highShafts ? 36 : 20}
#define STL ${highShafts ? '700.' : '420.'}
` +
          lightShaftsFragment,
        sharedOnly,
      );
    },
    lightShaftsBlur: () => getMaterial('shb', shaftsBlurFragment, blurUniforms),
    indirectDownsample: () =>
      getMaterial(
        'gi0',
        () =>
          `#define GMX 6.
` + downsampleColorDepthFragment,
        () => ({
          tC: makeUniform(null),
          uPx: makeUniform(new Vector2()),
        }),
      ),
    indirectLight: () =>
      getMaterial('gi1', indirectLightFragment, () => ({
        tA: makeUniform(null),
        uPx: makeUniform(new Vector2()),
      })),
    indirectBlur: () => getMaterial('gib', indirectBlurFragment, blurUniforms),
    screenReflection: () => {
      const highReflections = gs.refl > 2 ? 1 : 0;
      return getMaterial(
        'rf' + highReflections,
        () =>
          `#define SSN ${highReflections ? 26 : 18}
` +
          screenReflectionFragment,
        () => ({
          ...sharedUniforms,
          tC: makeUniform(null),
          uPx: makeUniform(new Vector2()),
        }),
      );
    },
    temporalAntialias: () =>
      getMaterial('taa', temporalAntialiasFragment, () => ({
        tC: makeUniform(null),
        tH: makeUniform(null),
        uRe: makeUniform(0),
      })),
    bloomDownsample: (isFirst: number, isCheap: number) =>
      getMaterial(
        'dn' + isFirst + isCheap,
        () =>
          (isFirst
            ? `#define FIRST
`
            : '') +
          (isCheap
            ? `#define CHEAP
`
            : '') +
          bloomDownsampleFragment,
        blurUniforms,
      ),
    up: () =>
      getMaterial('up', bloomUpsampleFragment, blurUniforms, {
        materialOptions: {
          blending: CustomBlending,
          blendSrc: OneFactor,
          blendDst: OneFactor,
          transparent: true,
        },
      }),
    starburst: () => getMaterial('st', starburstFragment, blurUniforms),
  };
};
