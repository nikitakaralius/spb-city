import { DataTexture } from 'three';
import { gs } from '../../ui/graphics-settings.ts';
import { makeAtmosphereCompositeFragment } from '../../shaders/post-effects.ts';
import motionBlurFragment from '../../shaders/post-effects/motion-blur.frag.wgsl';
import { makeUniform } from '../shared-uniforms.ts';
import type { PostParts } from '../post-pipeline.ts';
import type { Texture } from 'three';

/** сборка кадра: свет поверх сцены, сглаживание по истории, глубина резкости и смаз */
export function createComposePass({
  frame,
  targets,
  effects,
  uniforms,
  programs,
  getMaterial,
  isCompiled,
  keepCompiled,
  drawFresh,
  createTarget,
}: PostParts) {
  const whiteTexture = new DataTexture(new Uint8Array(4).fill(255), 1, 1);
  whiteTexture.needsUpdate = true;
  const describeLight = () => {
    if (!effects.useGi) {
      uniforms.tGI.value = null;
    }
    if (!effects.useAo) {
      uniforms.tAO.value = whiteTexture;
    }
    if (!effects.useShafts) {
      uniforms.tSH.value = null;
      uniforms.uSz.value.set(1, 1, 0, 0);
    }
    if (!effects.useScreenReflections) {
      uniforms.tRF.value = null;
    }
    effects.defines =
      (effects.useAo
        ? `#define AO
` +
          (effects.useCheapAo
            ? `#define AO4
uniform uAoP: vec2f;
`
            : '')
        : '') +
      (effects.useShafts
        ? `#define SHF
`
        : '') +
      (effects.useGi
        ? `#define GIC
`
        : '') +
      (effects.useScreenReflections
        ? `#define RF
`
        : '');
    effects.key =
      (effects.useAo ? (effects.useCheapAo ? '4' : 'a') : '') +
      (effects.useShafts ? 's' : '') +
      (effects.useGi ? 'g' : '') +
      (effects.useScreenReflections ? 'r' : '');
  };
  const applyMotionBlur = (colorTexture: Texture, motionBlur: number) => {
    const effectMaterial = getMaterial(
      'fx',
      () => motionBlurFragment,
      () => ({
        tC: makeUniform(null),
        uMb: makeUniform(0),
      }),
    );
    if (isCompiled(effectMaterial)) {
      targets.effects ||= createTarget(frame.outputWidth, frame.outputHeight);
      effectMaterial.uniforms.tC.value = colorTexture;
      effectMaterial.uniforms.uMb.value = motionBlur;
      drawFresh(effectMaterial, targets.effects);
      colorTexture = targets.effects.texture;
    }
    return colorTexture;
  };
  return () => {
    describeLight();
    let colorTexture = targets.scene!.texture;
    const motionBlur = gs.mblur * 0.5 * (frame.historyResetFrames ? 0 : 1);
    const useEffects = motionBlur > 0.01;
    effects.composeInFinal = !frame.useTaa && !useEffects;
    if (!effects.composeInFinal) {
      targets.mix ||= createTarget(frame.renderWidth, frame.renderHeight);
      const mixMaterial = keepCompiled(
        'mix',
        getMaterial(
          'mix' + effects.key,
          () => makeAtmosphereCompositeFragment(effects.defines),
          () => ({
            tC: makeUniform(null),
          }),
        ),
      );
      mixMaterial.uniforms.tC.value = targets.scene!.texture;
      drawFresh(mixMaterial, targets.mix);
      colorTexture = targets.mix.texture;
    }
    if (frame.useTaa && !isCompiled(programs.temporalAntialias())) {
      frame.historyResetFrames = 2;
    } else if (frame.useTaa) {
      const taa = programs.temporalAntialias();
      taa.uniforms.tC.value = targets.mix!.texture;
      taa.uniforms.tH.value = targets.taaHistory!.texture;
      taa.uniforms.uRe.value = frame.historyResetFrames ? 1 : 0;
      drawFresh(taa, targets.taaOutput);
      [targets.taaHistory, targets.taaOutput] = [targets.taaOutput, targets.taaHistory];
      colorTexture = targets.taaHistory!.texture;
    }
    return useEffects ? applyMotionBlur(colorTexture, motionBlur) : colorTexture;
  };
}
