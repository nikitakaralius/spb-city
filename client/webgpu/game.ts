import type { Mood } from './moods.ts';
import type { Game } from '../src/engine/page/boot/startup/game-object.ts';
import type { EngineMesh } from '../src/engine/page/render/draw-batching.ts';

/** Точка съёмки: метры города, высота глаз над землёй, углы в радианах. */
export interface Pose {
  x: number;
  y: number;
  height: number;
  yaw: number;
  pitch: number;
}

/** Сколько ждать, пока вокруг всё достроится, мс. */
const SETTLE = { least: 1500, most: 20_000 };
const SKY = /^5\|6\|/;
const TREES = /^13\|/;
/** Дождь, брызги и снежинки: они есть и в пробнике. */
const FALLING = /uWsh|uGy/;
/** Сколько ждать, пока небо и облака дойдут до новой погоды, мс. */
const WEATHER_CHANGE = 4000;

type GameWindow = Window & typeof globalThis & { __spb?: Game };
type Scene = { children: EngineMesh[] };

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));
const keyOf = (mesh: EngineMesh) => [mesh.material].flat()[0]?.userData?.shaderKey ?? '';

/**
 * Игра в рамке должна рисовать как на слабом ноутбуке и никому не мешать:
 * не выходить в сеть, не шуметь, не менять сохранённые настройки.
 */
const isolate = (world: GameWindow) => {
  const prototype = world.WebGL2RenderingContext.prototype;
  const original = prototype.getParameter;
  prototype.getParameter = function (name) {
    if (name === 37446) return 'ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11 vs_5_0 ps_5_0, D3D11)';
    return name === 37445 ? 'Google Inc. (Intel)' : original.call(this, name);
  };
  const saved = new Map<string, string>();
  const storage = {
    getItem: (key: string) => saved.get(key) ?? null,
    setItem: (key: string, value: string) => void saved.set(key, String(value)),
    removeItem: (key: string) => void saved.delete(key),
  };
  Object.defineProperty(world, 'localStorage', { value: storage });
  world.HTMLMediaElement.prototype.play = async () => {};
  world.AudioContext = class extends world.AudioContext {
    constructor(options?: AudioContextOptions) {
      super(options);
      super.suspend();
    }
    override async resume() {}
  };
  world.WebSocket = class extends world.EventTarget {
    readyState = 3;
    send() {}
    close() {}
  } as unknown as typeof WebSocket;
};

const until = async (isDone: () => unknown, seconds: number, what: string) => {
  const began = performance.now();
  while (!isDone()) {
    if (performance.now() - began > seconds * 1000) throw Error(`Не дождался: ${what}.`);
    await pause(30);
  }
};

