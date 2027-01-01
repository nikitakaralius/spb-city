import planeVertex from './shaders/plane.vert.wgsl';
import propellerDiscVertex from './shaders/propeller-disc.vert.wgsl';
import planeFragment from './shaders/plane.frag.wgsl';
import propellerDiscFragment from './shaders/propeller-disc.frag.wgsl';
import { withDefines } from '../../engine/shared/shader-text.ts';
import { prepareInstances, showInstances } from '../../world/instances.ts';
import { createPlaneShape, KIND, PROPELLER_DISC, SIZE } from './plane-model.ts';
import type { EngineMesh } from '../../engine/page/render/draw-batching.ts';
import type { DrawKit } from '../../world/instances.ts';
import type { PlanePlace } from '../round.ts';

/** место самолёта с креном и тангажом */
type DrawnPlane = PlanePlace & { bank: number; pitch: number };

const VERTEX = withDefines(planeVertex, { BLADE_KIND_FROM: KIND.blade - 0.5, BLADE_KIND_TO: KIND.blade + 0.5 });
const DISC_VERTEX = withDefines(propellerDiscVertex, { DISC_RADIUS: PROPELLER_DISC.radius, DISC_AT: PROPELLER_DISC.at });

const createBody = (kit: DrawKit) => {
  const { position, normal, look, index } = createPlaneShape();
  const geometry = new kit.Geometry();
  geometry.setAttribute('position', new kit.Attribute(new Float32Array(position), 3));
  geometry.setAttribute('normal', new kit.Attribute(new Float32Array(normal), 3));
  geometry.setAttribute('aLook', new kit.Attribute(new Float32Array(look), 4));
  geometry.setIndex(new kit.Attribute(new Uint16Array(index), 1));
  prepareInstances(geometry, 1, kit);
  return kit.add(geometry, VERTEX, planeFragment, {}, '', { noShadow: true, refl: false });
};

const createDisc = (kit: DrawKit) => {
  const geometry = new kit.Geometry();
  geometry.setAttribute('position', new kit.Attribute(new Float32Array([-1, -1, 1, -1, 1, 1, -1, 1]), 2));
  geometry.setIndex([0, 1, 2, 0, 2, 3]);
  prepareInstances(geometry, 1, kit);
  return kit.add(geometry, DISC_VERTEX, propellerDiscFragment, {}, '', { transparent: true, depthWrite: false, noShadow: true, refl: false, renderOrder: 5 });
};

/** Рисует самолёт в месте { x, y, height, yaw, bank, pitch } или ничего, если места нет. */
export const createPlaneLayer = () => {
  let meshes: EngineMesh[] | null = null;
  return (kit: DrawKit, place: DrawnPlane | null) => {
    if (!meshes && !place) return;
    meshes ??= [createBody(kit), createDisc(kit)];
    const instances = place ? [[[place.x, place.height, -place.y, place.yaw], [SIZE, place.bank, place.pitch, 0]]] : [];
    for (const mesh of meshes) showInstances(mesh, instances);
  };
};
