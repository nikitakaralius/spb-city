/** Снимает отпечатки воды, брызг и травы: node --import ./client/scripts/wgsl-hook.ts game/tools/water-reference.ts */
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import * as THREE from '../../client/node_modules/three/build/three.module.js';
import { fountainJets } from '../../client/src/engine/page/city/fountains.ts';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import { buildGrassTuft, createGrassField } from '../../client/src/engine/page/props/grass.ts';
import { clipState } from '../../client/src/engine/page/render/reflection.ts';
import { sharedUniforms, startSharedUniforms } from '../../client/src/engine/page/render/shared-uniforms.ts';
import { timeOfDayPresets } from '../../client/src/engine/page/render/time-of-day.ts';
import liteWaterFragment from '../../client/src/engine/page/shaders/lite/lite-water.frag.wgsl';
import { createWaterEffects } from '../../client/src/engine/page/water/surface-effects.ts';
import { buildSeaGeometry } from '../../client/src/engine/page/water/surface-effects/sea-geometry.ts';
import { lampGlintFragment, waterFragment, waterVertex } from '../../client/src/engine/page/water/shaders.ts';
import { createWaterSpray } from '../../client/src/engine/page/water/spray.ts';
import { buildSeaMap, sea } from '../../client/src/engine/page/water/waves.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { extraJets, getFountains } from '../../client/src/engine/shared/city/fountains.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { SUMMER_GARDEN_FOUNTAINS } from '../../client/src/engine/shared/places/summer-garden.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { createRecorder } from './lib/frames.ts';

const client = new URL('../../client/', import.meta.url);
const city = decodeCity(new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client))))), true);
const prints: Record<string, string> = {};
type Digest = ReturnType<typeof createDigest>;

let random = createRandom(7);
// номера объектов three в счёт не идут: в Rust их нет
Math.random = () => (new Error().stack!.includes('generateUUID') ? 0 : random());

const noteGeometry = (digest: Digest, geometry: THREE.BufferGeometry) => {
  for (const attribute of Object.values(geometry.attributes)) digest.numbers(attribute.array);
  digest.numbers(geometry.index?.array ?? []);
};

/** Только то, что дойдёт до видеокарты: нарисованные углы и их вершины. */
const usedPart = ({ index, attributes, drawRange }: THREE.BufferGeometry) => {
  const corners = index!.array.slice(0, Math.min(drawRange.count, index!.count));
  const last = corners.reduce((most, corner) => Math.max(most, corner), -1) + 1;
  return [...Object.values(attributes).flatMap(({ array, itemSize }) => [...array.slice(0, last * itemSize)]), ...corners];
};

const boxesOf = (tile: number) => {
  const dice = createDice(tile);
  const [x, y] = [CITY_MIN_X + ((tile % TILE_COLUMNS) + dice.unit()) * TILE_SIZE, CITY_MIN_Y + (Math.floor(tile / TILE_COLUMNS) + dice.unit()) * TILE_SIZE];
  const angle = dice.between(0, 6);
  return [[x, y, Math.cos(angle), Math.sin(angle), dice.between(1, 12), dice.between(1, 12), dice.below(3) ? 0 : 1]];
};

const wallsOf = (tile: number) => {
  const dice = createDice(tile + 5);
  return Array.from({ length: 400 }, () => {
    const [x, y] = [CITY_MIN_X + ((tile % TILE_COLUMNS) + dice.unit()) * TILE_SIZE, CITY_MIN_Y + (Math.floor(tile / TILE_COLUMNS) + dice.unit()) * TILE_SIZE];
    return [x, y, x + dice.between(-20, 20), y + dice.between(-20, 20)];
  });
};

const hills = (x: number, y: number, step: number) => Math.sin(x / step) + Math.cos(y / step);

type Step = { frames: number; at?: [number, number]; level?: number; eye?: number; winter?: number; time?: string; boat?: number; detail?: number; low?: boolean; mirror?: boolean };

