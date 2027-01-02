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
  const occlusion = createHorizonOcclusion(decodeCity(pack, true));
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
