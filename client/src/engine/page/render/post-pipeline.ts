import { createPostUniforms } from './post-pipeline/uniforms.ts';
import { createScreenMaterials } from './post-pipeline/screen-materials.ts';
import { createPrograms } from './post-pipeline/programs.ts';
import { createTargets } from './post-pipeline/targets.ts';
import { createMotion } from './post-pipeline/motion.ts';
import { createViewHistory } from './post-pipeline/view-history.ts';
import { createNearbyLamps } from './post-pipeline/nearby-lamps.ts';
import { createOcclusionPass } from './post-pipeline/ambient-occlusion.ts';
import { createShaftsPass } from './post-pipeline/light-shafts.ts';
import { createReflectionPass, createIndirectLightPass } from './post-pipeline/indirect-light.ts';
import { createComposePass } from './post-pipeline/compose.ts';
import { createBloomPass } from './post-pipeline/bloom.ts';
import { createFinalPass } from './post-pipeline/final-image.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { GradeSettings } from './render-frame/main-pass.ts';
import type { Matrix4, PerspectiveCamera } from 'three';
import type { PostPrograms } from './post-pipeline/programs.ts';
import type { PostTargets } from './post-pipeline/targets.ts';
import type { PostUniforms } from './post-pipeline/uniforms.ts';
import type { ScreenMaterials } from './post-pipeline/screen-materials.ts';
import type { SharedUniforms } from './shared-uniforms.ts';
import type { Renderer } from '../gpu/renderer.ts';

/** цепочка постобработки: AO, лучи, отражения, TAA, свечение, сборка */
export type PostPipeline = ReturnType<typeof createPostPipeline>;

interface PostPipelineOptions {
  renderer: Renderer;
  sharedUniforms: SharedUniforms;
}

/** какие эффекты включены в этом кадре; `isCompiled` отвечает числом 0 или 1 */
export interface PostEffects {
  useAo: Flag;
  useCheapAo: Flag;
  useShafts: Flag;
  useScreenReflections: Flag;
  useGi: Flag;
  useBloom: Flag;
  useStars: Flag;
  useSunFlare: Flag;
  composeInFinal: boolean;
  defines: string;
  key: string;
}

/** чем пользуются проходы */
export interface PostParts extends ScreenMaterials, Pick<PostTargets, 'frame' | 'targets' | 'createTarget' | 'hdrFormat'> {
  effects: PostEffects;
  uniforms: PostUniforms;
  sharedUniforms: SharedUniforms;
  programs: PostPrograms;
  selectNearLamps: (camera: PerspectiveCamera) => void;
  viewProj: Matrix4;
}

export function createPostPipeline({ renderer, sharedUniforms }: PostPipelineOptions) {
  const uniforms = createPostUniforms(sharedUniforms);
  const materials = createScreenMaterials({ renderer, uniforms });
  const programs = createPrograms({ getMaterial: materials.getMaterial, sharedUniforms });
  const { frame, targets, createTarget, hdrFormat, resize } = createTargets({ uniforms, sharedUniforms });
  const effects: PostEffects = {
    useAo: false,
    useCheapAo: false,
    useShafts: false,
    useScreenReflections: false,
    useGi: false,
    useBloom: false,
    useStars: false,
    useSunFlare: false,
    composeInFinal: false,
    defines: '',
    key: '',
  };
  const lamps = createNearbyLamps(uniforms);
  const motion = createMotion({ frame, uniforms });
  const view = createViewHistory({ frame, targets, uniforms, sharedUniforms });
  const shared = {
    ...materials,
    frame,
    targets,
    effects,
    uniforms,
    sharedUniforms,
    programs,
    createTarget,
    hdrFormat,
    selectNearLamps: lamps.selectNearLamps,
    viewProj: view.viewProj,
  };
  const drawOcclusion = createOcclusionPass(shared);
  const drawShafts = createShaftsPass(shared);
  const drawReflections = createReflectionPass(shared);
  const drawIndirectLight = createIndirectLightPass(shared);
  const composeScene = createComposePass(shared);
  const drawBloom = createBloomPass(shared);
  const drawFinalImage = createFinalPass(shared);
  const pipeline = {
    accumulation: 0,
    scene: materials.quadScene,
    mesh: materials.quadMesh,
    camera: materials.quadCamera,
    pass: materials.drawPass,
    get sceneTarget() {
      return targets.scene;
    },
    get reflectionTarget() {
      return targets.reflection;
    },
    get w() {
      return frame.renderWidth;
    },
    get h() {
      return frame.renderHeight;
    },
    get useTaa() {
      return frame.useTaa;
    },
    cut() {
      frame.historyResetFrames = 1;
    },
    size: resize,
    trackVehicle: motion.trackVehicle,
    go: motion.trackWalker,
    own: motion.trackOwn,
    jitterCamera: view.jitterCamera,
    unjit: view.restoreCamera,
    jitR: view.jitterMirror,
    unjR: view.restoreMirror,
    lamps: lamps.setLamps,
    run(camera: PerspectiveCamera, frameParams: GradeSettings) {
      const tanHalfFov = Math.tan((camera.fov * Math.PI) / 360);
      const isUnderground = frameParams.sub;
      view.loadCamera(camera, tanHalfFov);
      motion.loadOwn(view.reprojectFrom, view.invViewProj);
      view.loadReprojection();
      motion.loadMovers(isUnderground);
      view.loadDirections(camera, tanHalfFov);
      drawOcclusion();
      drawShafts(camera, frameParams);
      drawReflections(isUnderground);
      drawIndirectLight(frameParams);
      const colorTexture = composeScene();
      drawBloom(colorTexture, frameParams);
      drawFinalImage(colorTexture, frameParams);
      view.endFrame();
      motion.endFrame();
    },
  };
  return pipeline;
}
