import * as THREE from 'three';
import { AdditiveBlending, BufferAttribute, BufferGeometry, Matrix4, Mesh, Points, Vector3, Vector4 } from 'three';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { squareLevels } from '../../shared/city/izhevsk-square.ts';
import { collectCurbSegments } from '../city/road-fixes.ts';
import { bridgeWallSegments } from './nevsky-bridge.ts';
import { tileIndexAt } from '../../shared/city/grid.ts';
import { quality } from '../boot/quality.ts';
import genericFragment from '../shaders/surface/generic.frag.glsl';
import genericVertex from '../shaders/surface/generic.vert.glsl';
import instancedFragment from '../shaders/surface/instanced.frag.glsl';
import instancedVertex from '../shaders/surface/instanced.vert.glsl';
import fireworkFragment from '../shaders/firework.frag.glsl';
import fireworkVertex from '../shaders/firework.vert.glsl';
import { createLandmarkMerger } from '../render/landmark-streaming/create-landmark-merger.ts';
import { createLandmarkStreamer } from '../render/landmark-streaming/create-landmark-streamer.ts';
import { decodeDistrictData } from '../../shared/city/district-data.ts';
import { packedMetroData } from '../traffic/metro.ts';
import { createTowerLods, powerPylonBuilder, towerCraneBuilder } from '../props/structures.ts';
import { createGeneratorQueue } from '../boot/frame-scheduler.ts';
import { detailColliders } from './local-details.ts';
import { makeUniform } from '../render/shared-uniforms.ts';
import { isMobile, renderHeight } from '../render/webgl-renderer.ts';
import { createMaterial } from '../render/materials.ts';
import { isLightDesktop, qualityLevel } from '../boot/quality-level.ts';
import { addMesh, scene, uploadQueue, withBoundingSphere } from '../render/mesh-registry.ts';
import { releaseAfterUpload } from '../tiles/tile-assembly/kit.ts';
import { tileMatrix } from '../tiles/tile-assembly.ts';
import { tileStreamingState } from '../tiles/tile-streaming.ts';
import { instancedGeometry, leanMode, visibilityState } from '../tiles/visibility.ts';
import { player } from '../player/placement.ts';
import { buildPropGeometry } from '../props/prop-geometries.ts';
import { collisionState, segmentBuilders, wallSegmentsByTile } from '../player/collision.ts';
import { bridgeLeaves, groundHeightState } from '../city/ground-height.ts';
import { createLabelElements, landmarkLabels, locateLabels } from '../ui/landmark-labels.ts';
import { towerLightSpots } from '../render/street-lights.ts';
import { camera } from '../render/render-frame.ts';
import { horizonOcclusion } from '../render/draw-pass.ts';
import { riverFestivalState } from '../places/river-festival.ts';
import type { GeneratorQueue } from '../boot/frame-scheduler.ts';
import type { LandmarkCell, LandmarkEntry, LandmarkStreamer } from '../render/landmark-streaming/create-landmark-streamer.ts';
import type { PackedGeometry } from '../../shared/geometry/mesh-builder.ts';
import type { RequestLandmarks } from '../render/landmark-streaming/create-landmark-streamer/requests.ts';
import type { UniformMap } from '../render/three-internals.ts';
import type { Vec2 } from '../../shared/math/vec3.ts';
import { getHills } from '../../shared/city/hills.ts';
import { cliffWalls } from '../../shared/city/cliffs.ts';
import type { PalaceBridge } from '../city/ground-height.ts';
import type { EngineMesh } from '../render/draw-batching.ts';
import type { PackedTops } from '../../shared/landmarks/tops.ts';

interface LandmarkLodState {
  requestLandmarks: RequestLandmarks;
  isFullDetailForced: number;
  isCoarsestForced: number;
  currentLandmarkWorker: () => Worker | null;
  stopLandmarkWorker: () => boolean;
}

