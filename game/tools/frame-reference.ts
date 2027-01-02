/** Снимает отпечатки основы кадра: node --import ./client/scripts/wgsl-hook.ts game/tools/frame-reference.ts. Кладёт в crates/render/tests/frame.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import * as THREE from '../../client/node_modules/three/build/three.module.js';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { createHorizonOcclusion } from '../../client/src/engine/page/render/occlusion.ts';
import { createOcclusionProbe } from '../../client/src/engine/page/render/occlusion-queries.ts';
import { createParticles } from '../../client/src/engine/page/render/particles.ts';
import { applyObliqueClipPlane, clipState } from '../../client/src/engine/page/render/reflection.ts';
import { sharedUniforms, startSharedUniforms } from '../../client/src/engine/page/render/shared-uniforms.ts';
import { areBoundsVisible, isBoxVisible, isSphereVisible, readFrustumPlanes } from '../../client/src/engine/page/render/draw-pass/view-frustum.ts';
import { cullBlocks } from '../../client/src/engine/page/render/draw-pass/tile-blocks.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { game, load } from './lib/game-stubs.ts';

const prints: Record<string, string | number> = {};
const globals = globalThis as any;
Object.assign(globals, {
  self: globals,
  location: { search: '' },
  localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
  devicePixelRatio: 2,
  matchMedia: () => ({ matches: globals.isPhone }),
});

// дома закрывают вид
{
  const client = new URL('../../client/', import.meta.url);
  const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
  globals.city = decodeCity(pack, true);
  const occlusion = createHorizonOcclusion(globals.city);
  const [lines, answers, dice] = [createDigest(), createDigest(), createDice(11)];
  let hiddenCount = 0;
  for (let start = 0; start < 14; start++) {
    let [x, y, z] = [dice.between(-2500, 2500), dice.between(-2500, 2500), dice.between(1, 50)];
    for (let step = 0; step < 6; step++) {
      occlusion.eye(x, y, z, dice.below(20) > 0);
      for (const ring of [...occlusion.far, ...occlusion.near]) lines.numbers(ring);
      for (let box = 0; box < 150; box++) {
        const [left, low] = [x + dice.between(-600, 600), y + dice.between(-600, 600)];
        const isHidden = occlusion.isBoxHidden(left, low, left + dice.between(0, 60), low + dice.between(0, 60), dice.between(0, 30));
        answers.number(+isHidden);
        hiddenCount += +isHidden;
      }
      [x, y, z] = [x + dice.between(-2, 2), y + dice.between(-2, 2), z + dice.between(-0.2, 0.2)];
    }
  }
  Object.assign(prints, { horizons: lines.hex, hidden: answers.hex, hiddenCount });
}

// частицы
{
  const dice = createDice(12);
  let uniforms: any;
  let floor = 0;
  const scene = new THREE.Scene();
  const particles = createParticles({
    scene,
    createMaterial: ((_vertex: string, _fragment: string, own: any) => ((uniforms = own), new THREE.Material())) as never,
    floorY: () => floor,
  } as never);
  // three.js тратит случайные числа на имена, поэтому подмена после создания
  const random = Math.random;
  Math.random = dice.unit;
  const choice = createDice(13);
  const print = createDigest();
  const { geometry } = scene.children[0] as THREE.Points;
  const near = () => choice.between(-20, 20);
  for (let frame = 0; frame < 500; frame++) {
    const kind = choice.below(12);
    if (kind === 0) particles.splash(near(), choice.between(-1, 3), near(), choice.between(0, 3));
    if (kind === 1) {
      const [count, x, y, z, vx, vy, vz] = [choice.below(40), near(), near(), near(), near(), near(), near()];
      const [spread, size, life, gravity] = [choice.between(0, 5), choice.between(0, 1), choice.between(0, 2), choice.between(-1, 10)];
      particles.emit(count, x, y, z, vx, vy, vz, spread, size, life, gravity, choice.unit(), choice.unit(), choice.unit(), choice.unit());
    }
    floor = choice.between(-3, -1);
    particles.step(choice.between(0.005, 0.05), 1080, choice.between(40, 80));
    print.numbers([particles.count, uniforms.uPH.value]);
    for (const name of ['aX', 'aK']) print.numbers((geometry.attributes[name].array as Float32Array).subarray(0, particles.count * 4));
  }
  Math.random = random;
  prints.particles = print.hex;
}

// видно ли воду и пора ли рисовать отражение
{
  const dice = createDice(14);
  const print = createDigest();
  let answer: boolean | null = null;
  let asked = 0;
  const probe = createOcclusionProbe({ begin: () => ({}), end: () => asked++, read: () => answer } as never);
  const eye = new THREE.Vector3();
  let [yaw, pitch] = [0, 0];
  for (let frame = 0; frame < 4000; frame++) {
    answer = [null, null, true, false][dice.below(4)];
    if (dice.below(200) === 0) probe.drop();
    probe.maxSkippedFrames = 1 + dice.below(3);
    const reach = dice.below(40) ? 0.3 : 9;
    eye.set(eye.x + dice.between(-reach, reach), eye.y + dice.between(-reach, reach), eye.z + dice.between(-reach, reach));
    yaw += dice.between(-0.01, 0.01);
    pitch += dice.between(-0.01, 0.01);
    const [fov, isUrgent, isShown] = [55 + +(dice.below(30) === 0), dice.below(20) === 0, dice.below(4) > 0];
    probe.step();
    print.number(+!!probe.isVisible);
    if (isShown && probe.isVisible) print.number(+!!probe.need(eye, yaw, pitch, fov, isUrgent));
    print.number(+probe.old(eye));
    probe.begin();
    probe.end();
  }
  prints.probe = print.hex;
}

// плоскости обзора, косое отсечение водой, блоки плиток
startSharedUniforms({ setUniforms() {} } as never);
{
  const dice = createDice(15);
  const [print, cut] = [createDigest(), createDigest()];
  const sphere = new THREE.Sphere();
  for (let round = 0; round < 400; round++) {
    const camera = new THREE.PerspectiveCamera(dice.between(30, 90), dice.between(0.5, 2.2), dice.between(0.12, 8), 14000);
    camera.rotation.order = 'YXZ';
    camera.position.set(dice.between(-3000, 3000), dice.between(-20, 60), dice.between(-3000, 3000));
    camera.rotation.set(dice.between(-1.4, 1.4), dice.between(-7, 7), dice.between(-0.3, 0.3));
    camera.updateMatrixWorld();
    camera.updateProjectionMatrix();
    const toScreen = sharedUniforms.uVP.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    clipState.on = 0;
    applyObliqueClipPlane(toScreen, camera, -2.2);
    cut.number(clipState.on).numbers(toScreen.elements);
    readFrustumPlanes();
    const around = () => dice.between(-300, 300);
    for (let item = 0; item < 30; item++) {
      const [x, y, z] = [camera.position.x + around(), around() / 8, camera.position.z + around()];
      const [width, height] = [dice.between(0, 80), dice.between(0, 60)];
      sphere.set(new THREE.Vector3(x, y, z), width);
      print.numbers([+isSphereVisible(sphere), +areBoundsVisible([x, x + width, y, y + height, z, z + width]), +isBoxVisible([x, y, z, height], width)]);
    }
    const info = {
      center: [camera.position.x + around(), -camera.position.z + around()],
      top: dice.between(5, 60),
      blockDetails: Array.from({ length: 16 }, () => dice.below(3)),
      blockStarts: [0],
      groupPool: Array.from({ length: 32 }, () => ({ start: 0, count: 0, materialIndex: 0 })),
    };
    for (let at = 1; at < 34; at++) info.blockStarts.push(info.blockStarts[at - 1] + dice.below(3) * 30);
    const geometry = { groups: [] as { start: number; count: number }[] };
    cullBlocks(info as never, geometry as never);
    print.numbers(geometry.groups.flatMap(({ start, count }) => [start, count]));
  }
  Object.assign(prints, { sight: print.hex, waterCut: cut.hex });
}

// тени: кто, когда и какой камерой их рисует
const shadowRuns = { phone: [1, 0], phoneGentle: [1, 0], light: [0, 0], middle: [0, 1], high: [0, 2], plainPhone: [1, 1], plainLight: [0, 0], plainHigh: [0, 2] };
for (const [name, [isMobile, level]] of Object.entries(shadowRuns)) {
  const log = createDigest();
  const dice = createDice(16);
  const ids = new Map<unknown, number>();
  const idOf = (depth: unknown) => ids.get(depth) ?? (ids.set(depth, ids.size), ids.size - 1);
  const pool = Array.from({ length: 300 }, () => ({
    geometry: { index: null, attributes: { position: { count: 3 * (100 + dice.below(3000)) } }, drawRange: { count: Infinity } },
    userData: {} as any,
  }));
  const counts = { draws: 0 };
  let target: any;
  const landmark = { level: 0, shown: 0, mesh: { userData: {} } };
  let cascades: any[] = [];
  const draw = (_pass: string, _camera: unknown, cascade: number) => {
    const active = cascades.find((each) => each.on);
    const list = pool.slice(0, [80, 200, 300][cascade]);
    active?.cut(list);
    counts.draws++;
    const filter = cascades.reduce((sum, each) => sum + each.casterFilter, 0);
    log.numbers([3, idOf(target.depthTexture), cascade, filter, landmark.shown]).numbers(copy.sharedUniforms.uVP.value.elements);
    log.numbers(list.map((item) => pool.indexOf(item)));
  };
  const player = { x: 0, y: 0, yaw: 0, eyeHeight: 2 };
  const [updateScheduler, renderFrameState, waterProbe] = [{ now: false, frameDivisor: 1 }, { framesSinceReset: 0 }, { isVisible: false, drew: false }];
  const qualityLevelState = { economyLevel: 0 };
  const isPlain = name.startsWith('plain');
  Object.assign(game, {
    isMobile: !!isMobile,
    renderer: {
      setClearColor() {}, initRenderTarget() {}, forgetColor() {},
      setRenderTarget: (next: unknown) => (target = next),
      clear: () => log.numbers([1, idOf(target.depthTexture)]),
      copyTextureToTexture: (from: unknown, to: unknown) => log.numbers([2, idOf(from), idOf(to)]),
    },
    quality: { shadowMapSize: 1024, mid: name === 'phoneGentle', go: true },
    gs: { shadow: 2, gi: 1 },
    qualityLevel: level, qualityLevelState, updateScheduler, renderFrameState, waterProbe, player,
    isLightDesktop: () => name.endsWith('ight'),
    tiles: { size: 0 }, detailTiles: { size: 0 },
    drawPass: draw,
    landmarkEntries: [landmark],
    setLandmarkLevel: (entry: typeof landmark, chosen: number) => ((entry.shown = chosen), true),
  });
  const maps = await load('page/render/shadow-maps.ts', `shadows-${name}`, [
    'page/render/shadow-cascades/create-shadow-cascades.ts', 'page/render/shadow-cascades/create-streaming-shadow-cascades.ts', 'page/render/shared-uniforms.ts',
  ]);
  const copy = await load('page/render/shared-uniforms.ts', `shadows-${name}`);
  copy.startSharedUniforms({ setUniforms() {} });
  maps.startShadowMaps();
  maps.startShadowCascades();
  maps.plainShadowMode.isEnabled = +isPlain;
  cascades = [maps.mobileShadowCascades, maps.streamingShadowCascades];
  let sun = [0.5, 0.6, 0.4];
  const [tiles, detailTiles] = [game.tiles as any, game.detailTiles as any];
  for (let frame = 0; frame < 900; frame++) {
    renderFrameState.framesSinceReset = dice.below(300) ? renderFrameState.framesSinceReset + 1 : 1;
    const reach = dice.below(80) ? 1.5 : 400;
    player.x += dice.between(-reach, reach);
    player.y += dice.between(-reach, reach);
    player.yaw += dice.between(-0.1, 0.1);
    if (!dice.below(150)) player.eyeHeight = dice.between(1, 200);
    if (!dice.below(40)) detailTiles.size++;
    if (!dice.below(120)) tiles.size++;
    const turn = dice.below(60) ? (dice.below(25) ? 0 : 0.0001) : 0.3;
    sun = sun.map((part) => part + dice.between(-turn, turn));
    sun[1] = Math.max(sun[1], 0.1);
    const length = Math.sqrt(sun[0] * sun[0] + sun[1] * sun[1] + sun[2] * sun[2]);
    sun = sun.map((part) => part / length);
    copy.sharedUniforms.uSun.value.set(...sun);
    updateScheduler.frameDivisor = 1 + dice.below(3);
    updateScheduler.now = !dice.below(8);
    waterProbe.isVisible = !!dice.below(2);
    waterProbe.drew = !!dice.below(2);
    qualityLevelState.economyLevel = dice.below(70) ? 0 : 2;
    maps.drawShadows();
    for (const cascade of [0, 1, 2]) {
      log.number(idOf(copy.sharedUniforms[`uS${cascade}`].value)).numbers(copy.sharedUniforms[`uM${cascade}`].value.elements);
    }
  }
  prints[`shadows.${name}`] = log.hex;
  prints[`shadows.${name}.draws`] = counts.draws;
}

// отбор сеток для проходов
for (const [name, [isMobile, level, isIntegrated, economy]] of Object.entries({ weakPhone: [1, 0, 0, 2], phone: [1, 1, 0, 0], light: [0, 0, 1, 0], tired: [0, 1, 1, 1], high: [0, 2, 0, 0] })) {
  const [dice, log] = [createDice(19), createDigest()];
  const isWeak = name === 'weakPhone';
  const chance = (one: number) => dice.below(one) === 0;
  const material = (id: number) => ({ id, ok_: { r: 1 }, userData: { ok: { r: 1, isReady: true }, shaderKey: '' } });
  const depths = Array.from({ length: 6 }, (_, id) => material(id));
  const roles = Array.from({ length: 5 }, (_, id) => material(100 + id));
  const mains = Array.from({ length: 4 }, (_, kind) => ({ ...material(100), userData: { ok: { r: 1, isReady: true }, shaderKey: `${kind}|` } }));
  const player = { x: 300, y: -200, eyeHeight: 2, cameraHeight: 2 };
  const makeMesh = () => {
    const kind = dice.below(4);
    const info: any = { mainMaterial: mains[kind], on: !chance(10), up: chance(20) ? 0 : 1 };
    const geometry: any = { drawRange: { start: 0, count: Infinity }, groups: [], morphAttributes: {} };
    if (chance(3)) [info.isInstanced, geometry.instanceCount, info.hasInstanceData] = [true, dice.below(3), chance(2)];
    info.depthMaterial = chance(5) ? null : depths[dice.below(6)];
    [info.sky, info.isHidden, info.lod] = [+chance(40), chance(20), +chance(10)];
    info.lastShadowCascade = [undefined, undefined, -1, 0, 1, 2][dice.below(6)];
    [info.refl, info.z, info.skipsFarReflection] = [!chance(5), dice.between(0, 1500), chance(4)];
    info.reflectionDistance = chance(2) ? dice.between(0, 1500) : Infinity;
    info.sortRank = dice.below(4) * 1e8 + dice.below(20) * 1e6;
    const [x, y, z] = [player.x + dice.between(-500, 500), dice.between(0, 40), -player.y + dice.between(-500, 500)];
    const radius = dice.between(0.1, 60);
    geometry.boundingSphere = new THREE.Sphere(new THREE.Vector3(x, y, z), radius);
    if (chance(2)) info.bounds = [x - radius, x + radius, y - 3, y + 3, z - radius, z + radius];
    if (chance(2)) {
      [info.drawEnd, info.midRangeStart, info.farRangeStart] = [dice.below(6) * 30, dice.below(3) * 30, dice.below(5) * 30];
      if (chance(2)) info.compactRange = [0, dice.below(4) * 30];
    }
    info.isMaterialSwapped = chance(4);
    if (chance(5)) {
      info.center = [x, -z];
      info.top = dice.between(5, 60);
      info.blockDetails = Array.from({ length: 16 }, () => dice.below(3));
      info.blockStarts = [0];
      for (let at = 1; at < 34; at++) info.blockStarts.push(info.blockStarts[at - 1] + dice.below(3) * 30);
      info.groupPool = Array.from({ length: 32 }, () => ({ start: 0, count: 0, materialIndex: 0 }));
    }
    if (chance(8)) info.isMergedBatch = 1;
    info.liteMaterial = chance(3) ? null : roles[1];
    if (chance(2)) info.farMaterial = roles[2];
    if (chance(3)) info.alternateMaterial = chance(4) ? info.liteMaterial : roles[3];
    if (chance(4)) info.weakMaterial = roles[4];
    info.isGround = chance(4);
    info.uO = new THREE.Vector3(x, y, z);
    return { userData: info, geometry, matrixWorld: new THREE.Matrix4(), material: null as any };
  };
  const pool = Array.from({ length: 150 }, makeMesh);
  const makeTile = (tileIndex: number) => {
    const [originX, originY, half] = [player.x + dice.between(-1500, 1000), player.y + dice.between(-1500, 1000), dice.between(5, 40)];
    const meshes = Array.from({ length: 10 }, makeMesh);
    pool.push(...meshes);
    return { tileIndex, originX, originY, top: dice.between(0, 40), isReady: !chance(8), cullBox: chance(10) ? undefined : [originX + 250, half, -(originY + 250), half], meshes, w: meshes[0], isOccluded: false };
  };
  const tiles = new Map(Array.from({ length: 24 }, (_, at) => [at, makeTile(at)]));
  const detailTiles = new Map([0, 3, 6, 9, 100].map((at) => [at, makeTile(at)]));
  const camera = new THREE.PerspectiveCamera(60, 1.6, 0.12, 14000);
  camera.rotation.order = 'YXZ';
  const scene = { children: [] as any[] };
  const counts = { drawn: 0 };
  const quality = { weak: isWeak, shadowMapSize: 1024 };
  Object.assign(game, {
    isMobile: !!isMobile, renderHeight: 1200, isAppleDesktop: false, qualityLevel: level, qualityLevelState: { economyLevel: economy }, isIntegratedGpu: !!isIntegrated,
    isLightDesktop: () => !isMobile && level < 2 && (!!isIntegrated || economy > 0), quality, gs: {}, updateScheduler: {}, leanMode: { on: isWeak },
    activeMaterialOf: (info: any) => (info.weakMaterial && isWeak ? info.weakMaterial : info.mainMaterial),
    createMaterial: () => material(999), isCarShaderReady: () => true, tileStreamingState: { city: globals.city },
    meshes: pool.slice(0, 150), tiles, detailTiles, player, camera, scene, landmarkEntries: [], setLandmarkLevel: () => true,
    renderFrameState: { waterMesh: pool[3] }, waterProbe: { off: 0 },
    shaderIdOf: (text: string) => (text.includes('aO: vec4f') ? 0 : text.includes('aE: vec4f') ? 1 : text.includes('aB: vec3f') ? 2 : -1),
    renderer: {
      render: (drawn: typeof scene) => {
        log.number(drawn.children.length);
        counts.drawn += drawn.children.length;
        for (const mesh of drawn.children) {
          const at = pool.indexOf(mesh);
          if (at < 0) {
            log.numbers([-1, pool.findIndex((each) => each.userData.prepassMesh === mesh)]);
            continue;
          }
          const chosen = Array.isArray(mesh.material) ? mesh.material[0] : mesh.material;
          const { drawRange, groups } = mesh.geometry;
          log.numbers([at, chosen.id, +Array.isArray(mesh.material), drawRange.start, drawRange.count, ...groups.flatMap((group: any) => [group.start, group.count])]);
        }
      },
    },
  });
  const copy = `select-${name}`;
  const draw = await load('page/render/draw-pass.ts', copy, [
    ...['mesh-selection', 'view-frustum', 'tile-blocks', 'bounds', 'depth-prepass'].map((file) => `page/render/draw-pass/${file}.ts`),
    ...['occlusion', 'reflection', 'shared-uniforms', 'shadow-maps', 'shadow-cascades/create-shadow-cascades', 'shadow-cascades/create-streaming-shadow-cascades'].map((file) => `page/render/${file}.ts`),
  ]);
  const shared = await load('page/render/shared-uniforms.ts', copy);
  const maps = await load('page/render/shadow-maps.ts', copy);
  shared.startSharedUniforms({ setUniforms() {} });
  maps.startShadowMaps();
  maps.startShadowCascades();
  draw.startDrawPass();
  for (let round = 0; round < 300; round++) {
    player.eyeHeight = player.cameraHeight = chance(3) ? dice.between(20, 80) : dice.between(1, 6);
    camera.position.set(player.x + dice.between(-30, 30), player.cameraHeight, -player.y + dice.between(-30, 30));
    camera.rotation.set(dice.between(-0.6, 0.3), dice.between(-4, 4), 0);
    camera.updateMatrixWorld();
    camera.updateProjectionMatrix();
    shared.sharedUniforms.uVP.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    draw.farShaderDistances.g = chance(2) ? 60 : -1;
    const [pass, cascade] = [['m', 'r', 'd'][dice.below(3)], dice.below(3)];
    maps.streamingShadowCascades.casterFilter = dice.below(3);
    draw.drawPass(pass, camera, cascade);
  }
  prints[`select.${name}`] = log.hex;
  prints[`select.${name}.drawn`] = counts.drawn;
}

// камера и угол обзора
{
  const MODES = ['intro', 'walk', 'fly', 'boat', 'car', 'tram', 'top', 'roof', 'metro', 'plane', 'glide'];
  const [dice, print] = [createDice(17), createDigest()];
  const [player, placementState, carState] = [{} as any, { playerMode: 'intro', pendingJump: false }, {} as any];
  const [glider, rideState, currentSky] = [{} as any, { camera: new THREE.Vector3(), distance: 0 }, { night: 0 }];
  const frameState = { framesSinceReset: 0, shouldSnapFov: 1 };
  const makeCamera = () => {
    const camera = new THREE.PerspectiveCamera(55, 1, 0.12, 14000);
    camera.rotation.order = 'YXZ';
    return camera;
  };
  const camera = makeCamera();
  Object.assign(game, {
    hooks: { player: { view: (...angles: number[]) => angles.slice(0, 3), camera() {} } },
    gs: { fov: 1.1 }, currentSky, player, placementState, carState, rideState,
    currentGlider: () => glider, placeGlideCamera() {}, playerCar: { aimCamera: () => [0, 0] },
    renderFrameState: frameState, camera, reflectionCamera: makeCamera(), renderWidth: 1600, renderHeight: 900,
  });
  for (const isPortrait of [false, true]) {
    if (isPortrait) Object.assign(game, { renderWidth: 700 });
    const name = `camera-${isPortrait}`;
    const pose = await load('page/render/render-frame/camera-pose.ts', name, ['page/render/shared-uniforms.ts']);
    const limit = await load('page/render/render-frame/near-limit.ts', name);
    const copy = await load('page/render/shared-uniforms.ts', name);
    copy.startSharedUniforms({ setUniforms() {} });
    camera.aspect = (game.renderWidth as number) / 900;
    frameState.shouldSnapFov = 1;
    for (let frame = 0; frame < 600; frame++) {
      frameState.framesSinceReset = frame;
      if (!dice.below(20)) placementState.playerMode = MODES[dice.below(11)];
      placementState.pendingJump = !dice.below(6);
      const angle = () => dice.between(-1, 1);
      Object.assign(player, { x: angle() * 3000, y: angle() * 3000, yaw: angle() * 7, pitch: angle(), roll: angle() * 0.1, pitchOffset: angle() * 0.1 });
      Object.assign(player, { shake: dice.below(3) ? 0 : dice.between(0.01, 1), boatYaw: dice.below(2) ? angle() : undefined });
      Object.assign(carState, { x: angle() * 3000, y: angle() * 3000, a: angle() * 7, speed: angle() * 60 });
      Object.assign(glider, { speed: angle() * 30, sink: dice.between(0, 30) });
      const height = dice.between(1, 300);
      rideState.camera.set(player.x, height, -player.y);
      rideState.distance = dice.between(0, 60);
      currentSky.night = dice.unit();
      if (!dice.below(50)) frameState.shouldSnapFov = 1;
      print.number(limit.nearestLimit());
      pose.stepFov(dice.between(0, 0.05));
      const result = pose.aimCamera(0, height);
      print.numbers([camera.fov, result.pitch, result.yaw, result.roll, ...result.position.toArray()]);
      print.numbers(camera.matrixWorld.elements).numbers(camera.projectionMatrix.elements).numbers(copy.sharedUniforms.uCar.value.toArray());
    }
  }
  prints.camera = print.hex;
}

// настройки графики, уровень качества, устройство и размер картинки
{
  const GPUS = [
    'ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)', 'ANGLE (Apple, ANGLE Metal Renderer: Apple M2 Pro, Unspecified Version)', 'Apple GPU',
    'ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00003EA0) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)',
    'ANGLE (AMD, AMD Radeon(TM) Graphics (0x00001638) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'Mali-G78', 'ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)', 'Apple M2',
  ];
  const print = createDigest();
  const dice = createDice(18);
  for (const isPhone of [false, true]) {
    for (const hasFullEffects of [false, true]) {
      for (const weak of [false, true]) {
        const name = `quality-${isPhone}-${hasFullEffects}-${weak}`;
        const quality = { lv: 0, weak, mid: false, pixelBudgetScale: weak ? 0.6 : 1, shadowMapSize: 1024 };
        const gpu = { gpuName: '', setOpaqueSort() {}, setSize() {} };
        globals.isPhone = isPhone;
        Object.assign(game, {
          cityGraphics: !hasFullEffects, quality, startCrashCare: () => true, createRenderer: () => gpu, queryElement: () => null, urlParams: new URLSearchParams('q=1'),
          camera: {}, reflectionCamera: {}, postPipeline: { size() {}, reflectionTarget: { texture: null } }, createUpdateScheduler: () => ({}), race: {},
          tileAssemblyState: {}, isWallShaderFull: true, wallDefines: '', wallDefinesForQuality: () => '', shadowMaps: [], updateShadowTexel() {}, renderFrameState: {},
          movingCars: [], walkers: [], hooks: {}, isWeakAndLow: () => weak && !level.qualityLevel,
        });
        const also = ['page/render/renderer.ts', 'page/ui/graphics-settings.ts', 'page/render/shared-uniforms.ts', 'page/boot/frame-governor.ts', 'page/boot/frame-governor/quality-steps.ts'];
        const level = await load('page/boot/quality-level.ts', name, also);
        const screen = await load('page/render/renderer.ts', name);
        const settings = await load('page/ui/graphics-settings.ts', name);
        (await load('page/render/shared-uniforms.ts', name)).startSharedUniforms({ setUniforms() {} });
        for (const gpuName of GPUS) {
          gpu.gpuName = gpuName;
          screen.startRenderer(null);
          level.detectGpu();
          print.text(level.gpuModel).numbers([+screen.isSoftwareRendering, +screen.isAppleDesktop, +level.isIntegratedGpu]);
        }
        level.startQuality();
        const defs = settings.graphicsSettingDefs as [string, string, (string | number)[], number[], string][];
        for (const [key, label, options, presets, group] of defs) {
          print.text(key).text(label).text(group).text(options.join()).numbers(presets).number(settings.heavySettingThresholds[key] ?? -1);
        }
        for (let round = 0; round < 400; round++) {
          const action = dice.below(12);
          const [key, , options] = defs[dice.below(30)];
          if (action === 0) level.applyQuality(dice.below(4));
          if (action === 1) settings.resetSetting(key, level.requestedQuality);
          if (action === 2 && !dice.below(5)) settings.resetAllSettings(level.requestedQuality);
          if (action === 3) settings.resetQualitySettings(level.requestedQuality);
          if (action > 3) {
            const value = typeof options[0] === 'string' ? dice.below(5) : dice.between((options[0] as number) - 0.1, (options[1] as number) + 0.1);
            print.number(+settings.setSetting(key, value, level.requestedQuality));
          }
          globals.innerWidth = 300 + dice.below(4000);
          globals.innerHeight = 300 + dice.below(2400);
          screen.resizeRender();
          print.numbers(defs.map(([each]) => settings.gs[each])).numbers(defs.map(([each]) => +settings.isUserChanged(each)));
          print.numbers([level.qualityLevel, level.qualityLevelState.economyLevel, level.qualityLevelState.resolutionScale, +level.isLightDesktop()]);
          print.numbers([screen.renderWidth, screen.renderHeight]);
        }
      }
    }
  }
  prints.quality = print.hex;
}

writeFileSync(new URL('../crates/render/tests/frame.json', import.meta.url), JSON.stringify(prints, null, 2) + '\n');
console.log(prints);
