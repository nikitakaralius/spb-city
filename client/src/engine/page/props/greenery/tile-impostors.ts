import { BufferAttribute, BufferGeometry, Vector3 } from 'three';
import { pickTreeSpecies } from '../trees.ts';
import treeImpostorFragment from '../shaders/tree-impostor.frag.wgsl';
import treeImpostorVertex from '../shaders/tree-impostor.vert.wgsl';
import type { Uniform } from '../../render/shared-uniforms.ts';
import type { Tile } from '../../tiles/tile-assembly/kit.ts';
import type { TreeUniforms } from '../greenery.ts';
import type { MeshTools } from './falling-leaves.ts';
import type { Texture, Vector2 } from 'three';

interface ImpostorParts extends MeshTools {
  treeUniforms: TreeUniforms;
  speciesSpheres: Uniform<Vector2[]>;
  atlasUniform: Uniform<Texture | null>;
}

/** плоские деревья плитки, видные издали */
export function createTileImpostors({ addToScene, setBoundingSphere, makeInstanced, treeUniforms, speciesSpheres, atlasUniform }: ImpostorParts) {
  const impostorQuad = new BufferGeometry();
  impostorQuad.setAttribute('position', new BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3));
  impostorQuad.setIndex([0, 1, 2, 0, 2, 3]);
  function addTileTrees(tile: Tile, tileData: { trees: Float32Array }) {
    const treeCount = tileData.trees.length / 4;
    if (!treeCount) {
      return;
    }
    const treeA = (tile.treePlacements = new Float32Array(treeCount * 4));
    const treeB = (tile.treeParameters = new Float32Array(treeCount * 4));
    for (let i = 0; i < treeCount; i++) {
      const offset = i * 4;
      const x = tileData.trees[offset];
      const z = tileData.trees[offset + 1];
      const greenType = tileData.trees[offset + 2];
      const seed = tileData.trees[offset + 3];
      treeA[offset] = x;
      treeA[offset + 1] = 0.02;
      treeA[offset + 2] = z;
      treeA[offset + 3] = ((seed * 61.7) % 1) * 6.283;
      treeB[offset] = greenType;
      treeB[offset + 2] = pickTreeSpecies(greenType, seed, tile.originX + x, tile.originY - z);
      treeB[offset + 3] = seed;
    }
    const impostorMesh = addToScene(
      setBoundingSphere(
        makeInstanced(impostorQuad, treeA.slice(), treeB.slice(), treeCount, 1),
        tile.originX + 250,
        8,
        -tile.originY - 250,
        380,
      ),
      treeImpostorVertex,
      treeImpostorFragment,
      {
        uO: {
          value: new Vector3(tile.originX, 0, -tile.originY),
        },
        uTi: atlasUniform,
        uLr: treeUniforms.uLr,
        uShm: treeUniforms.uShm,
        uAn: treeUniforms.uAn,
        uAp: treeUniforms.uAp,
        uSp: speciesSpheres,
        uMs: treeUniforms.uMs,
      },
      '',
      {
        alphaToCoverage: true,
      },
    );
    impostorMesh.userData.lastShadowCascade = 2;
    impostorMesh.userData.lod = 1;
    impostorMesh.userData.on = false;
    impostorMesh.userData.cut = (passName: string) => passName != 'r' || impostorMesh.userData.z < 1800;
    tile.meshes.push(impostorMesh);
    tile.impostorMesh = impostorMesh;
  }
  return addTileTrees;
}
