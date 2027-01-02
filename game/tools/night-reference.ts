/**
 * Снимает отпечатки ночного света: огни всего города, ближние фонари, вывески, башни, карта света, новогодние гирлянды.
 * Кладёт в crates/render/tests/night.json.
 * Запуск из корня копии: node --import ./client/scripts/wgsl-hook.ts game/tools/night-reference.ts
 */
import '../../client/scripts/battlefields/browser.ts';
import { readFileSync, writeFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import { BufferAttribute, BufferGeometry, Matrix4, Object3D, Vector4 } from '../../client/node_modules/three/build/three.module.js';
import { createDice, createDigest } from './lib/digest.ts';

const source = '../../client/src/engine';
const { decodeCity } = await import(`${source}/shared/city/decode.ts`);
const { hash01 } = await import(`${source}/shared/city/grid.ts`);
const { vectorLength } = await import(`${source}/shared/math/vector-length.ts`);
const { clamp } = await import(`${source}/shared/math/scalar.ts`);
const { mastWarningLights } = await import(`${source}/shared/landmarks/southern-details.ts`);
const { buildNightLightData } = await import(`${source}/page/render/night-lights/build-night-light-data.ts`);
const lights = `${source}/page/render/night-lights/create-night-lights`;
const { createNearLamps } = await import(`${lights}/near-lamps.ts`);
const { createWallSigns } = await import(`${lights}/wall-signs.ts`);
const { createTowerLights } = await import(`${lights}/tower-lights.ts`);
const { createSearchlights } = await import(`${lights}/searchlights.ts`);
const { quayLampPoints } = await import(`${source}/page/render/night-lights.ts`);
const newYear = `${source}/page/render/new-year-lights`;
const { createGarlandBuilder } = await import(`${newYear}/garland-builder.ts`);
const { addNevskyGarlands } = await import(`${newYear}/nevsky-garlands.ts`);
const { addSideStreetGarlands } = await import(`${newYear}/side-street-garlands.ts`);
const { addPalaceSquareTent, addLightTunnel } = await import(`${newYear}/palace-square.ts`);
const { addFirTrees } = await import(`${newYear}/fir-trees.ts`);
const { addSculptures } = await import(`${newYear}/sculptures.ts`);
const { createWallProbe } = await import(`${newYear}/wall-distance.ts`);
const { placeTreeBulbs } = await import(`${newYear}/tree-bulbs.ts`);
const { placeTreeGarlands } = await import(`${newYear}/tree-garlands.ts`);
const { isInGarlandZone } = await import(`${newYear}/garland-zones.ts`);
const { buildTreeGeometry } = await import(`${source}/page/props/trees.ts`);

const client = new URL('../../client/', import.meta.url);
const pack = Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client))));
const city = decodeCity(new Uint8Array(pack), false);

/** Вода и стены вместо настоящих: клетки, выбранные наугад, одинаковые у обеих игр. */
const isSpeckled = (cell: number, share: number, salt: number) => (x: number, y: number) =>
  hash01(Math.floor(x / cell) + salt, Math.floor(y / cell)) < share;
const isNearWater = isSpeckled(40, 0.3, 0);
const isInBuilding = isSpeckled(12, 0.25, 5);
const isInSolid = isSpeckled(7, 0.05, 11);

const finish = (job: Generator) => {
  for (;;) {
    const step = job.next();
    if (step.done) return step.value as any;
  }
};
const print = (...lists: ArrayLike<number>[]) => {
  const digest = createDigest();
  for (const list of lists) digest.number(list.length).numbers(list as number[]);
  return digest.hex;
};
const columns = (geometry: any, names: string[], count: number) =>
  names.map((name) => geometry.attributes[name].array.slice(0, count * geometry.attributes[name].itemSize));

const out: Record<string, unknown> = {};
const built = finish(buildNightLightData(city, isNearWater));
out.counts = [built.lampPositions.length / 2, built.waterLampIndices.length, built.carPaths.length / 4];
out.city = [built.lampPositions, built.lampAttributes, built.waterLampIndices, built.carPaths, built.carParams].map((list) => print(list));

const meshes: any[] = [];
const tools = {
  createShader: (vertex: string, fragment: string, uniforms: any) => ({ uniforms }),
  addLightMesh: (mesh: any) => (meshes.push(mesh), mesh),
};
const dice = createDice(71);

