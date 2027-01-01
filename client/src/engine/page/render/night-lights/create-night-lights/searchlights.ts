import { BufferAttribute, DoubleSide, InstancedBufferAttribute, InstancedBufferGeometry, Mesh } from 'three';
import { vectorLength } from '../../../../shared/math/vector-length.ts';
import { additiveBlend, uniformOf } from './light-mesh.ts';
import searchlightFragment from './shaders/searchlight.frag.wgsl';
import searchlightVertex from './shaders/searchlight.vert.wgsl';
import type { CreateMaterial } from '../../materials.ts';
import type { Scene } from 'three';

/** прожекторы: x, y, высота */
const searchlightSpots = [
  [-560, 560],
  [-505, 640],
  [-150, 985],
  [60, 1010],
  [-265, 215],
  [75, 428],
  [-820, 150],
  [-6414.2, 4732.5, 20.6],
];

/** лучи прожекторов в небо */
export function createSearchlights({ createShader, scene }: { createShader: CreateMaterial; scene: Scene }) {
  const beamGeometry = new InstancedBufferGeometry()
    .setAttribute('position', new BufferAttribute(new Float32Array([-1, 0, 0, 1, 0, 0, 1, 0.25, 0, -1, 0.25, 0, 1, 1, 0, -1, 1, 0]), 3))
    .setAttribute(
      'iP',
      new InstancedBufferAttribute(new Float32Array(searchlightSpots.flatMap(([x, y, height = 4], index) => [x, height, -y, index])), 4),
    );
  const beamStrength = uniformOf(0);
  beamGeometry.setIndex([0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5]);
  beamGeometry.instanceCount = searchlightSpots.length;
  const beamMesh = new Mesh(
    beamGeometry,
    createShader(
      searchlightVertex,
      searchlightFragment,
      {
        uBm: beamStrength,
      },
      {
        ...additiveBlend,
        side: DoubleSide,
      },
    ),
  );
  beamMesh.frustumCulled = false;
  beamMesh.matrixAutoUpdate = false;
  beamMesh.renderOrder = 4;
  beamMesh.visible = false;
  scene.add(beamMesh);
  return function stepBeams(isActive: boolean, dt: number, cameraPos: { x: number; y: number }, night: number) {
    beamStrength.value = Math.max(0, Math.min(1, beamStrength.value + (isActive ? dt * 0.5 : -dt * 0.4)));
    beamMesh.visible = beamStrength.value > 0 || (night > 0.3 && vectorLength(cameraPos.x + 6414, cameraPos.y - 4732) < 4500);
  };
}
