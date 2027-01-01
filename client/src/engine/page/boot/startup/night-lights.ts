import lampGlowVertex from './shaders/lamp-glow.vert.glsl';
import lampGlowFragment from './shaders/lamp-glow.frag.glsl';
import { withDefines } from '../../../shared/glsl.ts';
import { AdditiveBlending, BufferGeometry, Camera, GLSL3, HalfFloatType, Points, RawShaderMaterial, Scene, WebGLRenderTarget } from 'three';
import * as THREE from 'three';
import { groundHeightAt } from '../../city/ground-height.ts';
import { createLocalDetails } from '../../landmarks/local-details.ts';
import { isInsideBuilding, isInsideLandmark } from '../../player/collision.ts';
import { findClearSpot, player } from '../../player/placement.ts';
import { createMaterial } from '../../render/materials.ts';
import { addMesh, dropMesh, scene } from '../../render/mesh-registry.ts';
import { createNewYearLights } from '../../render/new-year-lights.ts';
import { createNightLights } from '../../render/night-lights/create-night-lights.ts';
import { makeUniform, sharedUniforms } from '../../render/shared-uniforms.ts';
import { streetLightsState } from '../../render/street-lights.ts';
import { isMobile, renderer } from '../../render/renderer.ts';
import { shaderSources } from '../../shaders/index.ts';
import { releaseAfterUpload } from '../../tiles/tile-assembly/kit.ts';
import { isWeakAndLow, tileStreamingState } from '../../tiles/tile-streaming.ts';
import { hudState } from '../../ui/hud.ts';

/** карта света фонарей и витрин на земле */
export function setUpLampMap() {
  streetLightsState.lampMapTarget = new WebGLRenderTarget(isMobile ? 1024 : 2048, isMobile ? 1024 : 2048, {
    depthBuffer: false,
    type: HalfFloatType,
  });
  sharedUniforms.uLamp.value = streetLightsState.lampMapTarget.texture;
  streetLightsState.lampMapScene = new Scene();
  streetLightsState.lampMapCamera = new Camera();
  streetLightsState.lampMapPoints = new Points(
    new BufferGeometry(),
    new RawShaderMaterial({
      glslVersion: GLSL3,
      vertexShader: withDefines(lampGlowVertex, { POINT_SCALE: isMobile ? '1.' : '2.' }),
      fragmentShader: lampGlowFragment,
      blending: AdditiveBlending,
      depthTest: false,
      transparent: true,
    }),
  );
  streetLightsState.lampMapScene.add(streetLightsState.lampMapPoints);
}

/** ночные огни */
export function setUpNightLights() {
  streetLightsState.nightLights = createNightLights({
    city: tileStreamingState.city,
    sharedUniforms,
    createMaterial,
    scene,
    renderer,
    wet: streetLightsState.isWaterOnMask,
    weak: isMobile && (() => isWeakAndLow()),
  });
}

/** мелкие детали у памятников */
export function setUpLocalDetails() {
  hudState.localDetailsHud = createLocalDetails({
    three: THREE,
    add: addMesh,
    drop: dropMesh,
    shaderSources,
    makeUniform,
    player,
    ground: groundHeightAt,
    once: releaseAfterUpload,
  });
}

/** новогодние огни */
export function setUpNewYearLights() {
  streetLightsState.newYearLights = createNewYearLights({
    city: tileStreamingState.city,
    sharedUniforms,
    createMaterial,
    scene,
    add: addMesh,
    isInsideBuilding,
    inSol: isInsideLandmark,
    free: findClearSpot,
    shaderSources,
    makeUniform,
    getTreeField: () => tileStreamingState.treeField,
  });
}
