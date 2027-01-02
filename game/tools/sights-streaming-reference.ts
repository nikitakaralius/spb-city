/**
 * Снимает, как старая игра подгружает памятники на одной и той же прогулке: просьбы к строителю, показанные виды, склейку дальних.
 * И что он собирает с карты для строителя, и куда ставит подписи мест.
 * Кладёт в crates/world/tests/sights/streaming.json и surroundings.json.
 * Запуск из корня копии: node --import ./client/scripts/wgsl-hook.ts game/tools/sights-streaming-reference.ts
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { PerspectiveCamera } from '../../client/node_modules/three/build/three.module.js';
import { createDice, createDigest } from './lib/digest.ts';
import { game, load, refresh } from './lib/game-stubs.ts';

const STEP = 50;
const LIMITS = [0, 1, 1, 1, 2, 3];
const FAR_BOXES = [
  [2, [[3000, 3900, -4200, -3100]]],
  [3, [[-5200, -4100, 900, 2000], [-9000, -8000, 0, 100]]],
  [4, [[900, 1500, 1200, 1800]]],
  [5, [[4200, 6000, 2000, 2600]]],
] as [number, number[][]][];

type Dice = ReturnType<typeof createDice>;

/** Сетка с одним или двумя списками вершин. */
const makeMesh = (dice: Dice, lists: number, reach: number) => {
  const vertices = 3 + dice.below(40);
  const counts = [vertices];
  for (let list = 0; list < lists; list++) counts.push(dice.below(9) ? 3 * (1 + dice.below(600)) : 0);
  const buffer = new ArrayBuffer(vertices * 20 + counts.slice(1).reduce((sum, count) => sum + count * 2, 0));
  const positions = new Int16Array(buffer, 0, vertices * 4);
  for (let i = 0; i < positions.length; i++) positions[i] = i % 4 == 3 ? dice.below(64) : Math.floor(dice.between(-reach, reach));
  const bytes = new Uint8Array(buffer, vertices * 8);
  for (let i = 0; i < vertices * 12; i++) bytes[i] = dice.below(256);
  const indices = new Uint16Array(buffer, vertices * 20);
  for (let i = 0; i < indices.length; i++) indices[i] = dice.below(vertices);
  return { meshCounts: counts, b: buffer };
};

const makeCells = (dice: Dice, src: number, count: number, [fromX, toX, fromZ, toZ]: number[]) =>
  [...Array(count)].map((_, index) => {
    const x = dice.between(fromX, toX);
    const z = dice.between(fromZ, toZ);
    const size = dice.between(4, 60);
    const height = dice.between(5, 90);
    return {
      x,
      z,
      y: src * 1000 + index,
      b: [x - size, x + size, 0, height, z - size, z + size],
      indexCount: 10000 + dice.below(1500000),
      src,
      rangeClass: LIMITS[src],
      packedMesh: dice.below(10) ? makeMesh(dice, 1, index % 9 ? 9000 : 32000) : undefined,
    };
  });

/** Строитель: за два шага отдаёт один ответ. */
const createBuilder = (dice: Dice, log: (line: string) => void, now: () => number) => {
  let replies: (object | null)[] | null = null;
  const shape = (cellId: number, level: number, isPacked: boolean) => {
    const mesh = makeMesh(dice, level ? 1 : 2, 9000);
    return { cellId, level, counts: mesh.meshCounts, ...(isPacked ? { z: mesh.b } : { b: mesh.b }) };
  };
  const unpacking: { left: number; give: () => void }[] = [];
  return {
    unpacking,
    request: (request: any) => {
      if (replies) return false;
      if (request.box) {
        log('boxes');
        replies = [{ sbox: FAR_BOXES.map(([source, boxes]) => [source, boxes]) }, null];
      } else if (request.far) {
        log(`far ${request.far} ${request.no}`);
        const [fromX, toX, fromZ, toZ] = FAR_BOXES.find(([source]) => source == request.far)![1][0];
        const cells = makeCells(dice, request.far, 24, [fromX, toX, fromZ, toZ]);
        replies = [{ cells }, shape(request.no, 0, false), shape(request.no, 1, false), shape(request.no + 1, 1, false), null];
      } else {
        const circle = createDigest().numbers(request.nearCircle ?? []).hex;
        log(`more ${request.src} ${request.more.map(([cell, key]: number[]) => `${cell}:${key}`).join(' ')} ${circle}`);
        replies = request.more.flatMap(([cell]: number[]) => [shape(cell, 0, true), shape(cell, 1, true)]).concat([null]);
      }
      return true;
    },
    stop: () => {
      if (!replies) return false;
      log('stop');
      replies = null;
      return true;
    },
    take: () => {
      if (now() % 2) return undefined;
      const reply = replies?.shift();
      if (reply === null) replies = null;
      return reply;
    },
    fail: () => {
      const isBusy = !!replies;
      replies = null;
      return isBusy;
    },
    unpack: (counts: number[], buffer: ArrayBuffer) =>
      new Promise((resolve, reject) => unpacking.push({ left: 2, give: () => (dice.below(40) ? resolve(buffer) : reject('испорчен')) })),
  };
};

