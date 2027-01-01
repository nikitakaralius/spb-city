import { Vector2 } from 'three';
import ambientOcclusionFragment from '../../shaders/postprocess/ambient-occlusion.frag.wgsl';
import { makeUniform } from '../shared-uniforms.ts';
import type { PostParts } from '../post-pipeline.ts';

/** затенение углов: на слабых настройках одним проходом, иначе с размытием */
export function createOcclusionPass({ frame, targets, effects, uniforms, programs, getMaterial, isCompiled, drawFresh }: PostParts) {
  return () => {
    const aoBlur = targets.aoBlur && programs.occlusionBlur();
    effects.useCheapAo = !!targets.ao && !targets.aoBlur;
    effects.useAo =
      !!targets.ao &&
      !!(effects.useCheapAo
        ? isCompiled(programs.cheapOcclusion())
        : isCompiled(aoBlur!) &
          isCompiled(
            getMaterial('ao', ambientOcclusionFragment, () => ({
              uPx: makeUniform(new Vector2()),
            })),
          ));
    if (effects.useAo && effects.useCheapAo) {
      const ao4 = programs.cheapOcclusion();
      ao4.uniforms.uPx.value.set(2 / frame.renderWidth, 2 / frame.renderHeight);
      drawFresh(ao4, targets.ao);
      uniforms.tAO.value = targets.ao!.texture;
      uniforms.uAoP.value.set(1 / targets.ao!.width, 1 / targets.ao!.height);
    } else if (effects.useAo) {
      let aoPass = programs.occlusion();
      if (aoPass.userData.cacheKey == 'gtao' && !isCompiled(aoPass)) {
        aoPass = getMaterial('ao', ambientOcclusionFragment, () => ({
          uPx: makeUniform(new Vector2()),
        }));
      }
      aoPass.uniforms.uPx.value.set(2 / frame.renderWidth, 2 / frame.renderHeight);
      drawFresh(aoPass, targets.ao);
      aoPass = aoBlur!;
      aoPass.uniforms.tA.value = targets.ao!.texture;
      aoPass.uniforms.uD.value.set(2 / frame.renderWidth, 0);
      drawFresh(aoPass, targets.aoBlur);
      aoPass.uniforms.tA.value = targets.aoBlur!.texture;
      aoPass.uniforms.uD.value.set(0, 2 / frame.renderHeight);
      drawFresh(aoPass, targets.ao);
      uniforms.tAO.value = targets.ao!.texture;
    }
  };
}
