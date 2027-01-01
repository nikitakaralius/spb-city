import { HalfFloatType, LinearFilter, UnsignedByteType, WebGLRenderTarget, WebGLRenderer } from 'three';
import { reportStage } from '../boot/telemetry.ts';
import { quality, startCrashCare } from '../boot/quality.ts';
import { gs, renderPixelRatio } from '../ui/graphics-settings.ts';
import { enableD3dIntegerAttributes } from './d3d-attributes.ts';
import { createGlContext } from '../boot/gl-context.ts';
import { createGpuRenderer } from '../../../gpu/renderer.ts';
import { gpuEngine } from '../../../gpu/engine.ts';
import { createInlineGrade } from './inline-grade.ts';
import { queryElement, urlParams } from '../boot/page-context.ts';
import { sharedUniforms } from './shared-uniforms.ts';
import { frameStats, qualityLevel, qualityLevelState, requestedQuality } from '../boot/quality-level.ts';
import { placementState } from '../player/placement.ts';
import { camera, reflectionCamera } from './render-frame.ts';
import { postPipeline, postProcessingState, runScreenPass } from './post-processing.ts';
import type { InlineGrade } from './inline-grade.ts';
import type { PatchedContext } from '../boot/gl-context.ts';
import type { RenderTargetOptions, TextureDataType } from 'three';

export const showNoGpuMessage = () => {
  document.body.classList.add('nogl');
  queryElement('#st').textContent =
    'Браузер рисует без видеокарты, и город не запустится. Открой настройки браузера, раздел «Система», включи графическое (аппаратное) ускорение и перезапусти браузер.';
};

export let isMobile: boolean;

export let crashCareLevel: boolean;

export let renderer: WebGLRenderer;

export let inlineGrade: InlineGrade | null = null;

export let isSoftwareRendering: boolean;

export let isAppleDesktop: boolean;

export let msaaSamples: number;

export let colorBufferType: TextureDataType;

export const createColorTarget = (width: number, height: number, options?: RenderTargetOptions) => createRenderTarget(width, height, options);

const createRenderTarget = (width: number, height: number, options: RenderTargetOptions = {}) =>
  new WebGLRenderTarget(width, height, {
    type: colorBufferType,
    minFilter: LinearFilter,
    magFilter: LinearFilter,
    depthBuffer: false,
    ...options,
  });

export let gl: PatchedContext;

export let mustCompileInSequence: boolean;