/** Вода целиком: картинки, сетки и значения каждого кадра. */
const play = (name: string, seed: number, isMobile: boolean, steps: Step[]) => {
  startSharedUniforms();
  random = createRandom(seed);
  const [maskWidth, maskHeight] = [TILE_COLUMNS * 20, TILE_ROWS * 20];
  const mask = Uint8Array.from({ length: maskWidth * maskHeight }, (_, at) => (hills(at % maskWidth, Math.floor(at / maskWidth), 40) > 0.4 ? 255 : 0));
  (sea as any).flowMap = buildSeaMap(mask, maskWidth, maskHeight, city.waterLines);
  const dice = createDice(seed);
  const player = { x: 600, y: 1000, yaw: 0, boatYaw: 0, eyeHeight: 2 };
  const values: Record<string, { value: unknown }> = {};
  const recorder = createRecorder(values);
  const late = (vertexShader: string, fragmentShader: string, uniforms: any) => ({ id: 0, vertexShader, fragmentShader, uniforms, userData: { ok: { isReady: true } } });
  const pass = (material: any, target: any) => {
    if (!recorder.materials.includes(material)) material.id = recorder.materials.push(material);
    recorder.pass(material, target);
  };
  const draws: number[] = [];
  const drawn = (row: number[]) => draws.push(row.length, ...row);
  let [finish, target]: [() => void, any] = [() => {}, null];
  const renderer = {
    compileAsync: () => ({ then: (callback: () => void) => (finish = callback) }),
    setRenderTarget: (next: any) => (target = next),
    setClearColor: () => {},
    clear: () => drawn([recorder.numberOf(target.texture), target.width, target.height, ...(target.scissorTest ? target.scissor.toArray() : [])]),
    render: (scene: THREE.Scene) => drawn(usedPart((scene.children[0] as THREE.Mesh).geometry)),
  };
  let blurred: THREE.Texture | undefined;
  const piers = Array.from({ length: 900 }, () => {
    const angle = dice.between(0, 6);
    return [dice.between(-3000, 3000), dice.between(-3000, 3000), Math.cos(angle), Math.sin(angle), dice.between(1, 30), dice.between(1, 30)];
  });
  const shared = sharedUniforms as any;
  const effects = createWaterEffects({
    isMobile, useObliqueClip: isMobile, rate: () => 9, renderer, sharedUniforms: shared, city,
    makeUniform: (value: unknown) => ({ value }),
    createColorTarget: (width: number, height: number, options = {}) => {
      const made = new THREE.WebGLRenderTarget(width, height, options);
      // в Rust картинка меняет размер на месте, а не создаётся заново
      if (width < 1024) blurred = made.texture = blurred ?? made.texture;
      return made;
    },
    createScreenMaterial: (fragment: string, uniforms: any) => late('', fragment, uniforms), pass, player,
    wet: Object.assign(() => false, { all: piers }), isWaterBlocked: Object.assign(() => false, { list: boxesOf }),
    water: (x: number, y: number) => hills(x, y, 300) > 1,
  } as any);
  Object.assign(values, effects.uniforms);
  const scene = new THREE.Scene();
  const sprayMaterials: any[] = [];
  const debris: any[] = [];
  const spray = createWaterSpray({
    fountains: [...SUMMER_GARDEN_FOUNTAINS.map(([x, y, r]) => ({ x, y, r, g: 1 })), ...getFountains()],
    jets: fountainJets, extraJets, scene, player, sharedUniforms: shared, waterEffects: effects, segs: wallsOf, tileOf: tileIndexAt,
    createMaterial: (vertex: string, fragment: string, uniforms: any) => {
      sprayMaterials.push(uniforms);
      return new THREE.RawShaderMaterial({ uniforms });
    },
    addDynamicInstances: (geometry: THREE.BufferGeometry, capacity: number) => {
      geometry.setAttribute('iA', new THREE.BufferAttribute(new Float32Array(capacity * 4), 4));
      geometry.setAttribute('iB', new THREE.BufferAttribute(new Float32Array(capacity * 4).fill(1), 4));
      const mesh = { geometry, userData: { on: true, originUniform: { value: new THREE.Vector3() } } };
      debris.push(mesh);
      return mesh;
    },
    proto: buildPropGeometry, isInsideBuilding: (x: number, y: number) => hills(x, y, 9) > 1.2, isNavigable: (x: number, y: number) => hills(x, y, 25) < 1.1,
  } as any);
  const shapes = createDigest();
  for (const child of scene.children as THREE.Mesh[]) noteGeometry(shapes, child.geometry);
  for (const mesh of debris) noteGeometry(shapes, mesh.geometry);
  prints[`${name}Shapes`] = shapes.hex;

  const seaMesh = { geometry: effects.geometry } as any;
  const digest = createDigest();
  const camera = new THREE.Vector3();
  let [count, time, level, winter, boat, detail, isLow, hasMirror] = [0, 1, -2.2, 0, 0, 2, false, false];
  let sky = (timeOfDayPresets as any).day;
  const ships = Array.from({ length: 20 }, (_, i) => ({ x: dice.between(450, 750), y: dice.between(850, 1150), heading: dice.between(-3, 3), speed: dice.between(0, 9), length: dice.between(6, 60), i }));
  for (const step of steps) {
    if (step.at) [player.x, player.y] = step.at;
    ({ level = level, eye: player.eyeHeight = player.eyeHeight, winter = winter, boat = boat, detail = detail, low: isLow = isLow, mirror: hasMirror = hasMirror } = step);
    if (step.time) sky = (timeOfDayPresets as any)[step.time];
    for (let i = 0; i < step.frames; i++) {
      if (count === 3) finish();
      const dt = dice.between(0.004, 0.05);
      time += dt;
      sea.time = time;
      sea.floodAmount = Math.max(0, Math.min(1, (level + 1.5) / 2.5));
      sea.waveStrength = (1 - winter * 0.95) * (1 + sea.floodAmount * 2.2);
      shared.uTime.value = time;
      shared.uWinter.value = winter;
      player.yaw += dice.between(-0.2, 0.22);
      player.boatYaw += dice.between(-0.1, 0.1);
      player.x += Math.sin(player.boatYaw) * boat * dt;
      player.y += Math.cos(player.boatYaw) * boat * dt;
      camera.set(player.x, level + player.eyeHeight + 0.5, -player.y);
      if (boat) effects.ship(player, player.x, player.y, player.boatYaw, 1.25, 7, boat);
      for (const ship of ships) {
        ship.x += Math.sin(ship.heading) * ship.speed * dt;
        ship.y += Math.cos(ship.heading) * ship.speed * dt;
        if (count % 900 < 400 || ship.i % 2) effects.ship(ship, ship.x, ship.y, ship.heading, ship.length / 8, ship.length, ship.speed);
      }
      spray.step(dt, level, boat ? 'boat' : 'walk', boat);
      effects.frame(seaMesh, detail, 60 + (i % 9), 900, +isLow as never);
      if (hasMirror) {
        if (effects.isReady && i % 2) effects.mirror(mirrors[i % 50 < 25 ? 0 : 1], ...((i % 50 < 25 ? [1601, 901] : [800, 450]) as [number, number]));
      } else if (effects.isReady) {
        effects.pano(camera, level, (_: string, { fov }: any) => {
          const { uVP, uIVP, uCam, uClip, uFast } = shared;
          drawn([...uVP.value.elements, ...uIVP.value.elements, ...uCam.value.toArray(), uClip.value, uFast.value, fov, clipState.on]);
        }, count, 900, sky);
      }
      spray.show();

      const frame = createDigest();
      recorder.frame(frame, `${count}`);
      recorder.note(frame, 'draws', draws);
      draws.length = 0;
      for (const uniforms of sprayMaterials) recorder.note(frame, 'spray', Object.keys(uniforms).sort().flatMap((key) => uniforms[key].value.toArray()));
      for (const child of scene.children as THREE.Mesh[]) recorder.note(frame, 'child', [+child.visible, child.renderOrder, child.geometry.drawRange.start, child.geometry.drawRange.count]);
      for (const { geometry, userData } of debris) {
        recorder.note(frame, 'debris', [+userData.on, ...(userData.on ? [geometry.instanceCount, ...userData.originUniform.value.toArray(), ...geometry.attributes.iA.array.slice(0, geometry.instanceCount * 4)] : [])]);
      }
      recorder.note(frame, 'shared', [shared.uCam.value.x, shared.uClip.value, seaMesh.geometry.attributes.position.count, effects.pierWakes.length]);
      if (count % 25 === 0) {
        for (const at of [0, 1]) for (const { array } of Object.values((scene.children[at] as THREE.Mesh).geometry.attributes)) recorder.note(frame, 'points', array);
      }
      digest.text(frame.hex);
      count++;
    }
  }
  prints[name] = digest.hex;
  prints[`${name}Frames`] = `${count}`;
};