const leaves = [0, 1].map(() => new Matrix4().makeRotationY(dice.between(-3, 3)).setPosition(dice.between(-9, 9), dice.between(0, 9), 4));
const leafParts = leaves.map((matrix) => [matrix, ...[0, 1, 2].map(() => [dice.between(-30, 30), dice.between(0, 9), dice.between(-30, 30)])]);
createTowerLights({ tower: [-7000.5, 6400.25, 10], tips: mastWarningLights, leaf: leafParts } as never, tools)();
const tower = meshes.pop().geometry;
out.tips = mastWarningLights;
out.towers = print(...columns(tower, ['aP', 'aL'], tower.attributes.aP.count));

const signScene: any[] = [];
const setSigns = createWallSigns({ createShader: tools.createShader, scene: { add: (mesh: any) => signScene.push(mesh) } } as never);
createSearchlights({ createShader: tools.createShader, scene: { add: (mesh: any) => signScene.push(mesh) } } as never);
out.searchlights = print(signScene[1].geometry.attributes.iP.array);

const nearRange = { value: new Vector4() };
const near = createNearLamps({ ...tools, nearRange } as never);
const [nearPoints, nearBeams] = meshes.splice(0).map((mesh) => mesh.geometry);

/** Сбор карты света целиком из самой игры: её модуль тянет за собой весь движок. */
const text = readFileSync(new URL(`../../client/src/engine/page/render/street-lights.ts`, import.meta.url), 'utf8');
const body = stripTypeScriptTypes(text.slice(text.indexOf('let lampData'), text.indexOf('export const towerLightSpots')), { mode: 'strip' }).replaceAll(
  'export function',
  'function',
);
const names = [
  'streetLightsState', 'currentSky', 'sharedUniforms', 'player', 'tiles', 'detailTiles', 'collisionState', 'groundHeightState', 'hudState',
  'postPipeline', 'renderer', 'vectorLength', 'clamp', 'quayLampPoints', 'BufferGeometry', 'BufferAttribute',
];
const createStreetLights = new Function(...names, `${body}\nreturn { redrawLampMap, updateNearestLamps };`);

const TREES = 5;
const treeField = Array.from({ length: TREES }, (_, species) => buildTreeGeometry(species));
const treePoints = treeField.map((model: any, species: number) => {
  const { positions, attributes } = placeTreeBulbs(species, model);
  return { positions, attributes: new Uint8Array(attributes) };
});
out.branches = treeField.map(({ branches }: any) => (branches ?? []).map(({ points, r }: any) => [r, ...points.flatMap((point: any) => point.toArray())]));
out.treeBulbs = treePoints.map(({ positions, attributes }) => print(new Float32Array(positions), attributes));