export function startRenderer() {
  isMobile = matchMedia('(pointer:coarse)').matches;
  crashCareLevel = startCrashCare(isMobile, urlParams.get('care'), urlParams.get('weak'), urlParams.get('mid'));
  const engine = gpuEngine();
  try {
    const context = !engine && isMobile && createGlContext(queryElement<HTMLCanvasElement>('#c'), urlParams.get('weak') == '1');
    renderer = engine ? createGpuRenderer(engine, queryElement<HTMLCanvasElement>('#c'), sharedUniforms) : new WebGLRenderer({
      canvas: queryElement<HTMLCanvasElement>('#c'),
      antialias: false,
      powerPreference: 'high-performance',
      ...(context
        ? {
            context,
          }
        : {}),
    });
  } catch (error) {
    showNoGpuMessage();
    throw error;
  }
  renderer.getContext().getExtension('WEBGL_provoking_vertex')?.provokingVertexWEBGL(36429);
  renderer.debug.onShaderError = (gl, program, vertexShader, fragmentShader) => {
    const log = (gl.getShaderInfoLog(fragmentShader) || gl.getShaderInfoLog(vertexShader) || gl.getProgramInfoLog(program) || '').trim();
    console.error('THREE.WebGLProgram: Shader Error ' + log.slice(0, 600));
    reportStage('err-gl-' + log.slice(0, 70));
  };
  isSoftwareRendering = (() => {
    const gl = renderer.getContext();
    const rendererInfo = gl.getExtension('WEBGL_debug_renderer_info');
    return (
      !!rendererInfo &&
      /SwiftShader|Basic Render|llvmpipe|softpipe/i.test(gl.getParameter(rendererInfo.UNMASKED_RENDERER_WEBGL)) &&
      !new URLSearchParams(location.search).get('soft')
    );
  })();
  renderer.autoClear = false;
  renderer.setOpaqueSort(
    (a, b) => a.renderOrder - b.renderOrder || (a.object.userData.z || 0) - (b.object.userData.z || 0) || a.material.id - b.material.id,
  );
  renderer.info.autoReset = false;
  isAppleDesktop =
    !isMobile &&
    (/[?&]apple=1/.test(location.search) ||
      ((gl) => {
        const rendererInfo = gl.getExtension('WEBGL_debug_renderer_info');
        return /Apple/.test(gl.getParameter(rendererInfo ? rendererInfo.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
      })(renderer.getContext()));
  [msaaSamples, colorBufferType] = engine ? [4, HalfFloatType] : (() => {
    const gl = renderer.getContext() as WebGL2RenderingContext;
    const framebuffer = gl.createFramebuffer();
    const renderbuffer = gl.createRenderbuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
    gl.bindRenderbuffer(gl.RENDERBUFFER, renderbuffer);
    const isRenderable = (samples: number, format: number) => {
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, format, 8, 8);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, renderbuffer);
      return !gl.getError() && gl.checkFramebufferStatus(gl.FRAMEBUFFER) == gl.FRAMEBUFFER_COMPLETE;
    };
    for (; gl.getError();) {}
    const canUseHalfFloat = isRenderable(0, gl.RGBA16F);
    const supportedSamples = [4, 2].find((samples) => isRenderable(samples, canUseHalfFloat ? gl.RGBA16F : gl.RGBA8)) || 0;
    gl.deleteFramebuffer(framebuffer);
    gl.deleteRenderbuffer(renderbuffer);
    renderer.resetState();
    return [supportedSamples, canUseHalfFloat ? HalfFloatType : UnsignedByteType] as [number, TextureDataType];
  })();
  if (!engine) {
    enableD3dIntegerAttributes(renderer);
  }
  (renderer.getContext() as PatchedContext).pho &&
    (inlineGrade = createInlineGrade({
      renderer,
      sharedUniforms,
      pass: (material, target) => runScreenPass(material, target),
    }));
  gl = renderer.getContext() as PatchedContext;
  mustCompileInSequence = !gl.getExtension('KHR_parallel_shader_compile');
  renderer.capabilities.getMaxAnisotropy();
  isMobile && (renderer.debug.checkShaderErrors = false);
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
      Math.sqrt(
        (isMobile ? (postProcessingState.usesInlineGrade ? 1400000 : 2600000) * quality.pixelBudgetScale : 13000000) /
          (innerWidth * innerHeight * pixelRatio * pixelRatio),
      ),
    ) * (gs.aa > 1 && colorBufferType == HalfFloatType ? 1 : qualityLevelState.resolutionScale);
  renderWidth = Math.max(2, (innerWidth * pixelRatio) | 0);
  renderHeight = Math.max(2, (innerHeight * pixelRatio) | 0);
  renderer.setPixelRatio(1);
  renderer.setSize(renderWidth, renderHeight, false);
  postPipeline.size(
    renderWidth,
    renderHeight,
    qualityLevel,
    qualityLevelState.economyLevel,
    qualityLevelState.resolutionScale,
    postProcessingState.usesInlineGrade,
  );
  camera.aspect = reflectionCamera.aspect = renderWidth / renderHeight;
  sharedUniforms.uRefl.value = postPipeline.reflectionTarget!.texture;
}

export const canUseInlineGrade = () =>
  !!inlineGrade &&
  !requestedQuality &&
  placementState.playerMode != 'sub' &&
  gs.aa == 1 &&
  gs.ao < 2 &&
  !gs.shafts &&
  !gs.refl &&
  !gs.flare &&
  !gs.mblur &&
  !gs.film &&
  gs.sat == 1 &&
  gs.con == 1;
