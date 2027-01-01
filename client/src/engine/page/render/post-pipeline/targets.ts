import { cityGraphics } from '../../driving/graphics.ts';
import {
  DepthTexture,
  HalfFloatType,
  LinearFilter,
  RGBFormat,
  RGFormat,
  UnsignedInt101111Type,
  UnsignedIntType,
  WebGLRenderTarget,
} from 'three';
import { deviceModeFlags, gs } from '../../ui/graphics-settings.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { PostUniforms } from './uniforms.ts';
import type { RenderTargetOptions } from 'three';
import type { SharedUniforms } from '../shared-uniforms.ts';

type OptionalTarget = WebGLRenderTarget | null;

const createEmptyTargets = () => ({
  scene: null as OptionalTarget,
  reflection: null as OptionalTarget,
  ao: null as OptionalTarget,
  aoBlur: null as OptionalTarget,
  shaft: null as OptionalTarget,
  shaftBlur: null as OptionalTarget,
  screenReflection: null as OptionalTarget,
  giTrace: null as OptionalTarget,
  gi: null as OptionalTarget,
  giBlur: null as OptionalTarget,
  mix: null as OptionalTarget,
  taaHistory: null as OptionalTarget,
  taaOutput: null as OptionalTarget,
  effects: null as OptionalTarget,
  star: null as OptionalTarget,
  bloom: [] as WebGLRenderTarget[],
});

/** размеры кадра и буферы, в которые рисуют проходы */
export type PostTargets = ReturnType<typeof createTargets>;

/** размеры кадра и состояние накопления */
export type PostFrame = PostTargets['frame'];

interface PostTargetsParts {
  uniforms: PostUniforms;
  sharedUniforms: SharedUniforms;
}

export function createTargets({ uniforms, sharedUniforms }: PostTargetsParts) {
  const frame = {
    outputWidth: 2,
    outputHeight: 2,
    renderWidth: 2,
    renderHeight: 2,
    useTaa: false,
    useSimpleBloom: false,
    historyResetFrames: 1,
    frameIndex: 0,
    qualityTier: 0,
    lowMode: 0,
  };
  const targets = createEmptyTargets();
  const createTarget = (width: number, height: number, options: RenderTargetOptions = {}) =>
    new WebGLRenderTarget(Math.max(2, width | 0), Math.max(2, height | 0), {
      type: HalfFloatType,
      minFilter: LinearFilter,
      magFilter: LinearFilter,
      depthBuffer: false,
      ...options,
    });
  const hdrFormat: RenderTargetOptions = { format: RGBFormat, type: UnsignedInt101111Type };
  const aoFormat: RenderTargetOptions = { format: RGFormat };
  const allTargets = () => [
    targets.scene,
    targets.reflection,
    targets.ao,
    targets.aoBlur,
    targets.shaft,
    targets.shaftBlur,
    targets.screenReflection,
    targets.giTrace,
    targets.gi,
    targets.giBlur,
    targets.mix,
    targets.taaHistory,
    targets.taaOutput,
    targets.effects,
    targets.star,
    ...targets.bloom,
  ];
  const sampleCount = () =>
    frame.lowMode || (gs.aa != 1 && (frame.useTaa || !gs.aa)) ? 0 : [2, deviceModeFlags.mid() ? 4 : 2, 4][frame.qualityTier];
  const createSceneTarget = (width: number, height: number, samples: number) => {
    const target = createTarget(width, height, {
      depthBuffer: true,
      samples,
      ...(!frame.useTaa && (samples || gs.refl < 2) ? hdrFormat : {}),
    });
    target.depthTexture = new DepthTexture(width, height, UnsignedIntType);
    return target;
  };
  const resize = (width: number, height: number, tier: number, low: number, upscale: number, isMinimal?: Flag) => {
    for (const target of allTargets()) {
      if (target) {
        target.dispose();
      }
    }
    targets.scene =
      targets.ao =
      targets.aoBlur =
      targets.shaft =
      targets.shaftBlur =
      targets.screenReflection =
      targets.giTrace =
      targets.gi =
      targets.giBlur =
      targets.mix =
      targets.taaHistory =
      targets.taaOutput =
      targets.effects =
      targets.star =
        null;
    frame.outputWidth = width;
    frame.outputHeight = height;
    frame.qualityTier = tier;
    frame.lowMode = low;
    frame.useTaa = gs.aa > 1;
    const renderScale = frame.useTaa ? Math.max(0.5, gs.ups * upscale) : 1;
    frame.renderWidth = Math.max(2, Math.round(frame.outputWidth * renderScale));
    frame.renderHeight = Math.max(2, Math.round(frame.outputHeight * renderScale));
    sharedUniforms.uRes.value.set(frame.renderWidth, frame.renderHeight);
    if (isMinimal) {
      frame.useTaa = false;
      targets.bloom = [];
      targets.reflection = createTarget(2, 2, {
        depthBuffer: true,
      });
      return;
    }
    const samples = sampleCount();
    targets.scene = createSceneTarget(frame.renderWidth, frame.renderHeight, samples);
    frame.useSimpleBloom = tier < 2 && !gs.flare;
    targets.reflection =
      (!cityGraphics && tier) || gs.refl
        ? createTarget(frame.renderWidth >> 1, frame.renderHeight >> 1, {
            depthBuffer: true,
          })
        : createTarget(2, 2, {
            depthBuffer: true,
          });
    if (gs.ao && !frame.lowMode) {
      targets.ao = createTarget(frame.renderWidth >> 1, frame.renderHeight >> 1, aoFormat);
      if (tier > 1 || gs.ao > 1 || frame.useTaa) {
        targets.aoBlur = createTarget(frame.renderWidth >> 1, frame.renderHeight >> 1, aoFormat);
      }
    }
    if (gs.bloom) {
      targets.bloom = (frame.useSimpleBloom ? [4, 16, 16] : [2, 4, 8, 16, 32]).map((divisor) =>
        createTarget(frame.outputWidth / divisor, frame.outputHeight / divisor, hdrFormat),
      );
    } else {
      targets.bloom = [];
    }
    if (frame.useTaa) {
      targets.taaHistory = createTarget(frame.outputWidth, frame.outputHeight);
      targets.taaOutput = createTarget(frame.outputWidth, frame.outputHeight);
    }
    frame.historyResetFrames = 1;
    uniforms.uRs.value.set(frame.renderWidth, frame.renderHeight, 1 / frame.renderWidth, 1 / frame.renderHeight);
    uniforms.uOs.value.set(frame.outputWidth, frame.outputHeight, 1 / frame.outputWidth, 1 / frame.outputHeight);
    sharedUniforms.uRes.value.set(frame.renderWidth, frame.renderHeight);
  };
  return { frame, targets, createTarget, hdrFormat, resize };
}