const EYES = [[-430, 260], [1800, -700], [-1400, -1190], [300, 50], [-430, 260], [640, -420]];
out.around = EYES.map(([x, y], round) => {
  const player = { x: x + dice.between(-20, 20), y: y + dice.between(-20, 20), yaw: dice.between(-4, 4) };
  const tiles = new Map();
  const detailTiles = new Map();
  for (let i = 0; i < 9; i++) {
    const originX = Math.floor(player.x / 500 - 1 + (i % 3)) * 500;
    const originY = Math.floor(player.y / 500 - 1 + Math.floor(i / 3)) * 500;
    const lamps = Array.from({ length: round === 4 ? 420 : 60 }, () => [
      dice.between(0, 500), dice.between(0, 6), dice.between(-500, 0), dice.between(-3, 3) + 6.28318 * (dice.below(3) ? 0 : 7 + dice.below(12)), dice.below(3),
    ]);
    const trees = Array.from({ length: 200 }, () => [dice.between(0, 500), 0, dice.between(-500, 0), dice.between(-3, 3)]);
    const parameters = trees.map(() => [dice.between(2, 14), 0, dice.below(6), dice.unit()]);
    tiles.set(i, {
      originX, originY, lamps: new Float32Array(lamps.flat()), treePlacements: new Float32Array(trees.flat()), treeParameters: new Float32Array(parameters.flat()),
    });
    const facades = Array.from({ length: 150 }, () => {
      const angle = dice.between(-3, 3);
      const kind = [0, 0, -1, -3, 0.5, 1, 2, 9, 14][dice.below(9)];
      return [originX + dice.between(0, 500), originY + dice.between(0, 500), Math.cos(angle), Math.sin(angle), dice.between(2, 9), dice.between(0.5, 9), kind];
    });
    detailTiles.set(i, { facadeLights: dice.below(6) ? new Float32Array(facades.flat()) : null });
  }
  const outlines = Array.from({ length: 300 }, () => {
    const wall = [player.x + dice.between(-600, 600), player.y + dice.between(-600, 600)];
    return [...wall, wall[0] + dice.between(-30, 30), wall[1] + dice.between(-30, 30)];
  });
  const entries = Array.from({ length: 40 }, () => ({
    description: { x: player.x + dice.between(-600, 600), y: player.y + dice.between(-600, 600), lit: dice.below(4) / 2, clear: true },
  }));
  const treeMeshes = Array.from({ length: TREES }, () => ({
    geometry: { attributes: { iT: new BufferAttribute(new Float32Array(2000), 4), iH: new BufferAttribute(new Float32Array(1000), 2) } } as any,
  }));
  const litTrees = placeTreeGarlands(treeMeshes as never, tiles, player.x, player.y);
  let signs: number[][] = [];
  let lampList: Float32Array = null!;
  const uLs = { value: Array.from({ length: 10 }, () => new Vector4()) };
  const state = {
    isLampMapDirty: true, newYearLampPoints: round % 2 ? litTrees : null, lampMapPoints: { geometry: new BufferGeometry() } as any,
    nightLights: { neon: (list: number[][]) => void (signs = list), near: near.place },
  };
  const angle = dice.between(-3, 3);
  const palaceBridge = {
    bridgeLength: 250,
    fixedSpan: { w: (along: number, across: number) => [player.x - 100 + along * Math.cos(angle) - across * Math.sin(angle), -player.y + along * Math.sin(angle) + across * Math.cos(angle)] },
  };
  const renderer = { setRenderTarget() {}, setClearColor() {}, clear() {}, render() {} };
  const street = createStreetLights(
    state, { night: 1, wet: 1, win: round % 2 }, { uLs, uLampO: { value: new Vector4() } }, player, tiles, detailTiles,
    { landmarkOutlines: outlines }, { palaceBridge: round === 2 ? palaceBridge : null }, { placeScenes: { entries } },
    { lamps: (list: Float32Array, count: number) => void (lampList = list.slice(0, count * 5)) }, renderer, vectorLength, clamp, quayLampPoints,
    BufferGeometry, BufferAttribute,
  );
  street.redrawLampMap();
  street.updateNearestLamps();
  setSigns(signs);
  const { position, w } = state.lampMapPoints.geometry.attributes;
  return {
    counts: [position.count, lampList.length / 5, signs.length, litTrees.length],
    spots: print(position.array),
    sizes: print(w.array),
    lamps: print(lampList),
    wet: print(uLs.value.flatMap((lamp) => lamp.toArray())),
    trees: print(litTrees.flat(), ...treeMeshes.flatMap(({ geometry }) => columns(geometry, ['iT', 'iH'], geometry.instanceCount))),
  };
});

const garland = createGarlandBuilder();
const distanceToWall = createWallProbe({ isInBuilding, isInSolid });
const findFreeSpot = (x: number, y: number, radius: number) => (hash01(x, y) < 0.1 ? null : [x + radius, y - radius / 2]);
finish(addNevskyGarlands({ city, garland, distanceToWall }));
finish(addSideStreetGarlands({ city, garland, distanceToWall }));
addPalaceSquareTent(garland);
addLightTunnel(garland);
finish(addFirTrees({ garland, findFreeSpot } as never));
finish(addSculptures({ garland, findFreeSpot } as never));
const { builder, positions, attributes } = garland;
const indices = builder.indices as any;
const vertices = builder.vertexCount;
out.garlands = {
  counts: [positions.length / 3, vertices, indices.length],
  bulbs: print(new Float32Array(positions), new Uint8Array(attributes)),
  mesh: print(builder.positions.slice(0, vertices * 4), builder.normals.slice(0, vertices * 4), builder.colors.slice(0, vertices * 4)),
  indices: print(indices.a ? indices.a.slice(0, indices.length) : indices),
  solids: print(builder.solids.map((solid: number[]) => Array.from(solid)).flat()),
};
const zoneDice = createDice(5);
out.zones = Array.from({ length: 4000 }, () => (isInGarlandZone(zoneDice.between(-2500, 2700), zoneDice.between(-1000, 700)) ? 1 : 0)).join('');

void Object3D;
writeFileSync(new URL('../crates/render/tests/night.json', import.meta.url), `${JSON.stringify(out, null, 1)}\n`);
console.log(JSON.stringify(out).slice(0, 3000));
