import { waterFragment, waterVertex } from '../water/shaders.ts';
import commonLibrary from './common/common-lib.wgsl';
import commonUniforms from './common/common-uniforms.wgsl';
import wallFragment from './wall.frag.wgsl';
import wallVertex from './wall.vert.wgsl';
import genericFragment from './surface/generic.frag.wgsl';
import genericVertex from './surface/generic.vert.wgsl';
import instancedFragment from './surface/instanced.frag.wgsl';
import instancedSimpleFragment from './surface/instanced-simple.frag.wgsl';
import instancedVertex from './surface/instanced.vert.wgsl';
import skyVertex from './sky.vert.wgsl';
import skyFragment from './sky.frag.wgsl';
import ambientOcclusionFragment from './postprocess/ambient-occlusion.frag.wgsl';
import occlusionBlurFragment from './postprocess/occlusion-blur.frag.wgsl';
import screenVertex from './postprocess/screen.vert.wgsl';
import farCityVertex from './far-city.vert.wgsl';
import farGroundFragment from './far-ground.frag.wgsl';
import fireworkFragment from './firework.frag.wgsl';
import fireworkVertex from './firework.vert.wgsl';

export const shaderSources = {
  ambientOcclusionFragment,
  occlusionBlurFragment,
  commonUniforms,
  farGroundFragment,
  farCityVertex,
  fullscreenVertex: screenVertex,
  fireworkFragment,
  fireworkVertex,
  genericFragment,
  genericVertex,
  instancedFragment,
  instancedSimpleFragment,
  instancedVertex,
  commonLibrary,
  skyFragment,
  skyVertex,
  wallFragment,
  wallVertex,
  waterFragment,
  waterVertex,
};
