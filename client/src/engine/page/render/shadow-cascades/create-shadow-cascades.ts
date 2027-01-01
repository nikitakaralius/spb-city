import { Matrix4, OrthographicCamera, Vector3 } from 'three';
import { quality } from '../../boot/quality.ts';
import type { EngineMesh } from '../draw-batching.ts';
import type { ShadowMap } from '../shadow-maps.ts';
import type { SharedUniforms } from '../shared-uniforms.ts';
import type { LandmarkEntry } from '../landmark-streaming/create-landmark-streamer.ts';
import type { Renderer } from '../../gpu/renderer.ts';

/** обновление трёх каскадов теней порциями по кадрам */
export interface ShadowCascadeParts {
  shadowMaps: ShadowMap[];
  mkSM: (size: number, cascadeIndex?: number) => ShadowMap;
  sharedUniforms: SharedUniforms;
  renderer: Renderer;
  draw: (pass: string, camera: OrthographicCamera, cascadeIndex: number) => void;
  getLandmarks: () => LandmarkEntry[];
  lmSet: (landmark: LandmarkEntry, level: number) => boolean;
  bias: Matrix4;
}

export interface ShadowFrame {
  sunDirection: Vector3;
  halfSizes: number[];
  getCenter: (cascadeIndex: number, halfSize: number) => Vector3;
  /** меняется, когда приехали или уехали кварталы */
  sceneVersion: number;
  frame: number;
}

/** Каскад, который рисуют по частям в запасную карту. */
export interface ShadowJob {
  cascade: number;
  halfSize: number;
  sceneVersion: number;
  center: Vector3;
  drawnFrame: number;
  sunDirection: Vector3;
  camera: OrthographicCamera;
  partsDone: number;
  partCount: number;
  id: number;
}

/** Ближняя карта без движущихся предметов. */
type StaticShadow = Pick<ShadowMap, 'r'> & Required<Pick<ShadowMap, 'drawnFrame' | 'sceneVersion' | 'sunDirection'>> & { center: Vector3 };

export type ShadowCascades = ReturnType<typeof createShadowCascades>;

