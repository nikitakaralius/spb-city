/** Снимает раскладку и отбор растений вокруг игрока: node --import ./client/scripts/wgsl-hook.ts game/tools/garden-reference.ts */
import { readFileSync, writeFileSync } from 'node:fs';
import { InstancedBufferAttribute, InstancedBufferGeometry, Vector2, Vector3, Vector4 } from '../../client/node_modules/three/build/three.module.js';
import { createFallingLeaves } from '../../client/src/engine/page/props/greenery/falling-leaves.ts';
import { createPassCulling } from '../../client/src/engine/page/props/greenery/pass-culling.ts';
import { createPlantBuckets } from '../../client/src/engine/page/props/greenery/plant-buckets.ts';
import { createPlantLayout } from '../../client/src/engine/page/props/greenery/plant-layout.ts';
import { createTileImpostors } from '../../client/src/engine/page/props/greenery/tile-impostors.ts';
import { buildPlantGeometry } from '../../client/src/engine/page/props/plants.ts';
import { buildTreeGeometry } from '../../client/src/engine/page/props/trees.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE, tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { createDice, createDigest } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, false);
const dice = createDice(21);
let now = 0;
performance.now = () => now;

const meshes: any[] = [];
const addToScene: any = (geometry: any) => {
  const mesh = { geometry, userData: { on: true } as any };
  meshes.push(mesh);
  return mesh;
};
const setBoundingSphere: any = (geometry: any, x: number, y: number, z: number, radius: number) => {
  geometry.boundingSphere = { center: new Vector3(x, y, z), radius };
  return geometry;
};
const uniform = (value: any) => ({ value });
const treeUniforms: any = { uAn: uniform(new Vector4(0, 0, 0, 1)), uAp: uniform(new Vector3()), uLr: uniform(new Vector3(30, 70, 1500)) };
const originUniform = uniform(new Vector3());
const atlas: any = { textureUniform: { value: {} } };
const species = [...[0, 1, 2, 3, 4, 5].map(buildTreeGeometry), ...[6, 7, 8, 9].map((kind) => ({ g: [buildPlantGeometry(kind), buildPlantGeometry(kind)] }))];
const player: any = { x: 0, y: 0, eyeHeight: 1.7, cameraHeight: 1.7 };
const tiles = new Map<number, any>();
const detailTiles = new Map<number, any>();
const isLawn = (x: number, y: number) => ((Math.floor((x + y * 0.3) / 23) + Math.floor((y - x * 0.2) / 31)) % 3 ? 1 : 0);

/** то же, что в tiles/visibility.ts: тот файл тянет за собой всю игру */
const instancedGeometry: any = (base: any, placements: Float32Array, parameters: Float32Array, count: number) => {
  const geometry = new InstancedBufferGeometry();
  for (const name in base.attributes) geometry.setAttribute(name, base.attributes[name]);
  geometry.setIndex(base.index);
  geometry.setAttribute('iA', new InstancedBufferAttribute(placements, 4));
  geometry.setAttribute('iB', new InstancedBufferAttribute(parameters, 4));
  geometry.instanceCount = count;
  return geometry;
};

const tools = { addToScene, setBoundingSphere, makeInstanced: instancedGeometry };
const addTileTrees = createTileImpostors({ ...tools, treeUniforms, speciesSpheres: uniform([] as Vector2[]), atlasUniform: atlas.textureUniform });
const plantBuckets = createPlantBuckets();
const culling = createPassCulling({ ...tools, player, treeUniforms, originUniform, species, buckets: plantBuckets.buckets });
const layout = createPlantLayout({
  player, tiles, detailTiles, getCity: () => city, tileSize: TILE_SIZE, isLawn, treeUniforms, originUniform, atlas, plantBuckets, culling,
} as any);

let version = 0;
const addTile = (x: number, y: number, count: number) => {
  const tileIndex = tileIndexAt(x, y);
  const originX = CITY_MIN_X + (tileIndex % TILE_COLUMNS) * TILE_SIZE;
  const originY = CITY_MIN_Y + Math.floor(tileIndex / TILE_COLUMNS) * TILE_SIZE;
  const tile = { tileIndex, originX, originY, isReady: false, meshes: [] };
  const trees = new Float32Array(Array.from({ length: count }, () => [dice.between(0, 500), dice.between(-500, 0), dice.between(0, 20), dice.unit()]).flat());
  tiles.set(tileIndex, tile);
  addTileTrees(tile as any, { trees });
  return tile;
};
const addDetail = (tile: any) => {
  const vases = new Float32Array(Array.from({ length: 12 }, () => [dice.between(0, 500), dice.between(-500, 0), dice.between(0.5, 1), 0.4, dice.unit()]).flat());
  detailTiles.set(tile.tileIndex, { grassMask: {}, vases });
};

