import { Matrix4, OrthographicCamera, Vector3 } from 'three';
import type { EngineMesh } from '../draw-batching.ts';
import type { ShadowCascadeParts, ShadowFrame, ShadowJob } from './create-shadow-cascades.ts';
import type { ShadowMap } from '../shadow-maps.ts';
import type { WebGLRenderTarget } from 'three';

/** каскады теней со статичными слоями и подвижными поверх */
export type StreamingShadowCascades = ReturnType<typeof createStreamingShadowCascades>;

export function createStreamingShadowCascades({
  shadowMaps: cascades,
  mkSM: createShadowTarget,
  sharedUniforms,
  renderer,
  draw: drawScene,
  getLandmarks: getLodLayers,
  lmSet: setLodLevel,
  bias: biasMatrix,
}: ShadowCascadeParts) {
  let triangleBudget = 100000;
  let staticTargets: (WebGLRenderTarget | null)[] = [null, null];
  let spareTarget: Pick<ShadowMap, 'r'> | null = null;
  let job: ShadowJob | null = null;
  let jobCounter = 0;
  let lastFrame = 1000000000;
  const _unused = 0;
  let framesSinceCompose = 0;
  let isNearDirect = false;
  let waitedFrames = 0;
  const matrix = new Matrix4();
  const snapped = new Vector3();
  const previousSun = new Vector3();
  const moveThresholds = [0.16, 0.1, 0.08];
  const maxAges = [150, 300, 600];
  const countTriangles = (mesh: EngineMesh) => {
    const geometry = mesh.geometry;
    const vertexCount = geometry.index ? geometry.index.count : geometry.attributes.position?.count || 0;
    return (
      (Math.min(vertexCount, geometry.drawRange.count) / 3) *
      (geometry.isInstancedBufferGeometry ? Math.min(geometry.instanceCount!, 1000000000) : 1)
    );
  };
  const placeCamera = (camera: OrthographicCamera, cascade: number, center: Vector3, halfSize: number, sunDirection: Vector3) => {
    const texelSize = (2 * halfSize) / cascades[cascade].mapSize;
    camera.left = camera.bottom = -halfSize;
    camera.right = camera.top = halfSize;
    camera.near = cascade ? 1 : 600;
    camera.far = cascade ? 3200 : 1900;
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
  const setViewProjection = (camera: OrthographicCamera) => sharedUniforms.uVP.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const setShadowMatrix = (cascade: number) =>
    sharedUniforms[('uM' + cascade) as 'uM0'].value.multiplyMatrices(
      biasMatrix,
      matrix.multiplyMatrices(cascades[cascade].camera.projectionMatrix, cascades[cascade].camera.matrixWorldInverse),
    );
  const startJob = (cascade: number, center: Vector3, halfSize: number, sceneVersion: number, sunDirection: Vector3, frame: number) => {
    const state = cascades[cascade];
    spareTarget ||= createShadowTarget(state.mapSize, 1);
    job = {
      cascade,
      halfSize,
      sceneVersion,
      center: center.clone(),
      drawnFrame: frame,
      sunDirection: sunDirection.clone(),
      camera: placeCamera((state.spareCamera ||= new OrthographicCamera()), cascade, center, halfSize, sunDirection),
      partsDone: 0,
      partCount: 1,
      id: ++jobCounter,
    };
  };
  const setJobLod = (cascade: number, isEntering: boolean) => {
    const level = cascade || shadows.lite ? (cascade ? cascade + 1 : 1) : -1;
    for (const layer of getLodLayers()) {
      if (isEntering) {
        if (level > 0) {
          layer.mesh.userData.isHidden = !setLodLevel(layer, Math.max(layer.level, level));
        }
      } else {
        layer.mesh.userData.isHidden = false;
        setLodLevel(layer, layer.level);
      }
    }
  };
  const applyJob = () => {
    const { cascade, camera } = job!;
    const state = cascades[cascade];
    const renderedTarget = spareTarget!.r;
    if (cascade > 1) {
      spareTarget!.r = state.r;
      state.r = renderedTarget;
      sharedUniforms[('uS' + cascade) as 'uS0'].value = renderedTarget.depthTexture;
    } else {
      spareTarget = staticTargets[cascade]
        ? {
            r: staticTargets[cascade],
          }
        : null;
      staticTargets[cascade] = renderedTarget;
      if (cascade) {
        framesSinceCompose = 1000000000;
      } else {
        isNearDirect = false;
      }
    }
    Object.assign(state, {
      center: job!.center,
      drawnFrame: job!.drawnFrame,
      sceneVersion: job!.sceneVersion,
      sunDirection: job!.sunDirection,
      halfSize: job!.halfSize,
      spareCamera: state.camera,
      camera,
    });
    state.ok = state.r;
    if (cascade != 1) {
      setShadowMatrix(cascade);
    }
    job = null;
  };
  const runJob = (finishAll: boolean) => {
    const { cascade, camera } = job!;
    setJobLod(cascade, true);
    shadows.casterFilter = 1;
    do {
      setViewProjection(camera);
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
    setJobLod(cascade, false);
    if (job!.partsDone >= job!.partCount) {
      applyJob();
    }
  };
  const composeCascade = (cascade: number) => {
    const state = cascades[cascade];
    setViewProjection(state.camera);
    renderer.initRenderTarget(state.r);
    renderer.copyTextureToTexture(staticTargets[cascade]!.depthTexture!, state.r.depthTexture!);
    shadows.casterFilter = 2;
    renderer.setRenderTarget(state.r);
    drawScene('d', state.camera, cascade);
    shadows.casterFilter = 0;
    if (cascade) {
      setShadowMatrix(1);
      framesSinceCompose = 0;
    }
  };
  const drawNearDirect = (center: Vector3, halfSize: number, sunDirection: Vector3) => {
    const near = cascades[0];
    placeCamera(near.camera, 0, center, halfSize, sunDirection);
    setViewProjection(near.camera);
    setJobLod(0, true);
    renderer.setRenderTarget(near.r);
    renderer.clear();
    drawScene('d', near.camera, 0);
    setJobLod(0, false);
    setShadowMatrix(0);
    isNearDirect = true;
  };
  const shadows = {
    casterFilter: 0,
    on: false,
    lite: true,
    get job() {
      return job && [job.cascade, job.partsDone, job.partCount];
    },
    cut(objects: EngineMesh[]) {
      if (!job!.partsDone) {
        let total = 0;
        for (const object of objects) {
          const info = object.userData;
          info.shadowJobId = job!.id;
          info.shadowJobPart = (total / triangleBudget) | 0;
          total += countTriangles(object) + 400;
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
    frame({
      sunDirection,
      halfSizes,
      getCenter,
      sceneVersion,
      frame,
      qualityLevel: quality,
      composeInterval,
      near: isNearDirty,
      wait: isWaiting,
    }: ShadowFrame & { qualityLevel: number; composeInterval: number; near: boolean; wait: boolean }) {
      shadows.lite = quality < 2;
      const isSunJump = previousSun.dot(sunDirection) < 1 - 1e-9 && frame > 9;
      previousSun.copy(sunDirection);
      const isStale =
        frame < lastFrame ||
        !staticTargets[0] ||
        !staticTargets[1] ||
        cascades.some((cascade, i: number) => cascade.ok !== cascade.r || cascade.halfSize != halfSizes[i] || !cascade.center);
      lastFrame = frame;
      if (isStale) {
        job = null;
        for (const index of [1, 2, 0]) {
          startJob(index, getCenter(index, halfSizes[index]), halfSizes[index], sceneVersion, sunDirection, frame);
          runJob(true);
        }
        composeCascade(1);
        return composeCascade(0);
      }
      const relativeShift = (cascade: number) => cascades[cascade]!.center!.distanceTo(getCenter(cascade, halfSizes[cascade])) / halfSizes[cascade];
      const nearShift = relativeShift(0);
      triangleBudget = (quality ? 120000 : 80000) * (isSunJump || nearShift > 0.5 ? 1.6 : 1);
      if (job && job.cascade && !isSunJump && nearShift > 0.45 && job.partsDone < job.partCount * 0.6) {
        job = null;
      }
      if (!job) {
        let chosen = -1;
        let bestUrgency = 1;
        for (let cascade = 0; cascade < 3; cascade++) {
          const state = cascades[cascade];
          const age = frame - state.drawnFrame!;
          const sunTurn = 1 - state.sunDirection!.dot(sunDirection);
          if (isSunJump && !cascade) {
            continue;
          }
          const urgency = Math.max(
            (relativeShift(cascade) / moveThresholds[cascade]) * (cascade ? 1 : 3),
            age / maxAges[cascade],
            state.sceneVersion != sceneVersion && age > (cascade ? 12 : 40) ? 1.01 + age / 1000 : 0,
            sunTurn > 0.00001 ? 1 + sunTurn * 1000 + age * 0.1 : 0,
          );
          if (urgency > bestUrgency) {
            bestUrgency = urgency;
            chosen = cascade;
          }
        }
        if (chosen >= 0) {
          startJob(chosen, getCenter(chosen, halfSizes[chosen]), halfSizes[chosen], sceneVersion, sunDirection, frame);
        }
      }
      framesSinceCompose++;
      let didRun = false;
      if (job && !(isWaiting && waitedFrames < 2)) {
        waitedFrames = 0;
        if (!(framesSinceCompose > composeInterval * 2)) {
          const index = job.cascade;
          runJob(false);
          didRun = true;
          if (!index && !job) {
            isNearDirty = true;
          }
        }
      } else {
        waitedFrames++;
      }
      if (isSunJump || (isNearDirect && (job || cascades[0]!.sunDirection!.dot(sunDirection) < 0.99999))) {
        drawNearDirect(getCenter(0, halfSizes[0]), halfSizes[0], sunDirection);
      } else if (isNearDirty || isNearDirect) {
        if (isNearDirect) {
          drawNearDirect(getCenter(0, halfSizes[0]), halfSizes[0], sunDirection);
        } else {
          composeCascade(0);
        }
      }
      if (!didRun && framesSinceCompose >= composeInterval) {
        composeCascade(1);
      }
    },
    reset() {
      lastFrame = 1000000000;
    },
    free() {
      if (!(!staticTargets[0] && !spareTarget)) {
        for (const target of [staticTargets[0], staticTargets[1], spareTarget && spareTarget.r]) {
          if (target) {
            target.depthTexture!.dispose();
            target.dispose();
          }
        }
        staticTargets = [null, null];
        spareTarget = job = null;
      }
    },
  };
  return shadows;
}
