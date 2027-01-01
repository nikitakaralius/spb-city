import { Vector2, Vector3, Vector4 } from 'three';
import { gs } from '../../ui/graphics-settings.ts';
import { photoLook } from '../../camera/film-look.ts';
import { compositeFragment } from '../../shaders/post-effects.ts';
import compositeVertex from '../../shaders/post-effects/composite.vert.wgsl';
import { makeUniform } from '../shared-uniforms.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { GradeSettings } from '../render-frame/main-pass.ts';
import type { PostParts } from '../post-pipeline.ts';
import type { Texture } from 'three';

/** последний проход на экран: блик солнца, цвет, капли, резкость */
export function createFinalPass({ frame, targets, effects, uniforms, sharedUniforms, viewProj, getMaterial, keepCompiled, drawFresh }: PostParts) {
  const placeSunFlare = (frameParams: GradeSettings) => {
    const isUnderground = frameParams.sub;
    effects.useSunFlare = false;
    if (gs.flare && !isUnderground && frameParams.sunOn) {
      const viewProjElements = viewProj.elements;
      const sun = sharedUniforms.uSun.value;
      const clipX = viewProjElements[0] * sun.x + viewProjElements[4] * sun.y + viewProjElements[8] * sun.z;
      const clipY = viewProjElements[1] * sun.x + viewProjElements[5] * sun.y + viewProjElements[9] * sun.z;
      const clipW = viewProjElements[3] * sun.x + viewProjElements[7] * sun.y + viewProjElements[11] * sun.z;
      if (clipW > 0) {
        uniforms.uSp.value.set((clipX / clipW) * 0.5 + 0.5, (clipY / clipW) * 0.5 + 0.5, 1);
        effects.useSunFlare =
          uniforms.uSp.value.x > -0.05 && uniforms.uSp.value.x < 1.05 && uniforms.uSp.value.y > -0.05 && uniforms.uSp.value.y < 1.05;
      }
    }
  };
  const createFinalUniforms = () => ({
    ...(sharedUniforms.uDrop
      ? {
          uDrop: sharedUniforms.uDrop,
          tDrop: sharedUniforms.tDrop,
        }
      : {}),
    tC: makeUniform(null),
    tB: makeUniform(null),
    tB2: makeUniform(null),
    uB2: makeUniform(new Vector4()),
    tST: makeUniform(null),
    tEv: makeUniform(null),
    uGhi: makeUniform(new Vector3()),
    uGsh: makeUniform(new Vector3()),
    uSat: makeUniform(1),
    uExp: makeUniform(1),
    uBl: makeUniform(0),
    uT2: makeUniform(0),
    uSh: makeUniform(0),
    uTint: makeUniform(new Vector3(1, 1, 1)),
    uLn: makeUniform(new Vector3()),
    uFg: makeUniform(new Vector3(1, 1, 1)),
    uFl: makeUniform(new Vector3()),
    uFk: makeUniform(new Vector4()),
    uPx: makeUniform(new Vector2()),
  });
  const chooseFinalMaterial = (useFilm: Flag, useDrops: boolean, useChroma: Flag, useSharpen: boolean) =>
    keepCompiled(
      'out',
      getMaterial(
        'out' +
          (effects.composeInFinal ? effects.key : '-') +
          (effects.useStars ? '*' : '') +
          (effects.useSunFlare ? 'o' : '') +
          (useFilm ? 'f' : '') +
          (useDrops ? 'd' : '') +
          (useChroma ? 'c' : '') +
          (useSharpen ? 'h' : '') +
          (frame.useSimpleBloom && effects.useBloom ? 'b' : ''),
        () =>
          compositeFragment(
            (frame.useSimpleBloom && effects.useBloom
              ? `#define BL2
`
              : '') +
              (effects.composeInFinal && effects.defines
                ? effects.defines +
                  `#define COMPO
`
                : '') +
              (effects.useStars
                ? `#define STARS
`
                : '') +
              (effects.useSunFlare
                ? `#define SUNF
`
                : '') +
              (useFilm
                ? `#define FILM
`
                : '') +
              (useDrops
                ? `#define DROP
`
                : '') +
              (useChroma
                ? `#define CHR
`
                : '') +
              (useSharpen
                ? `#define SHP
`
                : ''),
          ),
        createFinalUniforms,
        {
          vertexShader:
            (effects.useSunFlare
              ? `#define SUNF
`
              : '') + compositeVertex,
        },
      ),
    );
  return (colorTexture: Texture, frameParams: GradeSettings) => {
    placeSunFlare(frameParams);
    const saturation = photoLook.toneParams[0] * (gs.sat ?? 1);
    const contrast = photoLook.toneParams[1] * (gs.con ?? 1);
    const warmth = gs.warm ?? 0;
    const useDrops = !!(sharedUniforms.uDrop && sharedUniforms.uDrop.value > 0.004 && sharedUniforms.tDrop && sharedUniforms.tDrop.value);
    const useFilm =
      saturation != 1 ||
      contrast != 1 ||
      photoLook.toneParams[2] ||
      photoLook.toneParams[3] ||
      photoLook.g[0] != 1 ||
      photoLook.g[1] != 1 ||
      photoLook.g[2] != 1 ||
      photoLook.lift[0] ||
      photoLook.lift[1] ||
      photoLook.lift[2];
    const useChroma = frame.qualityTier && gs.lens > 0.05;
    const useSharpen = gs.sharp > 0;
    const compositeMaterial = chooseFinalMaterial(useFilm, useDrops, useChroma, useSharpen);
    const finalUniforms = compositeMaterial.uniforms;
    finalUniforms.tC.value = colorTexture;
    finalUniforms.tB.value = effects.useBloom ? targets.bloom[frame.useSimpleBloom || frame.qualityTier ? 0 : 1].texture : null;
    if (effects.useBloom && frame.useSimpleBloom) {
      finalUniforms.tB2.value = targets.bloom[2].texture;
      finalUniforms.uB2.value.set(targets.bloom[2].width, targets.bloom[2].height, 1 / targets.bloom[2].width, 1 / targets.bloom[2].height);
    }
    finalUniforms.uBl.value = effects.useBloom ? frameParams.bloomStrength * gs.bloom : 0;
    finalUniforms.tST.value = targets.star && targets.star.texture;
    finalUniforms.uExp.value = frameParams.exp * 2 ** gs.ev;
    finalUniforms.uTint.value.set(1 + 0.12 * warmth, 1, 1 - 0.14 * warmth);
    finalUniforms.tEv.value = frameParams.ev;
    finalUniforms.uGhi.value.fromArray(frameParams.highlightTint);
    finalUniforms.uGsh.value.fromArray(frameParams.shadowTint);
    finalUniforms.uSat.value = frameParams.sat;
    finalUniforms.uT2.value = frame.frameIndex % 64;
    finalUniforms.uSh.value = gs.sharp * (frame.useTaa ? 0.42 : 0.2);
    finalUniforms.uLn.value.set(gs.lens, 1, gs.lens * 0.035 * (frame.qualityTier ? 1 : 0.5));
    finalUniforms.uPx.value.set(1 / frame.outputWidth, 1 / frame.outputHeight);
    finalUniforms.uFg.value.fromArray(photoLook.g);
    finalUniforms.uFl.value.fromArray(photoLook.lift);
    finalUniforms.uFk.value.set(saturation, contrast, photoLook.toneParams[2], photoLook.toneParams[3]);
    drawFresh(compositeMaterial, null);
  };
}
