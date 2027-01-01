import { DataTexture, GLSL3, RawShaderMaterial } from 'three';
import { reportStage } from '../boot/telemetry.ts';
import screenVertex from '../shaders/postprocess/screen.vert.glsl';
import { ExposureAdapter } from './exposure.ts';
import { createPostPipeline } from './post-pipeline.ts';
import { sharedUniforms } from './shared-uniforms.ts';
import { renderer } from './renderer.ts';
import type { Camera } from 'three';
import type { PostPipeline } from './post-pipeline.ts';
import type { UniformMap } from './three-internals.ts';

export const postProcessingState = {
  exposureSnapFrames: 1,
  exposureDt: 0,
};

export let postPipeline: PostPipeline;

export let screenScene: PostPipeline['scene'];

export let screenMesh: PostPipeline['mesh'];

export let screenCamera: Camera;

export let runScreenPass: PostPipeline['pass'];

export const createScreenMaterial = (fragmentShader: string, uniforms: UniformMap) =>
  new RawShaderMaterial({
    glslVersion: GLSL3,
    vertexShader: 'precision highp float;' + screenVertex,
    fragmentShader,
    uniforms,
    depthTest: false,
    depthWrite: false,
  });

export let exposureAdapter: ExposureAdapter;

export const neutralExposure = new DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1);

export function startPostProcessing() {
  reportStage('gl');
  postPipeline = createPostPipeline({
    renderer,
    sharedUniforms,
  });
  screenScene = postPipeline.scene;
  screenMesh = postPipeline.mesh;
  screenCamera = postPipeline.camera;
  runScreenPass = postPipeline.pass;
  exposureAdapter = new ExposureAdapter(runScreenPass);
  neutralExposure.needsUpdate = true;
}