const walk = async (name: string, isMobile: boolean) => {
  const digest = createDigest();
  const requests: string[] = [];
  const states: string[] = [];
  let step = 0;
  const log = (line: string) => requests.push(`${step} ${line}`);
  const dice = createDice(isMobile ? 77 : 41);
  const builder = createBuilder(dice, log, () => step);
  const player = { x: 0, y: 0, eyeHeight: 2, yaw: 0.4 };
  const merged: any[] = [];
  const failures = [190, 515, 1202];
  const nothing = () => {};
  Object.assign(globalThis, { innerHeight: 900, performance: { now: () => step * STEP } });
  const stubs: Record<string, unknown> = {
    player,
    isMobile,
    renderHeight: 1080,
    camera: { fov: 68 },
    qualityLevel: 2,
    isLightDesktop: () => false,
    leanMode: { on: false },
    quality: { landmarkDistanceScale: 0.8, mid: 0, go: 1 },
    unpackMesh: builder.unpack,
    createGeneratorQueue: () => {
      const queue = { put: (job: Generator) => { while (!job.next().done); } };
      return queue;
    },
    addMesh: (geometry: any, _vertex: string, _fragment: string, uniforms: any) => {
      const mesh = { geometry, userData: {} as any };
      if (uniforms.uMat?.value?.elements?.[0] === 8) merged.push([mesh, uniforms.uO.value]);
      return mesh;
    },
    makeUniform: (value: unknown) => ({ value }),
    createTowerLods: function* () { return nothing; },
    collectCurbSegments: () => [],
    bridgeWallSegments: () => [],
    detailColliders: () => [],
    createLabelElements: nothing,
    landmarkLabels: [],
    towerLightSpots: [],
    bridgeLeaves: [],
    riverFestivalState: {},
    groundHeightState: {},
    collisionState: { landmarkTops: { add: nothing } },
    wallSegmentsByTile: new Map(),
    segmentBuilders: new Map(),
    tileStreamingState: {},
    visibilityState: [],
    horizonOcclusion: null,
    releaseAfterUpload: (attribute: unknown) => attribute,
    withBoundingSphere: nothing,
    createMaterial: () => ({}),
    scene: { add: nothing },
    uploadQueue: [],
    packedMetroData: (await import('../../client/src/engine/page/traffic/metro.data.ts')).packedMetroDataPacked,
  };
  Object.assign(game, stubs);
  const streaming = 'page/render/landmark-streaming';
  const lod = await load('page/landmarks/landmark-lod.ts', name, [
    `${streaming}/create-landmark-merger.ts`,
    `${streaming}/create-landmark-streamer.ts`,
    ...['level-geometries', 'level-loader', 'nearness', 'requests'].map((part) => `${streaming}/create-landmark-streamer/${part}.ts`),
  ]);
  refresh();
  lod.startLandmarkLod();
  lod.landmarkLodState.requestLandmarks = builder.request;
  lod.landmarkLodState.stopLandmarkWorker = builder.stop;
  const shape = { g: { positions: new Float32Array(), normals: new Int8Array(), colors: new Uint8Array(), uvs: new Float32Array(), indices: new Uint32Array() }, solids: [] };
  lod.addLandmarks({
    solids: [[], []],
    tops: {},
    tags: [],
    cells: makeCells(dice, 0, 70, [-2600, 2600, -2600, 2600]).concat(makeCells(dice, 1, 8, [-1500, 1500, -1500, 1500])),
    palaceBridge: { at: [0, 0, 1, 0], startHinge: [0, 0, 0], endHinge: [0, 0, 0], axis: [1, 0, 0] },
    fixedSpan: shape,
    startLeaf: shape,
    endLeaf: shape,
    ship: shape,
  });
  const streamer = lod.landmarkStreamer;
  for (step = 1; step <= 1400; step++) {
    const quality = step < 700 ? 2 : step < 1000 ? 0 : 1;
    if (game.qualityLevel !== quality) {
      game.qualityLevel = quality;
      refresh();
    }
    const phase = step % 700;
    const speed = phase < 200 ? 3 : phase < 380 ? 28 : phase < 460 ? 90 : 14;
    if (step % 90 == 0) player.yaw += 0.9;
    player.x += Math.sin(player.yaw) * speed * (STEP / 1000);
    player.y += Math.cos(player.yaw) * speed * (STEP / 1000);
    if (step == 102) [player.x, player.y] = [2300, 1900];
    if (step == 60) [player.x, player.y] = [-1900, 1700];
    player.eyeHeight = phase >= 380 && phase < 460 ? 220 : 2;
    const reply: any = builder.take();
    if (reply === null) streamer.end();
    else if (reply?.cells) streamer.cells(reply.cells);
    else if (reply) streamer.on(reply);
    if (step >= failures[0] && builder.fail()) {
      failures.shift();
      log('fail');
      streamer.fail();
    }
    lod.updateLandmarkLevels();
    const isAiming = phase >= 270 && phase < 330;
    if (isAiming) {
      const place = step < 700 ? [1900, -1700] : [-4300, -1500];
      const isReady = streamer.aim(place[0], place[1], isMobile ? [130, 0] : [170, 420]);
      digest.numbers([Number(isReady), Number(streamer.rough(place[0], place[1], 300))]);
      if (phase == 329) {
        [player.x, player.y] = place;
        streamer.drop();
      }
    }
    for (const job of builder.unpacking.slice()) {
      if (--job.left) continue;
      builder.unpacking.splice(builder.unpacking.indexOf(job), 1);
      job.give();
      for (let turn = 0; turn < 4; turn++) await null;
    }
    const entries = lod.landmarkEntries;
    for (const { level, on, g, mesh } of entries) {
      const placeholder = g[3] && !g[3].boundingSphere ? g[3] : null;
      const shown = mesh.geometry === placeholder ? 4 : g.findIndex((geometry: unknown) => geometry === mesh.geometry);
      digest.numbers([level, Number(on), Number(mesh.userData.on), mesh.userData.z, shown]);
      digest.numbers(g.map((geometry: unknown) => (geometry === undefined ? 0 : geometry ? 2 : 1)));
    }
    if (step % 10 == 0) {
      const planes = new Float64Array([...Array(6)].flatMap(() => [dice.between(-1, 1), dice.between(-1, 1), dice.between(-1, 1), dice.between(0, 3000)]));
      const isShadow = step % 20 == 0;
      for (const [mesh] of merged) {
        digest.number(Number(mesh.userData.cut(isShadow ? 'd' : 'c', 0, planes)));
        digest.numbers(mesh.geometry.groups.flatMap(({ start, count }: any) => [start, count]));
      }
      states.push(digest.hex);
    }
  }
  const batches = merged.map(([{ geometry }, origin]) => {
    const print = createDigest().numbers([origin.x, origin.z]);
    for (const column of ['aP', 'aN', 'aK', 'aT']) print.numbers(geometry.attributes[column].array);
    return print.numbers(geometry.index.array).hex;
  });
  console.log(name, 'просьб:', requests.length, 'памятников:', lod.landmarkEntries.length, 'общих сеток:', batches.length);
  return { requests, batches, states };
};