const mirrors = [[800, 450], [400, 225]].map(([width, height]) => new THREE.WebGLRenderTarget(width, height));

const roads = () => {
  const dice = createDice(4);
  return Array.from({ length: 120 }, () => {
    let [x, y] = [dice.between(-700, 700), dice.between(-700, 700)];
    const points = Float32Array.from(Array.from({ length: 6 }, () => [(x += dice.between(-60, 60)), (y += dice.between(-60, 60))]).flat());
    return { points, w: dice.between(2, 12), z: dice.below(5) ? undefined : [0, 2, 0, 0, 0, 0] };
  });
};

const playGrass = () => {
  const dice = createDice(9);
  const player = { x: 0, y: 0 };
  const tileAt = (tile: number) => ({ tileIndex: tile, originX: CITY_MIN_X + (tile % TILE_COLUMNS) * TILE_SIZE, originY: CITY_MIN_Y + Math.floor(tile / TILE_COLUMNS) * TILE_SIZE });
  const grassMask = Uint8Array.from({ length: 131072 }, (_, at) => (hills(at % 128, Math.floor(at / 128), 30) > -0.3 ? 255 : at % 251));
  const detailTiles = new Map<number, any>();
  const list = roads();
  const field = createGrassField({ detailTiles, tileOf: tileIndexAt, tileSize: TILE_SIZE, roadsNear: () => list, player } as any);
  const capacity = 14400;
  const attributes = { iA: new THREE.BufferAttribute(new Float32Array(capacity * 4), 4), iB: new THREE.BufferAttribute(new Float32Array(capacity * 4), 4) };
  const mesh = { geometry: { attributes, instanceCount: 0 }, userData: { originUniform: { value: new THREE.Vector3() }, mainMaterial: { uniforms: { uR: { value: 20 } } } } } as any;
  const digest = createDigest();
  let grid = 9;
  for (let frame = 0; frame < 6000; frame++) {
    if (frame % 700 === 0) grid = [9, 12, 5][(frame / 700) % 3];
    if (frame % 1500 === 1499) [player.x, player.y] = [dice.between(-4500, 4500), dice.between(-4500, 4500)];
    player.x += dice.between(-0.1, 0.5);
    player.y += dice.between(-0.3, 0.2);
    if (frame % 200 === 20) {
      detailTiles.clear();
      for (const [right, up] of [[0, 0], [25, 0], [-25, 0], [0, 25], [0, -25], [25, 25], [-25, -25], [25, -25], [-25, 25]]) {
        const tile = tileIndexAt(player.x + right, player.y + up);
        detailTiles.set(tile, { ...tileAt(tile), grassMask: tile % 7 ? grassMask : undefined });
      }
    }
    const isAlive = field.update(mesh, grid);
    digest.numbers([+isAlive, mesh.geometry.instanceCount, mesh.userData.mainMaterial.uniforms.uR.value, ...mesh.userData.originUniform.value.toArray()]);
    if (frame % 20 === 0) digest.numbers(attributes.iA.array).numbers(attributes.iB.array);
  }
  prints.grass = digest.hex;
  const tuft = createDigest();
  noteGeometry(tuft, buildPropGeometry((shape) => buildGrassTuft(shape, false)));
  prints.grassTuft = tuft.hex;
};