/** Открывает настоящую игру в рамке и учит её рисовать только то, что есть в пробнике. */
export const openGame = async (frame: HTMLIFrameElement, address: string) => {
  frame.src = address;
  const world = frame.contentWindow as GameWindow;
  // адрес меняется раньше, чем игра успевает что-нибудь запустить
  const began = performance.now();
  while (world.location.href === 'about:blank') {
    if (performance.now() - began > 30_000) throw Error('Игра не открылась.');
    await pause(0);
  }
  isolate(world);
  const page = () => world.document;
  await until(() => page().querySelector('.ready'), 120, 'игра загрузится');
  page().getElementById('go')!.click();
  await until(() => world.__spb && world.__spb.mode !== 'intro', 30, 'игра начнётся');
  const game = world.__spb!;

  const { renderer } = game;
  const gl = renderer.getContext() as WebGL2RenderingContext;
  const waiting: FrameRequestCallback[] = [];
  const nextFrame = world.requestAnimationFrame.bind(world);
  let isPaused = false;
  world.requestAnimationFrame = (step) => (isPaused ? waiting.push(step) : nextFrame(step));

  const own = new Set<EngineMesh>();
  let drawn: EngineMesh[] = [];
  game.batchStats.log = (_pass: string, _cascade: number, meshes: EngineMesh[]) => {
    if (!isPaused) return;
    const kept = meshes.filter((mesh) => own.has(mesh) || SKY.test(keyOf(mesh)));
    meshes.splice(0, meshes.length, ...kept);
    drawn = kept;
  };
  /** Сцена не видна снаружи: узнаём её, когда игра рисует город. */
  const findScene = () => {
    let scene: Scene | undefined;
    const { render } = renderer;
    renderer.render = function (root, camera) {
      scene = root as unknown as Scene;
      return render.call(this, root, camera);
    };
    game.drawM();
    renderer.render = render;
    return scene!;
  };
  const scene = findScene();

  const source = () => game.postPipeline.sceneTarget!;
  let target = source();
  /** Чтение одной точки возвращается, только когда видеокарта всё нарисовала. */
  const wait = () => {
    renderer.setRenderTarget(target);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.FLOAT, new Float32Array(4));
  };

  const isOurs = ({ userData }: EngineMesh) => !userData.lod && !TREES.test(userData.mainMaterial!.userData.shaderKey!);
  const keepOnly = (tiles: string[]) => {
    own.clear();
    for (const [prefix, all] of [['t', game.tiles], ['d', game.detailTiles]] as const) {
      for (const tile of all.values()) {
        if (!tiles.includes(prefix + tile.tileIndex)) continue;
        for (const mesh of tile.meshes as EngineMesh[]) if (isOurs(mesh)) own.add(mesh);
        if ('w' in tile && tile.w) own.add(tile.w.userData.prepassMesh as EngineMesh);
      }
    }
  };
  const triangles = () =>
    drawn.reduce((sum, { geometry, userData }) => {
      if (userData.blockStarts) return sum + geometry.groups.reduce((all, { count }) => all + count, 0) / 3;
      const { start, count } = geometry.drawRange;
      const length = Math.min((geometry.index ?? geometry.attributes.position).count - start, count);
      return sum + (length / 3) * (geometry.isInstancedBufferGeometry ? geometry.instanceCount! : 1);
    }, 0);

  const isFalling = (mesh: EngineMesh) => FALLING.test([mesh.material].flat()[0]?.vertexShader ?? '');
  const isShared = (mesh: EngineMesh) => SKY.test(keyOf(mesh)) || isFalling(mesh);
  /** Шейдеры осадков игра собирает не сразу. */
  const areFalling = () => scene.children.filter((mesh) => mesh.visible && isFalling(mesh) && mesh.geometry.drawRange.count > 0).length;

  let holding = 0;
  return {
    /** Меняет погоду. Игра при этом должна идти. */
    async setMood({ time, weather, falling }: Mood) {
      game.setTime(time);
      game.setWeather(weather, 1);
      await pause(WEATHER_CHANGE);
      await until(() => areFalling() >= falling, 20, 'пойдёт дождь или снег');
    },
    get size() {
      const { width, height } = source();
      return { width, height };
    },
    /** Ставит камеру, ждёт город вокруг и останавливает игру. Возвращает высоту глаз над нулём города. */
    async stand({ x, y, height, yaw, pitch }: Pose, tiles: string[]) {
      if (Math.hypot(game.player.x - x, game.player.y - y) > 60) game.placePlayer(x, y, yaw, height);
      holding = world.setInterval(() => {
        const eyeHeight = (game.ground(x, y, 30) ?? 0) + height;
        Object.assign(game.player, { x, y, yaw, pitch, eyeHeight, cameraHeight: eyeHeight, verticalSpeed: 0 });
      }, 4);
      await pause(SETTLE.least);
      const start = performance.now();
      while (game.left && performance.now() - start < SETTLE.most) await pause(50);
      await pause(SETTLE.least / 2);
      isPaused = true;
      keepOnly(tiles);
      if (target.width !== source().width || target === source()) {
        target = source().clone();
        target.samples = 0;
      }
      return game.camera.position.y;
    },
    resume() {
      clearInterval(holding);
      isPaused = false;
      for (const step of waiting.splice(0)) nextFrame(step);
    },
    /** Рисует город столько раз подряд. Время: до конца работы видеокарты и только у процессора. */
    repeat(times: number) {
      const extra = scene.children.filter((mesh) => mesh.visible && !isShared(mesh));
      for (const mesh of extra) mesh.visible = false;
      wait();
      const start = performance.now();
      for (let i = 0; i < times; i++) {
        renderer.setRenderTarget(target);
        renderer.clear();
        game.drawM();
      }
      const sent = performance.now();
      wait();
      const done = performance.now();
      for (const mesh of extra) mesh.visible = true;
      return { total: (done - start) / times, work: (sent - start) / times, triangles: triangles() };
    },
  };
};

export type PausedGame = Awaited<ReturnType<typeof openGame>>;