export const landmarkLodState: LandmarkLodState = {
  requestLandmarks: undefined!,
  isFullDetailForced: 0,
  isCoarsestForced: 0,
  currentLandmarkWorker: undefined!,
  stopLandmarkWorker: undefined!,
};

export let buildQueue: GeneratorQueue;

export let stepTowerLods = () => {};

export const landmarkEntries: LandmarkEntry[] = [];

/** Дворцовый мост со спусками и поднятыми створками, м от середины */
const BRIDGE_REACH = 300;

const landmarkFarLimits = [2200, 3800, 6000];

const lowMobileDistances = [16, 110, 500];

let mobileDistances: number[][];

export function startLandmarkLod() {
  buildQueue = createGeneratorQueue();
  mobileDistances = [
    [45, 170, 800],
    [50, 300, 1200],
    [180, 650, 2600],
  ].map((distances) => distances.map((distance) => distance * quality.landmarkDistanceScale));
}

export const setLandmarkLevel = (landmark: LandmarkEntry, level: number) => {
  for (level = Math.min(level, landmark.g.length - 1); level < 3 && landmark.z && landmark.g[level] === undefined;) {
    level++;
  }
  const levelGeometry = landmark.g[level];
  if (levelGeometry) {
    landmark.mesh.geometry = levelGeometry;
    return true;
  }
  return false;
};

const leanDistances = [0, -1, 190];

const desktopDistances = [0, 0, 0];

/** пороги детализации по высоте кадра и углу обзора */
const lodDistances = () => {
  if (isMobile) {
    return mobileDistances[qualityLevel];
  }
  const isLight = isLightDesktop();
  const pixelsPerMeter = (Math.min(renderHeight, innerHeight * 1.5) / 2 / Math.tan((camera.fov * Math.PI) / 360)) * (isLight ? 0.55 : 1);
  if (!qualityLevel || isLight) {
    desktopDistances[0] = 0.07 * pixelsPerMeter;
    desktopDistances[1] = 0.26 * pixelsPerMeter;
    desktopDistances[2] = 1.2 * pixelsPerMeter;
    return desktopDistances;
  }
  desktopDistances[0] = Math.max(120, 0.14 * pixelsPerMeter);
  desktopDistances[1] = (qualityLevel > 1 ? 0.5 : 0.4) * pixelsPerMeter;
  desktopDistances[2] = (qualityLevel > 1 ? 1.3 : 1) * pixelsPerMeter;
  return desktopDistances;
};

/** выбирает уровень детализации каждого памятника по расстоянию */
export function updateLandmarkLevels() {
  const distances = landmarkLodState.isCoarsestForced
    ? [-1, -1, -1]
    : landmarkLodState.isFullDetailForced
      ? [500, 500, 100000]
      : isMobile && !qualityLevel
        ? leanMode.on
          ? leanDistances
          : lowMobileDistances
        : lodDistances();
  for (const landmark of landmarkEntries) {
    const bounds = landmark.b;
    const distance = vectorLength(
      Math.max(0, bounds[0] - player.x, player.x - bounds[1]),
      Math.max(0, bounds[2] - player.eyeHeight, player.eyeHeight - bounds[3]),
      Math.max(0, bounds[4] + player.y, -player.y - bounds[5]),
    );
    let level = isMobile && !qualityLevel && landmark.boundingSphere.radius > 12 && !landmarkLodState.isFullDetailForced ? 1 : 0;
    for (; level < 3 && distance > distances[level];) {
      level++;
    }
    landmark.level = level;
    landmark.mesh.userData.z = distance;
    const isShown = (landmark.on =
      setLandmarkLevel(landmark, level) && (!landmark.maxDistances || distance < landmark.maxDistances[qualityLevel]));
    landmark.mesh.userData.on = isShown && !(level > 2 && landmark.mesh.userData.cut && !(landmark.mesh.userData.cut as () => boolean)());
  }
  if (landmarkStreamer) {
    landmarkStreamer.step();
  }
}

