import { BufferAttribute, BufferGeometry, LessEqualDepth } from 'three';
import { extraJets, getFountains } from '../../../shared/city/fountains.ts';
import { tileIndexAt } from '../../../shared/city/grid.ts';
import { SUMMER_GARDEN_FOUNTAINS } from '../../../shared/places/summer-garden.ts';
import { createPierIndex } from '../../city/bridge-piers.ts';
import { fountainJets } from '../../city/fountains.ts';
import { groundHeightState, isWaterAt } from '../../city/ground-height.ts';
import { isInsideBuilding, wallSegmentsOf } from '../../player/collision.ts';
import { player } from '../../player/placement.ts';
import { buildPropGeometry } from '../../props/prop-geometries.ts';
import { createMaterial } from '../../render/materials.ts';
import { addMesh, scene } from '../../render/mesh-registry.ts';
import { createScreenMaterial, runScreenPass } from '../../render/post-processing.ts';
import { renderFrameState, waterProbe } from '../../render/render-frame.ts';
import { makeUniform, sharedUniforms } from '../../render/shared-uniforms.ts';
import { createColorTarget, isAppleDesktop, isMobile, renderer } from '../../render/renderer.ts';
import skyVertex from '../../shaders/sky.vert.wgsl';
import skyFragment from '../../shaders/sky.frag.wgsl';
import { tileStreamingState } from '../../tiles/tile-streaming.ts';
import { canBoatBeAt, floodState } from '../../water/flood.ts';
import { waterFragment, waterVertex } from '../../water/shaders.ts';
import { createWaterSpray } from '../../water/spray.ts';
import { createWaterEffects } from '../../water/surface-effects.ts';
import { isLightDesktop } from '../quality-level.ts';
import { addDynamicInstances } from './instanced-meshes.ts';

/** небо на весь экран */
export function setUpSky() {
  const fullscreenTriangle = new BufferGeometry().setAttribute(
    'position',
    new BufferAttribute(new Float32Array([-1, -1, 0, 3, -1, 0, -1, 3, 0]), 3),
  );
  renderFrameState.skyMesh = addMesh(fullscreenTriangle, skyVertex, skyFragment, {}, '', {
    noShadow: true,
    renderOrder: 1,
    depthWrite: false,
    depthFunc: LessEqualDepth,
  });
  renderFrameState.skyMesh.userData.sky = 1;
  renderFrameState.skyMesh.userData.on = true;
}

/** поверхность воды и волны от лодок */
export function setUpWater() {
  renderFrameState.waterEffects = createWaterEffects({
    isMobile,
    useObliqueClip: isMobile || isAppleDesktop,
    rate: () => (waterProbe.isVisible ? (isLightDesktop() ? 14 : 9) : 40),
    renderer,
    sharedUniforms,
    city: tileStreamingState.city,
    makeUniform,
    createColorTarget,
    createScreenMaterial,
    pass: runScreenPass,
    player,
    wet: (groundHeightState.isInsidePier = createPierIndex(tileStreamingState.city)),
    isWaterBlocked: floodState.isWaterBlocked,
    water: isWaterAt,
  });
  renderFrameState.waterMesh = addMesh(
    renderFrameState.waterEffects.geometry,
    waterVertex,
    waterFragment,
    renderFrameState.waterEffects.uniforms,
    '',
    {
      noShadow: true,
      renderOrder: 0.5,
    },
  );
  renderFrameState.waterMesh.userData.on = true;
  renderFrameState.waterMesh.userData.occlusionProbe = waterProbe;
  renderFrameState.waterMesh.onBeforeRender = waterProbe.begin;
}

/** фонтаны и брызги */
export function setUpWaterSpray() {
  renderFrameState.waterSpray = createWaterSpray({
    fountains: [
      ...SUMMER_GARDEN_FOUNTAINS.map(([x, y, radius]) => ({
        x,
        y,
        r: radius,
        g: 1,
      })),
      ...getFountains(),
    ],
    jets: fountainJets,
    extraJets,
    createMaterial,
    scene,
    addDynamicInstances,
    proto: buildPropGeometry,
    player,
    sharedUniforms,
    waterEffects: renderFrameState.waterEffects,
    segs: wallSegmentsOf,
    tileOf: tileIndexAt,
    isInsideBuilding,
    isNavigable: canBoatBeAt,
  });
}