const plays: Record<string, () => void> = {
  sheets: () => {
    for (const segments of [52, 72, 128, 220]) {
      const digest = createDigest();
      noteGeometry(digest, buildSeaGeometry(segments));
      prints[`sheets${segments}`] = digest.hex;
    }
    for (const [name, text] of Object.entries({ Vertex: waterVertex, Fragment: waterFragment, Glint: lampGlintFragment, Lite: liteWaterFragment })) prints[`sheets${name}`] = createDigest().text(text).hex;
  },
  desktop: () => play('desktop', 21, false, [
    { frames: 200 }, { frames: 300, boat: 12 }, { frames: 200, boat: 3, mirror: true }, { frames: 300, boat: 0, mirror: false, at: [1050, 790], time: 'dusk' },
    { frames: 500, level: 1, at: [400, -300] }, { frames: 200, level: -0.9, eye: 40 }, { frames: 100, eye: 250, level: -2.2, detail: 0 }, { frames: 60, eye: 1000, at: [3000, 0] },
    { frames: 200, eye: 2, winter: 1, at: [407, -9744], low: true }, { frames: 600, winter: 0, at: [2000, 2000], low: false, detail: 1 },
  ]),
  mobile: () => play('mobile', 22, true, [{ frames: 300, boat: 8 }, { frames: 200, eye: 50, boat: 0 }, { frames: 300, eye: 2, level: 1.2, at: [700, 300], time: 'night' }]),
  grass: playGrass,
};

// волны копят время в самом модуле, поэтому каждый показ идёт в своём процессе
const only = process.argv[2];
if (only) {
  plays[only]();
  writeFileSync(1, JSON.stringify(prints));
  process.exit();
}
for (const name of Object.keys(plays)) {
  const args = ['--import', './client/scripts/wgsl-hook.ts', import.meta.filename, name];
  Object.assign(prints, JSON.parse(execFileSync(process.execPath, args, { cwd: new URL('../..', import.meta.url), encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] })));
}
writeFileSync(new URL('../crates/render/tests/water.json', import.meta.url), `${JSON.stringify({ prints }, null, 2)}\n`);
console.log(prints);