export let landmarkStreamer: LandmarkStreamer | null = null;

landmarkLodState.currentLandmarkWorker = () => null;

landmarkLodState.stopLandmarkWorker = () => false;

/** данные города для воркера: Зимний дворец, мост, ЗСД, метро */
export function collectLandmarkContext() {
  const buildings = tileStreamingState.city.buildings;
  const palaceIndex = ((x: number, y: number, maxDistance: number) => {
    let nearestIndex = -1;
    let nearestDistance = maxDistance;
    for (let rowOffset = -1; rowOffset < 2; rowOffset++) {
      for (let columnOffset = -1; columnOffset < 2; columnOffset++) {
        const tileIndex = tileIndexAt(x + columnOffset * 250, y + rowOffset * 250);
        const firstBuilding = buildings.firstInTile[tileIndex];
        for (
          let buildingIndex = firstBuilding;
          firstBuilding >= 0 && buildingIndex < firstBuilding + buildings.countInTile[tileIndex];
          buildingIndex++
        ) {
          const ringStart = buildings.ring[buildings.firstRing[buildingIndex]];
          const ringEnd = buildings.ring[buildings.firstRing[buildingIndex] + 1];
          let centerX = 0;
          let centerY = 0;
          for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
            centerX += buildings.pointX[pointIndex] / (ringEnd - ringStart);
            centerY += buildings.pointY[pointIndex] / (ringEnd - ringStart);
          }
          const distance = vectorLength(centerX - x, centerY - y);
          if (distance < nearestDistance && ringEnd - ringStart > 30) {
            nearestDistance = distance;
            nearestIndex = buildingIndex;
          }
        }
      }
    }
    return nearestIndex;
  })(-106.8, 155, 60);
  const palaceWalls: number[][] = [];
  if (palaceIndex >= 0) {
    const ringStart = buildings.ring[buildings.firstRing[palaceIndex]];
    const ringEnd = buildings.ring[buildings.firstRing[palaceIndex] + 1];
    for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
      const nextPoint = pointIndex + 1 < ringEnd ? pointIndex + 1 : ringStart;
      palaceWalls.push([
        buildings.pointX[pointIndex],
        buildings.pointY[pointIndex],
        buildings.pointX[nextPoint],
        buildings.pointY[nextPoint],
      ]);
    }
  }
  const bridgeRoad = tileStreamingState.city.roads.filter(
    (road) => tileStreamingState.city.names[road.nameIndex - 1] == 'Дворцовый мост' && road.z && road.points.length > 10,
  )[0];
  const bridgeStart = [-507, 342.5];
  const bridgeEnd = [-353, 134.5];
  const bridgeLength = vectorLength(bridgeEnd[0] - bridgeStart[0], bridgeEnd[1] - bridgeStart[1]);
  const bridgeProfile: number[][] = [];
  if (bridgeRoad) {
    for (let pointIndex = 0; pointIndex < bridgeRoad.points.length / 2; pointIndex++) {
      bridgeProfile.push([
        ((bridgeRoad.points[pointIndex * 2] - bridgeStart[0]) * (bridgeEnd[0] - bridgeStart[0]) +
          (bridgeRoad.points[pointIndex * 2 + 1] - bridgeStart[1]) * (bridgeEnd[1] - bridgeStart[1])) /
          bridgeLength /
          bridgeLength,
        bridgeRoad.z![pointIndex],
      ]);
    }
  }
  bridgeProfile.sort((pointA, pointB) => pointA[0] - pointB[0]);
  return {
    win: palaceWalls,
    levels: squareLevels(),
    bridgeProfile,
    sub: packedMetroData,
    near: isMobile ? [mobileDistances[qualityLevel][1] + 160, mobileDistances[qualityLevel][2] + 150] : [500, 1100],
    ...(isMobile
      ? {}
      : {
          diameterSections: tileStreamingState.city.roads
            .filter((road) => road.z && road.w >= 14 && tileStreamingState.city.names[road.nameIndex - 1] == 'ЗСД')
            .map((road) => [[...road.points], [...road.z!], road.w]),
        }),
    at: [player.x, player.y],
    needsOcclusion: 1,
    tags: locateLabels().map(({ x, y, r: radius, topHeight: height }) => ({
      x,
      y,
      r: radius,
      topHeight: height,
    })),
  };
}