export function createShadowCascades({
  shadowMaps: cascades,
  mkSM: createShadowTarget,
  sharedUniforms,
  renderer,
  draw: drawScene,
  getLandmarks: getLodLayers,
  lmSet: setLodLevel,
  bias: biasMatrix,
}: ShadowCascadeParts) {
  let triangleBudget = 90000;
  let isFlying = false;
  let nearStatic: StaticShadow | null = null;
  let spareTarget: Pick<ShadowMap, 'r'> | null = null;
  let job: ShadowJob | null = null;
  let jobCounter = 0;
  let lastFrame = 1000000000;
  let lastApplyFrame = -99;
  const matrix = new Matrix4();
  const snapped = new Vector3();
  const countTriangles = (mesh: EngineMesh) => {
    const geometry = mesh.geometry;
    const vertexCount = geometry.index ? geometry.index.count : geometry.attributes.position.count;
    return (
      (Math.min(vertexCount, geometry.drawRange.count) / 3) *
      (geometry.isInstancedBufferGeometry ? Math.min(geometry.instanceCount!, 1000000000) : 1)
    );
  };
  const placeCamera = (camera: OrthographicCamera, cascade: number, center: Vector3, halfSize: number, sunDirection: Vector3) => {
    const texelSize = (2 * halfSize) / cascades[cascade].mapSize;
    camera.left = camera.bottom = -halfSize;
    camera.right = camera.top = halfSize;
    camera.near = halfSize < 40 ? 600 : 1;
    camera.far = halfSize < 40 ? 1900 : 3200;
    camera.up.set(0, 1, 0);
    camera.position.copy(sunDirection).multiplyScalar(1500);
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld();
    snapped.copy(center).applyMatrix4(camera.matrixWorldInverse.copy(camera.matrixWorld).invert());
    snapped.x = Math.round(snapped.x / texelSize) * texelSize;
    snapped.y = Math.round(snapped.y / texelSize) * texelSize;
    snapped.z = 0;
    snapped.applyMatrix4(camera.matrixWorld);
    camera.position.copy(snapped);
    camera.position
      .addScaledVector(sunDirection, -sunDirection.dot(camera.position))
      .addScaledVector(sunDirection, sunDirection.dot(center) + 1500);
    camera.updateMatrixWorld();
    camera.updateProjectionMatrix();
    camera.matrixWorldInverse.copy(camera.matrixWorld).invert();
    return camera;
  };
  const startJob = (cascade: number, center: Vector3, halfSize: number, sceneVersion: number, sunDirection: Vector3, frame: number) => {
    const state = cascades[cascade];
    spareTarget ||= createShadowTarget(state.mapSize);
    job = {
      cascade,
      halfSize,
      sceneVersion,
      center,
      drawnFrame: frame,
      sunDirection: sunDirection.clone(),
      camera: placeCamera((state.spareCamera ||= new OrthographicCamera()), cascade, center, halfSize, sunDirection),
      partsDone: 0,
      partCount: 1,
      id: ++jobCounter,
    };
  };
  const applyJob = () => {
    const { cascade, camera } = job!;
    const state = cascades[cascade];
    const renderedTarget = spareTarget!.r;
    if (cascade) {
      spareTarget!.r = state.r;
      state.r = renderedTarget;
      sharedUniforms[('uS' + cascade) as 'uS0'].value = renderedTarget.depthTexture;
      Object.assign(state, {
        center: job!.center,
        drawnFrame: job!.drawnFrame,
        sceneVersion: job!.sceneVersion,
        sunDirection: job!.sunDirection,
      });
    } else {
      spareTarget = nearStatic
        ? {
            r: nearStatic.r,
          }
        : null;
      nearStatic = {
        r: renderedTarget,
        center: job!.center,
        drawnFrame: job!.drawnFrame,
        sceneVersion: job!.sceneVersion,
        sunDirection: job!.sunDirection,
      };
    }
    state.ok = state.r;
    state.halfSize = job!.halfSize;
    state.spareCamera = state.camera;
    state.camera = camera;
    matrix.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    sharedUniforms[('uM' + cascade) as 'uM0'].value.multiplyMatrices(biasMatrix, matrix);
    job = null;
    lastApplyFrame = lastFrame;
    return cascade == 0;
  };
  const runJob = (finishAll: boolean) => {
    const { cascade, camera } = job!;
    if (cascade) {
      for (const layer of getLodLayers()) {
        layer.mesh.userData.isHidden = !setLodLevel(layer, Math.max(layer.level, cascade + 1));
      }
    }
    shadows.casterFilter = cascade ? 0 : 1;
    do {
      sharedUniforms.uVP.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
      renderer.setRenderTarget(spareTarget!.r);
      if (!job!.partsDone) {
        renderer.clear();
      }
      shadows.on = true;
      drawScene('d', camera, cascade);
      shadows.on = false;
      job!.partsDone++;
    } while (finishAll && job!.partsDone < job!.partCount);
    shadows.casterFilter = 0;
    if (cascade) {
      for (const layer of getLodLayers()) {
        layer.mesh.userData.isHidden = false;
        setLodLevel(layer, layer.level);
      }
    }
    return job!.partsDone >= job!.partCount && applyJob();
  };
  const composeNear = () => {
    const near = cascades[0];
    const camera = near.camera;
    near.skippedFrames = 0;
    sharedUniforms.uVP.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    renderer.initRenderTarget(near.r);
    renderer.copyTextureToTexture(nearStatic!.r.depthTexture!, near.r.depthTexture!);
    if (!isFlying) {
      shadows.casterFilter = 2;
      renderer.setRenderTarget(near.r);
      drawScene('d', camera, 0);
      shadows.casterFilter = 0;
    }
  };
  const shadows = {
    casterFilter: 0,
    on: false,
    get job() {
      return job;
    },
    cut(objects: EngineMesh[]) {
      if (!job!.partsDone) {
        let total = 0;
        for (const object of objects) {
          const info = object.userData;
          info.shadowJobId = job!.id;
          info.shadowJobPart = (total / triangleBudget) | 0;
          total += countTriangles(object);
        }
        job!.partCount = Math.max(1, Math.ceil(total / triangleBudget));
      }
      let kept = 0;
      for (const object of objects) {
        const info = object.userData;
        if ((info.shadowJobId == job!.id ? Math.min(info.shadowJobPart, job!.partCount - 1) : job!.partCount - 1) == job!.partsDone) {
          objects[kept++] = object;
        }
      }
      objects.length = kept;
    },
    frame({ sunDirection, halfSizes, getCenter, sceneVersion, frame, rest: restFrames, fly: isFlying2 }: ShadowFrame & { rest: number; fly: boolean }) {
      triangleBudget = isFlying2 ? 45000 : 90000;
      isFlying = isFlying2;
      const isStale = frame < lastFrame || !nearStatic || cascades.some((cascade, i) => cascade.ok !== cascade.r || (i && !cascade.center));
      lastFrame = frame;
      if (isStale) {
        job = null;
        for (const index of [1, 2, 0]) {
          startJob(index, getCenter(index, halfSizes[index]), halfSizes[index], sceneVersion, sunDirection, frame);
          runJob(true);
        }
        return composeNear();
      }
      if (!job && !(isFlying2 && cascades[0].halfSize == halfSizes[0] && frame - lastApplyFrame < 8)) {
        const center = getCenter(0, halfSizes[0]);
        if (
          cascades[0].halfSize != halfSizes[0] ||
          nearStatic!.center.distanceTo(center) > (isFlying2 ? halfSizes[0] * 0.2 : 5) ||
          frame - nearStatic!.drawnFrame > 150 ||
          (nearStatic!.sceneVersion != sceneVersion && frame - nearStatic!.drawnFrame > (quality.mid && quality.go ? 90 : 40)) ||
          nearStatic!.sunDirection.dot(sunDirection) < 0.99999
        ) {
          startJob(0, center, halfSizes[0], sceneVersion, sunDirection, frame);
        } else {
          for (const index of [1, 2]) {
            const state = cascades[index];
            const center = getCenter(index, halfSizes[index]);
            const age = frame - state.drawnFrame!;
            if (
              state.halfSize != halfSizes[index] ||
              age > (index > 1 ? 400 : 90) ||
              state.center!.distanceTo(center) / halfSizes[index] > (isFlying2 ? 0.16 : 0.09) ||
              (state.sceneVersion != sceneVersion && age > (quality.mid && quality.go ? 45 : 12)) ||
              (state.sunDirection!.dot(sunDirection) < 0.99999 && age > 3)
            ) {
              startJob(index, center, halfSizes[index], sceneVersion, sunDirection, frame);
              break;
            }
          }
        }
      }
      const shouldRun = !!job && !(quality.mid && quality.go && frame & 1);
      const isFinished = shouldRun && runJob(false);
      const near = cascades[0];
      if (isFinished || (!isFlying2 && near.skippedFrames! >= Math.max(restFrames, shouldRun ? 2 : 0))) {
        composeNear();
      } else {
        near.skippedFrames!++;
      }
    },
    reset() {
      lastFrame = 1000000000;
    },
    free() {
      if (!(!nearStatic && !spareTarget)) {
        for (const target of [nearStatic, spareTarget]) {
          if (target) {
            target.r.depthTexture!.dispose();
            target.r.dispose();
          }
        }
        nearStatic = spareTarget = job = null;
      }
    },
  };
  return shadows;
}
