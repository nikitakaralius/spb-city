import { Frustum, Matrix4, Vector4 } from 'three';
import type { BufferGeometry, Camera, GeometryGroup, Material, Mesh, Object3D } from 'three';

export interface Item {
  object: Mesh;
  geometry: BufferGeometry;
  material: Material;
  group: GeometryGroup | null;
  groupOrder: number;
  renderOrder: number;
  z: number;
  id: number;
}

export type OpaqueSort = (a: Item, b: Item) => number;

const byOrderThenNear: OpaqueSort = (a, b) =>
  a.groupOrder - b.groupOrder || a.renderOrder - b.renderOrder || a.material.id - b.material.id || a.z - b.z || a.id - b.id;

const byOrderThenFar: OpaqueSort = (a, b) => a.groupOrder - b.groupOrder || a.renderOrder - b.renderOrder || b.z - a.z || a.id - b.id;

const frustum = new Frustum();
const toScreen = new Matrix4();
const center = new Vector4();

/** Что из сцены видит камера и в каком порядке это рисовать: непрозрачное, затем прозрачное. */
export const collectItems = (scene: Object3D, camera: Camera, isSorted: boolean, opaqueSort: OpaqueSort | null) => {
  const opaque: Item[] = [];
  const transparent: Item[] = [];
  toScreen.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  frustum.setFromProjectionMatrix(toScreen);

  const add = (object: Mesh, material: Material, group: GeometryGroup | null, groupOrder: number, z: number) => {
    if (!material?.visible) return;
    const item = { object, geometry: object.geometry, material, group, groupOrder, renderOrder: object.renderOrder, z, id: object.id };
    (material.transparent ? transparent : opaque).push(item);
  };

  const visit = (object: Object3D, order: number) => {
    if (!object.visible) return;
    let groupOrder = order;
    if (object.layers.test(camera.layers)) {
      const mesh = object as Mesh & { isGroup?: boolean; isPoints?: boolean };
      if (mesh.isGroup) groupOrder = object.renderOrder;
      else if ((mesh.isMesh || mesh.isPoints) && (!mesh.frustumCulled || frustum.intersectsObject(mesh))) {
        let z = 0;
        if (isSorted) {
          if (!mesh.geometry.boundingSphere) mesh.geometry.computeBoundingSphere();
          const { x, y, z: depth } = mesh.geometry.boundingSphere!.center;
          z = center.set(x, y, depth, 1).applyMatrix4(mesh.matrixWorld).applyMatrix4(toScreen).z;
        }
        if (Array.isArray(mesh.material)) {
          for (const group of mesh.geometry.groups) add(mesh, mesh.material[group.materialIndex!], group, groupOrder, z);
        } else {
          add(mesh, mesh.material, null, groupOrder, z);
        }
      }
    }
    for (const child of object.children) visit(child, groupOrder);
  };
  visit(scene, 0);

  if (isSorted) {
    opaque.sort(opaqueSort ?? byOrderThenNear);
    transparent.sort(byOrderThenFar);
  }
  return opaque.concat(transparent);
};
