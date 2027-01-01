import { Vector2, Vector3, Vector4 } from 'three';
import { createFallingLeaves } from './greenery/falling-leaves.ts';
import { createImpostorAtlas } from './greenery/impostor-atlas.ts';
import { createPassCulling } from './greenery/pass-culling.ts';
import { createPlantBuckets } from './greenery/plant-buckets.ts';
import { createPlantLayout } from './greenery/plant-layout.ts';
import { createTileImpostors } from './greenery/tile-impostors.ts';
import { buildPlantGeometry } from './plants.ts';
import { buildTreeGeometry, makePixelTexture } from './trees.ts';
import type { City } from '../../shared/city/decode.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { Vec2 } from '../../shared/math/vec3.ts';
import type { Player } from '../player/placement.ts';
import type { EngineMesh } from '../render/draw-batching.ts';
import type { CreateMaterial } from '../render/materials.ts';
import type { addMesh, withBoundingSphere } from '../render/mesh-registry.ts';
import type { SharedUniforms, Uniform } from '../render/shared-uniforms.ts';
import type { DetailTile, Tile } from '../tiles/tile-assembly/kit.ts';
import type { instancedGeometry } from '../tiles/visibility.ts';
import type { BufferGeometry, Texture } from 'three';
import type { Renderer } from '../gpu/renderer.ts';

export interface GreeneryParts {
  add: typeof addMesh;
  createMaterial: CreateMaterial;
  sphere: typeof withBoundingSphere;
  inst: typeof instancedGeometry;
  renderer: Renderer;
  sharedUniforms: SharedUniforms;
  player: Player;
  tiles: Map<number, Tile>;
  /** маленький экран: атлас вдвое мельче */
  small: boolean;
  isMultisampled: () => Flag | null;
  detailTiles: Map<number, DetailTile>;
  city: () => City;
  tileSize: number;
  lawn: (x: number, y: number) => Flag;
}

/** Вид растения: подробная и упрощённая модель; у деревьев середина и радиус кроны. */
export interface PlantSpecies {
  g: BufferGeometry[];
  boundingSphere?: number[];
}

/** Общие uniform деревьев: центр подробной раскладки, прошлый центр, атлас листвы, дальности. */
export interface TreeUniforms {
  [name: string]: Uniform<unknown>;
  uShm: Uniform<number>;
  uAn: Uniform<Vector4>;
  uAp: Uniform<Vector3>;
  uTa: Uniform<Texture | null>;
  uLr: Uniform<Vector3>;
  uMs: Uniform<number>;
}

/** деревья и кусты: запекает атлас, отсекает, рисует уровни, листопад */
export function createGreenery({
  add: addToScene,
  createMaterial: makeMaterial,
  sphere: setBoundingSphere,
  inst: makeInstanced,
  renderer,
  sharedUniforms: globalUniforms,
  player,
  tiles,
  small: isSmallScreen,
  isMultisampled,
  detailTiles,
  city: getCity,
  tileSize,
  lawn: isLawn,
}: GreeneryParts) {
  const uniform = <Value>(initial: Value): Uniform<Value> => ({
    value: initial,
  });
  const treeUniforms: TreeUniforms = {
    uShm: uniform(1),
    uAn: uniform(new Vector4(0, 0, 0, 1)),
    uAp: uniform(new Vector3()),
    uTa: uniform(null),
    uLr: uniform(new Vector3(30, 70, 1500)),
    uMs: uniform(0),
  };
  const species: PlantSpecies[] = [];
  const speciesSpheres = uniform([] as Vector2[]);
  const originUniform = uniform(new Vector3());
  for (let treeKind = 0; treeKind < 6; treeKind++) {
    const treeModel = buildTreeGeometry(treeKind);
    species.push(treeModel);
    speciesSpheres.value.push(new Vector2(...(treeModel.boundingSphere as Vec2)));
  }
  for (let plantKind = 6; plantKind < 10; plantKind++) {
    const plantGeometry = buildPlantGeometry(plantKind);
    species.push({
      g: [plantGeometry, plantGeometry],
    });
  }
  const atlas = createImpostorAtlas({ makeMaterial, makeInstanced, renderer, globalUniforms, treeUniforms, species, isSmallScreen });
  const addTileTrees = createTileImpostors({
    addToScene,
    setBoundingSphere,
    makeInstanced,
    treeUniforms,
    speciesSpheres,
    atlasUniform: atlas.textureUniform,
  });
  const plantBuckets = createPlantBuckets();
  const { buckets } = plantBuckets;
  const culling = createPassCulling({
    addToScene,
    setBoundingSphere,
    makeInstanced,
    player,
    treeUniforms,
    originUniform,
    species,
    buckets,
  });
  const layout = createPlantLayout({
    player,
    tiles,
    detailTiles,
    getCity,
    tileSize,
    isLawn,
    treeUniforms,
    originUniform,
    atlas,
    plantBuckets,
    culling,
  });
  const bakeImpostors = () => {
    if (atlas.bake()) {
      layout.lastStamp = -1;
    }
  };
  let leavesMesh: EngineMesh | null = null;
  function updateGreenery(quality: number, tilesStamp: number, isNearGround: boolean) {
    if (!leavesMesh && globalUniforms.uAut.value > 0.02) {
      leavesMesh = createFallingLeaves({ addToScene, setBoundingSphere, makeInstanced });
    }
    if (leavesMesh) {
      leavesMesh.userData.on = isNearGround && globalUniforms.uAut.value > 0.35;
    }
    treeUniforms.uMs.value = isMultisampled() ? 1 : 0;
    treeUniforms.uShm.value = Math.min(1, globalUniforms.uShm.value);
    if ((globalUniforms.uWinter.value > 0.5 ? 1 : 0) != atlas.bakedWinter) {
      bakeImpostors();
    }
    layout.update(quality, tilesStamp);
  }
  return {
    tile: addTileTrees,
    update: updateGreenery,
    species,
    buckets,
    treeUniforms,
    warm() {
      if (atlas.bakedWinter < 0) {
        bakeImpostors();
      }
    },
    setTreeTexture: (atlasPixels: Uint8Array<ArrayBuffer>) => {
      treeUniforms.uTa.value?.dispose?.();
      treeUniforms.uTa.value = makePixelTexture(atlasPixels);
    },
    get impostorAtlas() {
      return atlas.target;
    },
  };
}
