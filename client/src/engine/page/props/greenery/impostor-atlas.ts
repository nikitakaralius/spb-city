import {
  Camera,
  Color,
  LinearFilter,
  LinearMipmapLinearFilter,
  LinearSRGBColorSpace,
  Matrix4,
  Mesh,
  Scene,
  Vector3,
  WebGLRenderTarget,
} from 'three';
import treeFragment from '../shaders/tree.frag.glsl';
import treeVertex from '../shaders/tree.vert.glsl';
import type { GreeneryParts, PlantSpecies, TreeUniforms } from '../greenery.ts';
import type { Uniform } from '../../render/shared-uniforms.ts';
import type { BufferGeometry, Texture } from 'three';
import type { Renderer } from '../../gpu/renderer.ts';

/** матрица съёмки дерева с одной из пяти сторон */
const setFrameMatrix = (matrix: Matrix4, viewIndex: number, sphereCenter: number, sphereRadius: number) => {
  const elevation = ([8, 8, 40, 40, 80][viewIndex] * Math.PI) / 180;
  const azimuth = viewIndex % 2 && viewIndex < 4 ? 1.7 : 0;
  const viewDirection = new Vector3(Math.sin(azimuth) * Math.cos(elevation), Math.sin(elevation), Math.cos(azimuth) * Math.cos(elevation));
  const rightAxis = new Vector3(0, 1, 0).cross(viewDirection).normalize();
  const upAxis = viewDirection.clone().cross(rightAxis);
  const frameScale = 0.98 / sphereRadius;
  matrix.set(
    rightAxis.x * frameScale,
    rightAxis.y * frameScale,
    rightAxis.z * frameScale,
    -rightAxis.y * frameScale * sphereCenter,
    upAxis.x * frameScale,
    upAxis.y * frameScale,
    upAxis.z * frameScale,
    -upAxis.y * frameScale * sphereCenter,
    -viewDirection.x * frameScale * 0.5,
    -viewDirection.y * frameScale * 0.5,
    -viewDirection.z * frameScale * 0.5,
    viewDirection.y * frameScale * 0.5 * sphereCenter,
    0,
    0,
    0,
    1,
  );
};

/** Атлас и какая зима на нём: -1 ещё не снят. */
export interface ImpostorAtlas {
  target: WebGLRenderTarget | null;
  textureUniform: Uniform<Texture | null>;
  bakedWinter: number;
  bake: () => boolean;
}

interface AtlasParts {
  makeMaterial: GreeneryParts['createMaterial'];
  makeInstanced: GreeneryParts['inst'];
  renderer: Renderer;
  globalUniforms: GreeneryParts['sharedUniforms'];
  treeUniforms: TreeUniforms;
  species: PlantSpecies[];
  isSmallScreen: boolean;
}

/** атлас плоских деревьев для дали: снимает каждую породу с пяти сторон */
export function createImpostorAtlas({ makeMaterial, makeInstanced, renderer, globalUniforms, treeUniforms, species, isSmallScreen }: AtlasParts) {
  const atlas: ImpostorAtlas = {
    target: null,
    textureUniform: {
      value: null,
    },
    bakedWinter: -1,
    bake,
  };
  const bakeMatrix = {
    value: new Matrix4(),
  };
  const bakeMaterial = makeMaterial(
    treeVertex,
    treeFragment,
    {
      ...treeUniforms,
      uBk: bakeMatrix,
    },
    {
      defines: `#define BAKE
`,
    },
  );
  const bakeScene = new Scene();
  const bakeCamera = new Camera();
  bakeScene.matrixWorldAutoUpdate = false;
  const addBakeMesh = (geometry: BufferGeometry, speciesIndex: number) => {
    const bakeMesh = new Mesh(makeInstanced(geometry, new Float32Array(4), new Float32Array([10, 0, speciesIndex, 0.31]), 1), bakeMaterial);
    bakeMesh.frustumCulled = false;
    bakeScene.add(bakeMesh);
    return bakeMesh;
  };
  const bakeMeshes = species.slice(0, 6).map((model, index) => addBakeMesh(model.g[0], index));
  /** возвращает true, если атлас снят заново */
  function bake() {
    if (!bakeMaterial.userData.ok.isReady || !treeUniforms.uTa.value) {
      return false;
    }
    const frameSize = isSmallScreen ? 128 : 256;
    if (atlas.target) {
      atlas.target.dispose();
    }
    const atlasTarget = (atlas.target = new WebGLRenderTarget(frameSize * 8, frameSize * 4, {
      samples: 4,
      generateMipmaps: true,
      minFilter: LinearMipmapLinearFilter,
      magFilter: LinearFilter,
      anisotropy: 2,
    }));
    atlas.textureUniform.value = atlasTarget.texture;
    const previousTarget = renderer.getRenderTarget();
    const clearColor = new Color();
    renderer.getClearColor(clearColor);
    const clearAlpha = renderer.getClearAlpha();
    renderer.setRenderTarget(atlasTarget);
    renderer.setClearColor(new Color().setRGB(0, 0, 0, LinearSRGBColorSpace), 0);
    atlasTarget.viewport.set(0, 0, frameSize * 8, frameSize * 4);
    renderer.setRenderTarget(atlasTarget);
    renderer.clear();
    const previousLodRange = treeUniforms.uLr.value.x;
    treeUniforms.uLr.value.x = 1000000;
    for (let kind = 0; kind < 6; kind++) {
      const [sphereCenter, sphereRadius] = species[kind].boundingSphere!;
      for (let viewIndex = 0; viewIndex < 5; viewIndex++) {
        const frame = kind * 5 + viewIndex;
        setFrameMatrix(bakeMatrix.value, viewIndex, sphereCenter, sphereRadius);
        bakeMeshes.forEach((mesh, meshIndex) => (mesh.visible = meshIndex == kind));
        atlasTarget.viewport.set((frame % 8) * frameSize, (frame >> 3) * frameSize, frameSize, frameSize);
        renderer.setRenderTarget(atlasTarget);
        renderer.render(bakeScene, bakeCamera);
      }
    }
    treeUniforms.uLr.value.x = previousLodRange;
    renderer.setRenderTarget(previousTarget);
    renderer.setClearColor(clearColor, clearAlpha);
    atlas.bakedWinter = globalUniforms.uWinter.value > 0.5 ? 1 : 0;
    return true;
  }
  return atlas;
}