/** четыре случайные плоскости возле глаза; shift: чуть сдвинуть прежние */
const planes = [0, 1, 2].map(() => new Float64Array(24));
const turnPlanes = (pass: number, isNudge: boolean) => {
  for (let at = 0; at < 24; at += 4) {
    if (isNudge) {
      for (let i = 0; i < 4; i++) planes[pass][at + i] += dice.between(-0.004, 0.004);
      continue;
    }
    const [x, y, z] = [dice.between(-1, 1), dice.between(-0.3, 0.3), dice.between(-1, 1)];
    const size = Math.sqrt(x * x + y * y + z * z);
    const [a, b, c] = [x / size, y / size, z / size];
    planes[pass].set([a, b, c, -(a * player.x + b * player.cameraHeight - c * player.y) + dice.between(0, 60)], at);
  }
};

const notes: string[] = [];
const counts: number[] = [];
const step = (quality: number) => {
  layout.update(quality, version);
  const digest = createDigest();
  digest.numbers([...treeUniforms.uAn.value.toArray(), ...treeUniforms.uAp.value.toArray(), ...treeUniforms.uLr.value.toArray(), ...originUniform.value.toArray()]);
  let shown = 0;
  for (const mesh of meshes) {
    const { geometry, userData } = mesh;
    const { center, radius } = geometry.boundingSphere;
    const range = geometry.drawRange;
    digest.numbers([userData.on ? 1 : 0, center.x, center.y, center.z, radius, range.start, range.count == Infinity ? -1 : range.count, userData.lastShadowCascade]);
    if (!userData.on || userData.lod) continue;
    for (const [pass, [kind, cascade]] of ([['m', 0], ['d', 0], ['d', 1]] as [string, number][]).entries()) {
      const isDrawn = userData.cut(kind, cascade, planes[pass]);
      digest.number(isDrawn ? 1 : 0);
      if (!isDrawn) continue;
      const count = geometry.instanceCount;
      shown += count;
      digest.number(count);
      for (const name of ['iA', 'iB']) digest.numbers(geometry.attributes[name].array.subarray(0, count * 4));
    }
  }
  counts.push(shown);
  notes.push(digest.hex);
};

const first = [[1100, 700], [600, 700], [1100, 200]].map(([x, y]) => addTile(x, y, 900));
addTile(5000, 5000, 0);
Object.assign(player, { x: 1010, y: 480 });
[0, 1, 2].forEach((pass) => turnPlanes(pass, false));
step(1);
first.forEach((tile) => (tile.isReady = true));
version++;
step(1);
first.forEach(addDetail);
for (let i = 0; i < 60; i++) {
  now += i % 7 == 3 ? 400 : 90;
  player.x += dice.between(-1.5, 2);
  player.y += dice.between(-1.5, 2.5);
  player.eyeHeight = player.cameraHeight = i > 45 ? i * 3 : 1.7;
  if (i == 20) { player.x -= 300; player.y += 150; }
  if (i == 25) { const extra = addTile(600, 200, 2500); extra.isReady = true; addDetail(extra); version++; }
  if (i == 30) { tiles.delete(first[1].tileIndex); version++; }
  [0, 1, 2].forEach((pass) => turnPlanes(pass, (i + pass) % 4 != 0));
  step(i < 35 ? 1 : i < 42 ? 2 : 0);
}
Object.assign(player, { x: 30, y: -7000, eyeHeight: 600, cameraHeight: 600 });
step(2);

meshes.length = 0;
const leaves = createFallingLeaves(tools as any) as any;
const result = { steps: notes, counts, leaves: createDigest().numbers(leaves.geometry.attributes.iA.array).hex };
writeFileSync(new URL('../crates/world/tests/garden.json', import.meta.url), `${JSON.stringify(result)}\n`);
console.log(JSON.stringify(result.counts), notes.length);
