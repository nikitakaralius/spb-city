import { HalfFloatType, LinearFilter, WebGLRenderTarget } from 'three';
import { quality, startCrashCare } from '../boot/quality.ts';
import { gs, renderPixelRatio } from '../ui/graphics-settings.ts';
import { createRenderer } from '../gpu/renderer.ts';
import { queryElement, urlParams } from '../boot/page-context.ts';
import { sharedUniforms } from './shared-uniforms.ts';
import { frameStats, qualityLevel, qualityLevelState } from '../boot/quality-level.ts';
import { camera, reflectionCamera } from './render-frame.ts';
import { postPipeline } from './post-processing.ts';
import type { RenderTargetOptions } from 'three';
import type { Engine } from '../gpu/engine.ts';
import type { Renderer } from '../gpu/renderer.ts';

export let isMobile: boolean;

export let crashCareLevel: boolean;

export let renderer: Renderer;

export let isSoftwareRendering: boolean;

export let isAppleDesktop: boolean;

export const createColorTarget = (width: number, height: number, options: RenderTargetOptions = {}) =>
  new WebGLRenderTarget(width, height, {
    type: HalfFloatType,
    minFilter: LinearFilter,
    magFilter: LinearFilter,
    depthBuffer: false,
    ...options,
  });

export function startRenderer(engine: Engine) {
  isMobile = matchMedia('(pointer:coarse)').matches;
  crashCareLevel = startCrashCare(isMobile, urlParams.get('care'), urlParams.get('weak'), urlParams.get('mid'));
  renderer = createRenderer(engine, queryElement<HTMLCanvasElement>('#c'), sharedUniforms);
  isSoftwareRendering = /SwiftShader|Basic Render|llvmpipe|softpipe/i.test(renderer.gpuName) && !urlParams.get('soft');
  isAppleDesktop = !isMobile && (/[?&]apple=1/.test(location.search) || /Apple/.test(renderer.gpuName));
  renderer.setOpaqueSort(
    (a, b) => a.renderOrder - b.renderOrder || (a.object.userData.z || 0) - (b.object.userData.z || 0) || a.material.id - b.material.id,
  );
}

export let renderWidth = 1;

export let renderHeight = 1;

export let windowWidth = 0;

export let windowHeight = 0;

/** подгоняет размер кадра под окно и качество */
export function resizeRender() {
  if (frameStats) {
    frameStats.note('res');
  }
  windowWidth = innerWidth;
  windowHeight = innerHeight;
  let pixelRatio = renderPixelRatio();
  if (isMobile) {
    pixelRatio = Math.min(pixelRatio, devicePixelRatio, 2);
  }
  pixelRatio *=
    Math.min(
      1,
      Math.sqrt((isMobile ? 2600000 * quality.pixelBudgetScale : 13000000) / (innerWidth * innerHeight * pixelRatio * pixelRatio)),
    ) * (gs.aa > 1 ? 1 : qualityLevelState.resolutionScale);
  renderWidth = Math.max(2, (innerWidth * pixelRatio) | 0);
  renderHeight = Math.max(2, (innerHeight * pixelRatio) | 0);
  renderer.setSize(renderWidth, renderHeight);
  postPipeline.size(renderWidth, renderHeight, qualityLevel, qualityLevelState.economyLevel, qualityLevelState.resolutionScale);
  camera.aspect = reflectionCamera.aspect = renderWidth / renderHeight;
  sharedUniforms.uRefl.value = postPipeline.reflectionTarget!.texture;
}
