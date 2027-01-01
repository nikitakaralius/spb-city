import { metroFragment, metroVertexHighp } from '../metro-shaders.ts';
import { threeClasses } from '../metro-station.ts';
import type { Mesh } from 'three';
import type { UniformMap } from '../../render/three-internals.ts';
import type { StationMeshBuilder } from '../metro-station/station-mesh-builder.ts';
import type { MetroMesh, MetroStage, PlacementUniforms } from './stage.ts';

export type MetroMaterials = ReturnType<typeof createMetroMaterials>;

const buildGeometry = (builder: StationMeshBuilder) => {
  const geometry = new threeClasses.BufferGeometry();
  for (const [attributeName, numbers, itemSize] of [
    ['aP', builder.positions, 4],
    ['aN', builder.normals, 3],
    ['aK', builder.colors, 4],
    ['aT', builder.uvs, 2],
  ] as [string, number[], number][]) {
    geometry.setAttribute(attributeName, new threeClasses.BufferAttribute(new Float32Array(numbers), itemSize));
  }
  geometry.setIndex(builder.indices);
  return geometry;
};

export const createMaterial = (vertexShader: string, fragmentShader: string, uniforms: UniformMap) =>
  new threeClasses.RawShaderMaterial({
    glslVersion: threeClasses.GLSL3,
    vertexShader,
    fragmentShader,
    side: threeClasses.DoubleSide,
    uniforms,
  });

/** меши метро: зал, поезда, вывески */
export const createMetroMaterials = (stage: MetroStage) => {
  const addMesh = (builder: StationMeshBuilder, extraUniforms: PlacementUniforms) => {
    const meshUniforms = {
      ...stage.uniforms,
      ...extraUniforms,
    };
    const mesh = new threeClasses.Mesh(
      buildGeometry(builder),
      createMaterial(metroVertexHighp, metroFragment, meshUniforms),
    ) as Mesh as MetroMesh;
    mesh.un = meshUniforms;
    mesh.frustumCulled = false;
    stage.scene.add(mesh);
    return mesh;
  };

  const removeMesh = (mesh: MetroMesh) => {
    stage.scene.remove(mesh);
    mesh.geometry.dispose();
    for (const oldMaterial of [mesh.material].flat()) {
      oldMaterial.dispose();
    }
  };

  return { addMesh, removeMesh };
};
