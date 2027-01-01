import type { Camera, InterleavedBuffer, InterleavedBufferAttribute, Scene, WebGLRenderTarget } from 'three';
import type { EngineGeometry, EngineMesh } from './draw-batching.ts';
import type { EngineMaterial } from './materials.ts';
import type { UploadedBuffer } from './three-internals.ts';
import type { ShadowMap } from './shadow-maps.ts';
import type { Renderer } from '../gpu/renderer.ts';

/** прогревает шейдеры порциями до показа, ждёт GPU */
interface ShaderWarmupParts {
  renderer: Renderer;
  scene: Scene;
  camera: Camera;
  getSceneTarget: () => WebGLRenderTarget;
  shadowMaps: ShadowMap[];
}

/** Рисует каждую новую связку шейдера и геометрии в угол 2 на 2 точки, чтобы видеокарта не споткнулась в игре. */
export interface ShaderWarmup {
  steps: number;
  keys: number;
  busy(): boolean;
  mark(): void;
  /** true: греть больше нечего */
  step(meshLists: Iterable<EngineMesh[]>): boolean;
  own(material: EngineMaterial): void;
  go(meshLists: Iterable<EngineMesh[]>, isReady: boolean, onFirstFrame: () => void): boolean;
  say(): string;
}

export function createShaderWarmup({ renderer, scene, camera, getSceneTarget: getTarget, shadowMaps }: ShaderWarmupParts) {
  const compiledKeys = new Set<string>();
  const meshState = new WeakMap<EngineMesh, number>();
  const geometrySignatures = new WeakMap<EngineGeometry, string>();
  const sceneChildren = scene.children;
  let isWaiting = false;
  let fenceTime = 0;
  let batchLimit = 2;
  let batchCount = 0;
  let programCounter = 0;
  let phase = 0;
  let startTime = 0;
  let firstFrameMs = 0;
  const warmup = {
    steps: 0,
    keys: 0,
  } as ShaderWarmup;
  const geometrySignature = (geometry: EngineGeometry) => {
    let signature = geometrySignatures.get(geometry);
    if (!signature) {
      signature = geometry.index ? geometry.index.array.BYTES_PER_ELEMENT + '' : '';
      for (const attributeName in geometry.attributes) {
        const attribute = geometry.attributes[attributeName];
        const buffer = (
          (attribute as InterleavedBufferAttribute).isInterleavedBufferAttribute ? (attribute as InterleavedBufferAttribute).data : attribute
        ) as UploadedBuffer;
        signature +=
          attributeName +
          attribute.itemSize +
          buffer.array.constructor.name[0] +
          buffer.array.BYTES_PER_ELEMENT +
          (attribute.normalized ? 'n' : '') +
          ((attribute as InterleavedBufferAttribute).isInterleavedBufferAttribute
            ? (attribute as InterleavedBufferAttribute).offset + '/' + (buffer as InterleavedBuffer).stride
            : '') +
          (buffer.isInstancedBufferAttribute || buffer.isInstancedInterleavedBuffer ? 'i' : '');
      }
      geometrySignatures.set(geometry, signature);
    }
    return signature;
  };
  const programKey = (mesh: EngineMesh, material: EngineMaterial, prefix: string) => {
    if (!material || Array.isArray(material)) {
      return 0;
    }
    const programState = material.userData.ok;
    return (programState.isCompiled || programState.r)
      ? prefix +
          (programState.programNumber ||= ++programCounter) +
          '|' +
          material.blending +
          (material.depthWrite ? 1 : 0) +
          (material.colorWrite ? 1 : 0) +
          '|' +
          geometrySignature(mesh.geometry)
      : 0;
  };
  const renderBatch = (target: WebGLRenderTarget, batch: EngineMesh[], batchCamera: Camera) => {
    if (!batch.length) {
      return;
    }
    const previousTarget = renderer.getRenderTarget();
    const previousSort = renderer.sortObjects;
    target.scissorTest = true;
    target.scissor.set(0, 0, 2, 2);
    scene.children = batch;
    renderer.sortObjects = false;
    try {
      renderer.setRenderTarget(target);
      renderer.render(scene, batchCamera);
    } finally {
      renderer.sortObjects = previousSort;
      scene.children = sceneChildren;
      target.scissorTest = false;
      renderer.setRenderTarget(previousTarget);
    }
  };
  warmup.busy = () => {
    if (!isWaiting) {
      return false;
    }
    if (renderer.isBusy() && performance.now() - fenceTime < 4000) {
      return true;
    }
    isWaiting = false;
    const elapsed = performance.now() - fenceTime;
    batchLimit = elapsed < 25 ? Math.min(16, batchLimit * 2) : elapsed > 120 ? 1 : batchLimit;
    return false;
  };
  warmup.mark = () => {
    isWaiting = true;
    fenceTime = performance.now();
  };
  warmup.step = (meshLists) => {
    if (warmup.busy()) {
      return false;
    }
    if (!warmup.steps) {
      for (const shadowMap of shadowMaps) {
        renderer.initRenderTarget(shadowMap.r);
      }
    }
    const colorBatch: EngineMesh[] = [];
    const depthBatch: EngineMesh[] = [];
    batchCount = 0;
    t: for (const meshList of meshLists) {
      for (const mesh2 of meshList) {
        const flags = mesh2.userData;
        const meshGeometry = mesh2.geometry;
        if (
          !flags.mainMaterial ||
          meshGeometry.instanceCount === 0 ||
          meshGeometry.drawRange.count === 0 ||
          (meshState.get(mesh2)! | 0) == 3
        ) {
          continue;
        }
        let doneBits = meshState.get(mesh2)! | 0;
        if (!(doneBits & 1)) {
          let mainMaterial = flags.mainMaterial;
          let colorKey = programKey(mesh2, mainMaterial, 'm');
          if (!colorKey && flags.liteMaterial) {
            mainMaterial = flags.liteMaterial;
            colorKey = programKey(mesh2, mainMaterial, 'm');
          }
          if (colorKey) {
            if (mainMaterial === flags.mainMaterial) {
              doneBits |= 1;
            }
            if (!compiledKeys.has(colorKey as string)) {
              compiledKeys.add(colorKey as string);
              mesh2.material = mainMaterial;
              colorBatch.push(mesh2);
              batchCount++;
            }
          }
        }
        if (!(doneBits & 2)) {
          const depthKey = flags.depthMaterial ? programKey(mesh2, flags.depthMaterial, 'd') : 1;
          if (depthKey) {
            doneBits |= 2;
            if (depthKey !== 1 && !compiledKeys.has(depthKey) && !colorBatch.includes(mesh2)) {
              compiledKeys.add(depthKey);
              mesh2.material = flags.depthMaterial!;
              depthBatch.push(mesh2);
              batchCount++;
            } else if (depthKey !== 1 && !compiledKeys.has(depthKey)) {
              doneBits &= -3;
            }
          }
        }
        meshState.set(mesh2, doneBits);
        if (batchCount >= batchLimit) {
          break t;
        }
      }
    }
    if (batchCount) {
      renderBatch(getTarget(), colorBatch, camera);
      renderBatch(shadowMaps[1].r, depthBatch, shadowMaps[1].camera);
      warmup.steps++;
      warmup.keys += batchCount;
      warmup.mark();
      return false;
    }
    return true;
  };
  warmup.own = (ownedMesh) => {
    ownedMesh.userData.ok.isCompiled = true;
  };
  warmup.go = (goLists, isReady, onFirstFrame) => {
    const now = performance.now();
    if (!phase) {
      const isStepDone = warmup.step(goLists);
      if (!(!isReady || ((startTime ||= now), !isStepDone && now - startTime < 6000))) {
        phase = 1;
        onFirstFrame();
        firstFrameMs = performance.now() - now;
        fenceTime = 0;
        warmup.mark();
      }
      return false;
    }
    if (phase == 1) {
      if (warmup.busy()) {
        return false;
      }
      phase = 2;
    }
    return true;
  };
  warmup.say = () =>
    'k' + warmup.keys + '-s' + warmup.steps + '-t' + Math.round(performance.now() - startTime) + '-f' + Math.round(firstFrameMs);
  return warmup;
}