const reference = { desktop: await walk('desktop', false), mobile: await walk('mobile', true) };
writeFileSync(new URL('../crates/world/tests/sights/streaming.json', import.meta.url), `${JSON.stringify(reference, null, 1)}\n`);

/** Зимний, мост, ЗСД, опоры и краны настоящего города. */
const collectSurroundings = async (isMobile: boolean) => {
  const { decodeCity } = await import('../../client/src/engine/shared/city/decode.ts');
  const client = new URL('../../client/', import.meta.url);
  const pack = Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client))));
  game.tileStreamingState = { city: decodeCity(new Uint8Array(pack), false) };
  game.isMobile = isMobile;
  const towers: number[][][] = [];
  game.createTowerLods = function* (_tools: unknown, spots: number[][]) {
    towers.push(spots);
    return () => {};
  };
  game.towerLightSpots = [];
  game.locateLabels = () => [];
  const lod = await load('page/landmarks/landmark-lod.ts', `surroundings ${isMobile}`);
  refresh();
  lod.startLandmarkLod();
  const { win, bridgeProfile, diameterSections = [], near } = lod.collectLandmarkContext();
  const empty = { g: { positions: new Float32Array(), normals: new Int8Array(), colors: new Uint8Array(), uvs: new Float32Array(), indices: new Uint32Array() }, solids: [] };
  game.createLandmarkMerger = () => ({});
  game.createLandmarkStreamer = () => ({ cells: () => {} });
  refresh();
  lod.addLandmarks({
    solids: [[], []], tops: {}, tags: [], cells: [], fixedSpan: empty, startLeaf: empty, endLeaf: empty, ship: empty,
    palaceBridge: { at: [0, 0, 1, 0], startHinge: [0, 0, 0], endHinge: [0, 0, 0], axis: [1, 0, 0] },
  });
  const print = (rows: number[][]) => {
    const digest = createDigest();
    for (const row of rows) digest.numbers(row);
    return `${rows.length} ${digest.hex}`;
  };
  return {
    palace: print(win),
    bridge: print(bridgeProfile),
    diameter: print(diameterSections.flatMap(([points, heights, width]: [number[], number[], number]) => [points, heights, [width]])),
    near,
    pylons: print(towers[0]),
    cranes: print(towers[1]),
    tips: print(game.towerLightSpots as number[][]),
  };
};