/** ставит готовые памятники, створки моста, бриг, салют и столкновения */
/** Готовая фигура памятника от воркера. */
interface LandmarkShape {
  g: PackedGeometry;
  solids: number[][];
  ch?: unknown;
}

interface LabelTop {
  topHeight: number;
  topX: number;
  topZ: number;
}

/** Первая посылка с памятниками: преграды, метки, клетки и половины Дворцового моста. */
export interface LandmarksPayload {
  solids: number[][][];
  tops: PackedTops;
  tags: LabelTop[];
  cells: LandmarkCell[];
  palaceBridge: PalaceBridge;
  fixedSpan: LandmarkShape;
  startLeaf: LandmarkShape;
  endLeaf: LandmarkShape;
  ship: LandmarkShape;
}

export function addLandmarks(payload: LandmarksPayload) {
  const wrapShape = (shape: LandmarkShape) => ({
    positions: shape.g.positions,
    indices: shape.g.indices,
    solids: shape.solids,
    ch: shape.ch,
    packGeometry: () => shape.g,
  });
  const firstShape = {
    solids: payload.solids[0],
  };
  collisionState.landmarkSegments = firstShape.solids;
  collisionState.landmarkOutlines = getHills() ? [...firstShape.solids, ...cliffWalls().outlines] : firstShape.solids.slice();
  collisionState.landmarkTops.add(payload.tops);
  payload.tags.forEach((labelPoint, labelIndex) => {
    landmarkLabels[labelIndex].topHeight = labelPoint.topHeight;
    landmarkLabels[labelIndex].worldX = labelPoint.topX;
    landmarkLabels[labelIndex].worldZ = labelPoint.topZ;
  });
  createLabelElements();
  const landmarkUniforms = {
    uO: makeUniform(new Vector3()),
    uMat: makeUniform(tileMatrix),
    uS: makeUniform(1),
  };
  const addLandmarkMesh = (wrappedShape: ReturnType<typeof wrapShape>, extraUniforms?: UniformMap) => {
    const packedShape = wrappedShape.packGeometry();
    const indexCount = packedShape.indices.length;
    const geometry = new BufferGeometry();
    geometry.setAttribute('aP', releaseAfterUpload(new BufferAttribute(packedShape.positions, 4)));
    geometry.setAttribute('aN', releaseAfterUpload(new BufferAttribute(packedShape.normals, 4)));
    geometry.setAttribute('aK', releaseAfterUpload(new BufferAttribute(packedShape.colors, 4)));
    geometry.setAttribute('aT', releaseAfterUpload(new BufferAttribute(packedShape.uvs, 2)));
    geometry.setIndex(releaseAfterUpload(new BufferAttribute(packedShape.indices, 1)));
    const mesh = addMesh(
      geometry,
      genericVertex,
      genericFragment,
      {
        ...landmarkUniforms,
        ...extraUniforms,
      },
      `#define LM
`,
    );
    mesh.userData.on = true;
    return mesh;
  };
  collisionState.landmarkSegments = collisionState.landmarkSegments.concat(
    payload.solids[1],
    payload.solids[2] || [],
    bridgeWallSegments(),
    collectCurbSegments(tileStreamingState.city),
    detailColliders(),
  );
  wallSegmentsByTile.clear();
  segmentBuilders.clear();
  buildQueue.put(
    (function* () {
      const districtData = yield* decodeDistrictData(packedMetroData);
      yield;
      const propTools = {
        proto: buildPropGeometry,
        mesh: (towerGeometry: BufferGeometry, capacity: number) =>
          addMesh(
            instancedGeometry(towerGeometry, new Float32Array(capacity * 4), new Float32Array(capacity * 4), 0),
            instancedVertex,
            instancedFragment,
            {
              uO: landmarkUniforms.uO,
            },
            '',
            {
              refl: false,
            },
          ),
      };
      const pylonSpots: number[][] = [];
      const craneSpots = districtData.constructionSites
        .map(
          ([x, y, angle, unusedPart, floorCount], craneIndex) =>
            floorCount > 3 && [
              x + Math.sin(angle) * 13.5,
              y - Math.cos(angle) * 13.5,
              craneIndex * 2.4,
              floorCount < 9 ? 0.24 + floorCount * 0.05 : 0.72 + ((craneIndex * 7) % 10) * 0.045,
            ],
        )
        .filter((spot) => spot) as number[][];
      craneSpots.forEach((crane) => towerLightSpots.push([crane[0], crane[1], 72.8 * crane[3]]));
      for (const { isHighVoltage, path: linePoints } of districtData.powerLines) {
        linePoints.forEach((point, pointIndex) => {
          const previousPoint = linePoints[Math.max(0, pointIndex - 1)];
          const nextPoint = linePoints[Math.min(linePoints.length - 1, pointIndex + 1)];
          pylonSpots.push([
            point[0],
            point[1],
            Math.atan2(nextPoint[1] - previousPoint[1], nextPoint[0] - previousPoint[0]) + Math.PI / 2,
            isHighVoltage ? 1.2 : 1,
          ]);
        });
      }
      const stepPylons = yield* createTowerLods(propTools, pylonSpots, powerPylonBuilder, [
        [180, 2200],
        [330, 3600],
        [450, 5000],
      ]);
      const stepCranes = yield* createTowerLods(propTools, craneSpots, towerCraneBuilder, [
        [220, 3000],
        [420, 4500],
        [600, 6500],
      ]);
      stepTowerLods = () => {
        stepPylons(player.x, player.y, qualityLevel);
        stepCranes(player.x, player.y, qualityLevel);
      };
    })(),
  );
  {
    const farUniforms = {
      uMat: landmarkUniforms.uMat,
      uS: makeUniform(0.01),
    };
    landmarkStreamer = createLandmarkStreamer({
      three: THREE,
      big: !isMobile,
      stop: () => landmarkLodState.stopLandmarkWorker(),
      landmarkEntries,
      farLodDistances: landmarkFarLimits,
      player,
      far: createLandmarkMerger({
        three: THREE,
        player,
        buildQueue,
        getOcclusion: () => horizonOcclusion,
        lean: () => leanMode.on || isLightDesktop(),
        add: (geometry, origin, matrix) =>
          addMesh(
            geometry,
            genericVertex,
            genericFragment,
            {
              uO: makeUniform(origin),
              ...farUniforms,
              uMat: makeUniform(matrix),
            },
            `#define LM
`,
          ),
      }),
      requestLandmarks: (request) => landmarkLodState.requestLandmarks(request),
      lod: () => (landmarkLodState.isFullDetailForced ? [500, 500, 2000] : lodDistances()),
      moved: () => {
        visibilityState[3] = -1;
      },
      load: (geometry) => {
        const sharedMaterial = landmarkEntries.length ? landmarkEntries[0].mesh.userData.mainMaterial : null;
        if (sharedMaterial) {
          const uploadMesh = new Mesh(geometry, sharedMaterial);
          uploadMesh.matrixAutoUpdate = uploadMesh.frustumCulled = false;
          uploadMesh.userData = {
            mainMaterial: sharedMaterial,
            up: 0,
            z: 0,
          };
          uploadQueue.push(uploadMesh as unknown as EngineMesh);
        }
      },
      put: (geometry, origin) =>
        addMesh(
          geometry,
          genericVertex,
          genericFragment,
          {
            uO: makeUniform(origin),
            ...farUniforms,
          },
          `#define LM
`,
        ),
    });
    landmarkStreamer.cells(payload.cells);
  }
  groundHeightState.palaceBridge = payload.palaceBridge;
  const [centerX, centerY, axisX, axisY] = groundHeightState.palaceBridge.at;
  groundHeightState.palaceBridge.fixedSpan = {
    w: (along: number, across: number): Vec2 => [centerX + along * axisX + across * axisY, -centerY - along * axisY + across * axisX],
  };
  const nearBridge = (mesh: EngineMesh) => {
    withBoundingSphere(mesh.geometry, centerX, 0, -centerY, BRIDGE_REACH);
    return mesh;
  };
  nearBridge(addLandmarkMesh(wrapShape(payload.fixedSpan)));
  for (const [leafShape, hinge, side] of [
    [wrapShape(payload.startLeaf), groundHeightState.palaceBridge.startHinge, 1],
    [wrapShape(payload.endLeaf), groundHeightState.palaceBridge.endHinge, -1],
  ] as [ReturnType<typeof wrapShape>, number[], number][]) {
    const leafMatrix = new Matrix4();
    const leafMesh = nearBridge(
      addLandmarkMesh(leafShape, {
        uMat: makeUniform(leafMatrix),
      }),
    );
    if (!isMobile) {
      leafMesh.userData.casterKind = 1;
    }
    bridgeLeaves.push([leafMatrix, hinge, side]);
  }
  riverFestivalState.shipMatrix = new Matrix4();
  riverFestivalState.shipMesh = addLandmarkMesh(wrapShape(payload.ship), {
    uMat: makeUniform(riverFestivalState.shipMatrix),
  });
  riverFestivalState.shipMesh!.userData.on = false;
  if (!isMobile) {
    riverFestivalState.shipMesh!.userData.casterKind = 1;
  }
  {
    const fireworkGeometry = new BufferGeometry();
    riverFestivalState.fillFireworkGeometry = () => {
      riverFestivalState.fillFireworkGeometry = null;
      const directions = new Float32Array(21000 * 4);
      const burstIndexes = new Float32Array(21000 * 2);
      let pointCursor = 0;
      for (let burst = 0; burst < 14; burst++) {
        for (let spark = 0; spark < 150; spark++) {
          const directionHeight = Math.random() * 2 - 1;
          const angle = Math.random() * 6.283;
          const ringRadius = Math.sqrt(1 - directionHeight * directionHeight);
          const sparkSeed = spark / 150;
          for (let trailStep = 0; trailStep < 10; trailStep++) {
            directions.set([ringRadius * Math.cos(angle), directionHeight, ringRadius * Math.sin(angle), sparkSeed], pointCursor * 4);
            burstIndexes.set([burst, trailStep], pointCursor * 2);
            pointCursor++;
          }
        }
      }
      fireworkGeometry.setAttribute('aD', new BufferAttribute(directions, 4)).setAttribute('aI', new BufferAttribute(burstIndexes, 2));
      fireworkGeometry.setDrawRange(0, 21000);
    };
    const makeBurstVectors = (w: number) => [...Array(14)].map(() => new Vector4(0, 0, 0, w));
    riverFestivalState.fireworkUniforms = {
      uBig: makeUniform(0),
      uA: makeUniform(makeBurstVectors(-1)),
      uB: makeUniform(makeBurstVectors(0)),
    };
    riverFestivalState.fireworkPoints = new Points(
      fireworkGeometry,
      createMaterial(fireworkVertex, fireworkFragment, riverFestivalState.fireworkUniforms as unknown as UniformMap, {
        transparent: true,
        depthWrite: false,
        blending: AdditiveBlending,
      }),
    );
    riverFestivalState.fireworkPoints!.frustumCulled = false;
    riverFestivalState.fireworkPoints!.renderOrder = 4;
    riverFestivalState.fireworkPoints!.visible = false;
    scene.add(riverFestivalState.fireworkPoints);
  }
}
