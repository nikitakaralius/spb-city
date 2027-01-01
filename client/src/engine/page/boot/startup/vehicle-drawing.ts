import {
  BufferAttribute,
  CustomBlending,
  DynamicDrawUsage,
  InstancedBufferGeometry,
  InstancedInterleavedBuffer,
  InterleavedBufferAttribute,
  Mesh,
  OneFactor,
  OneMinusSrcAlphaFactor,
  Vector3,
} from 'three';
import { boatModeState } from '../../player/boat-mode.ts';
import { player } from '../../player/placement.ts';
import { tramModeState } from '../../player/tram-mode.ts';
import { buildPropGeometry, propGeometries } from '../../props/prop-geometries.ts';
import { createMaterial } from '../../render/materials.ts';
import { scene } from '../../render/mesh-registry.ts';
import { makeUniform } from '../../render/shared-uniforms.ts';
import { isMobile, renderHeight } from '../../render/renderer.ts';
import { isWeakAndLow } from '../../tiles/tile-streaming.ts';
import { carLightsGeometry } from '../../traffic/car-effects.ts';
import carLightsFragment from '../../traffic/shaders/car-lights.frag.wgsl';
import carLightsVertex from '../../traffic/shaders/car-lights.vert.wgsl';
import { isOnTramRails, packColorAndWheelRoll, randomCarModel, streetTrafficState } from '../../traffic/street-traffic.ts';
import { addTramModels } from '../../traffic/transit-models.ts';
import { createVehicleRenderer } from '../../traffic/vehicle-render.ts';
import { currentSky } from '../../weather/day-state.ts';
import { addDynamicInstances, addVehicleInstances } from './instanced-meshes.ts';
import type { BufferGeometry } from 'three';
import type { EngineMaterial } from '../../render/materials.ts';

function createCarLightsMesh() {
  const carLightsMesh = new Mesh(
    carLightsGeometry({
      InstancedBufferGeometry,
      BufferAttribute,
      InstancedInterleavedBuffer,
      InterleavedBufferAttribute,
      DynamicDrawUsage,
    }),
    createMaterial(
      carLightsVertex,
      carLightsFragment,
      {
        uO: makeUniform(new Vector3()),
        uFx: makeUniform(1),
      },
      {
        transparent: true,
        depthWrite: false,
        blending: CustomBlending,
        blendSrc: OneFactor,
        blendDst: OneMinusSrcAlphaFactor,
        polygonOffset: true,
        polygonOffsetFactor: -3,
        polygonOffsetUnits: -12,
      },
    ),
  );
  carLightsMesh.frustumCulled = false;
  (carLightsMesh.material as EngineMaterial).fxc = 1;
  return carLightsMesh;
}

/** рисование машин и их фар */
export function setUpVehicleDrawing() {
  const carLightsMesh = createCarLightsMesh();
  carLightsMesh.renderOrder = 4;
  scene.add(carLightsMesh);
  streetTrafficState.vehicleRenderer = createVehicleRenderer({
    propGeometries,
    far: true,
    weak: () => isWeakAndLow(),
    rows: isMobile ? 0 : () => renderHeight,
    addInstances: (geometry: BufferGeometry, capacity: number) => addVehicleInstances(geometry, capacity, 1),
    lightsMesh: carLightsMesh,
    player,
    isOnTramTrack: isOnTramRails,
    kind: randomCarModel,
    roll: packColorAndWheelRoll,
    winter: () => currentSky.win,
  });
  streetTrafficState.vehicleMeshes = streetTrafficState.vehicleRenderer!.meshes;
}

/** двери и салон трамвая */
export function setUpTramDrawing() {
  addTramModels(propGeometries, buildPropGeometry);
  tramModeState.tramDoorMesh = addVehicleInstances(propGeometries.door, 64);
  tramModeState.tramSalonMesh = addDynamicInstances(propGeometries.salon, 1, '');
  tramModeState.tramSalonMesh.geometry.instanceCount = 1;
  tramModeState.tramSalonMesh.userData.on = false;
}

/** лодка игрока */
export function setUpBoat() {
  boatModeState.boatMesh = addDynamicInstances(propGeometries.boat, 1, '');
  boatModeState.boatMesh!.geometry.instanceCount = 1;
}