/** Подписи из разных мест: с земли их нет, с высоты и с колоннады есть. */
const arrangeLabels = async () => {
  const dice = createDice(5);
  const camera = new PerspectiveCamera(68, 16 / 9, 0.2, 30000);
  camera.rotation.order = 'YXZ';
  const placement = { playerMode: 'fly', isHudVisible: true };
  const makeElement = () => {
    const names = new Set<string>();
    const part = () => ({ style: {} as Record<string, string>, textContent: '', get offsetWidth() { return 8 * this.textContent.split(',')[0].length; } });
    return {
      names,
      style: {} as Record<string, string>,
      dataset: {},
      firstChild: part(),
      lastChild: part(),
      classList: { add: (name: string) => names.add(name), remove: (name: string) => names.delete(name), toggle: () => {} },
      append: () => {},
      getBoundingClientRect: () => ({ bottom: 44 }),
    };
  };
  Object.assign(globalThis, { innerWidth: 1600, innerHeight: 900, document: { createElement: makeElement } });
  const isaacCenter = [-538.5, -552.3];
  const turn = [Math.cos(0.6388), Math.sin(0.6388)];
  Object.assign(game, {
    camera,
    isaacCenter,
    isMapOpen: false,
    placementState: placement,
    queryElement: makeElement,
    drumColumns: [...Array(24)].map((_, column) => {
      const angle = ((column * 15 - 36.6) * Math.PI) / 180;
      return [isaacCenter[0] + Math.cos(angle) * 16.9, isaacCenter[1] - Math.sin(angle) * 16.9];
    }),
    bellTowers: [[25, 17], [25, -17], [-25, 17], [-25, -17]].map(([along, across]) => [
      isaacCenter[0] + along * turn[0] + across * turn[1],
      isaacCenter[1] + along * turn[1] - across * turn[0],
    ]),
  });
  const labels = await load('page/ui/landmark-labels.ts', 'labels');
  refresh();
  labels.startLandmarkLabels();
  labels.locateLabels();
  labels.createLabelElements();
  labels.landmarkLabelsState.areLabelsOn = true;
  const frames: string[] = [];
  for (let frame = 0; frame < 120; frame++) {
    if (frame % 6 == 0) {
      placement.playerMode = frame % 18 == 0 ? 'top' : 'fly';
      const isTop = placement.playerMode == 'top';
      const place = isTop ? [isaacCenter[0], 43, -isaacCenter[1] + 18.5] : [dice.between(-3000, 3000), dice.between(40, 900), dice.between(-3000, 3000)];
      camera.position.set(place[0], place[1], place[2]);
      camera.rotation.set(dice.between(-0.5, 0.1), dice.between(-3, 3), 0);
    }
    camera.updateMatrixWorld();
    camera.updateProjectionMatrix();
    labels.updateLandmarkLabels();
    const shown = labels.landmarkLabels.filter((label: any) => label.element.names.has('on')).map(({ element }: any) =>
      [element.firstChild.textContent, element.style.transform, element.firstChild.style.marginLeft, element.lastChild.style.height].join(' | '),
    );
    frames.push(`${shown.length} ${createDigest().text(shown.join('\n')).hex}`);
  }
  return frames;
};

const surroundings = { desktop: await collectSurroundings(false), mobile: await collectSurroundings(true), labels: await arrangeLabels() };
console.log(surroundings.desktop);
writeFileSync(new URL('../crates/world/tests/sights/surroundings.json', import.meta.url), `${JSON.stringify(surroundings, null, 1)}\n`);
