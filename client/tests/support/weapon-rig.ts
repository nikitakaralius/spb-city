import { createGame } from './game.ts';
import { loadWeapon, MESHES } from './subjects/weapon.ts';
import { createOverlayDouble } from './weapon-overlay.ts';
import { createKit, instancesOf } from './weapon-kit.ts';
import type { MeshDouble } from './weapon-kit.ts';
import { createWorld } from './world.ts';
import type { Walker } from '../../src/engine/page/people/walkers/kit.ts';
import type { Man } from '../../src/people/targets.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { Gun } from '../../src/weapon/index.ts';
import type { Hit } from '../../src/world/ballistics.ts';
import type { GameDouble } from './game.ts';
import type { DrawCall } from './weapon-overlay.ts';
import type { Outfit } from '../../src/weapon/arsenal.ts';
import type { GuestTarget } from '../../src/people/targets.ts';

interface PanDouble {
  pan?: number;
}

interface GainDouble extends PanDouble {
  gain: { value: number };
}

interface SourceDouble {
  buffer: { file: string };
  playbackRate: { value: number };
  gain: GainDouble;
}

/** вызов рисования и какая это деталь, null: не деталь */
export type MeshCall = DrawCall & { mesh: string | null };

export interface HeardSound {
  name: string;
  level: number;
  pan: number;
}

interface RigOptions {
  world?: { seed?: number; width?: number; height?: number; touch?: boolean };
  /** поля поддельной игры */
  overrides?: object;
  guests?: () => object[];
  askCrate?: (cell: { column: number; row: number }) => unknown;
  battle?: boolean;
  outfit?: object;
}

export type Rig = Awaited<ReturnType<typeof startRig>>;

const PAGE = '<div id="snap"></div><div id="map"></div><input id="field">';
const DRY_RATE = 1.3;
/** Столько движок отвечает на вопрос о высоте крыши там, где крыши нет. */
const NO_ROOF = -1;
/** Всё оружие сразу: большинству тестов неважно, откуда оно взялось. */
const EVERYTHING: Outfit = {
  slots: ['rifle', 'pistol', 'shotgun'],
  ammo: { rifle: { loaded: 30, reserve: 120 }, pistol: { loaded: 15, reserve: 60 }, shotgun: { loaded: 7, reserve: 28 } },
};

const isCrate = ({ geometry }: MeshDouble) => 'color' in geometry.attributes;

const createSpeaker = () => {
  const played: HeardSound[] = [];
  const context = {
    state: 'running',
    decodeAudioData: async (file: string) => ({ file, sampleRate: 48000, getChannelData: () => [1] }),
    createGain: () => ({
      gain: { value: 1 },
      connect<Next extends PanDouble>(this: PanDouble, next: Next) {
        this.pan = next.pan ?? 0;
        return next;
      },
    }),
    createBufferSource: () => ({
      playbackRate: { value: 1 },
      connect(this: SourceDouble, next: GainDouble) {
        this.gain = next;
        return next;
      },
      start(this: SourceDouble) {
        const { buffer: { file }, playbackRate: { value: rate }, gain } = this;
        played.push({ name: file === 'pistol-magazineOut' && rate > DRY_RATE ? 'dry' : file.replace(/-\d$/, ''), level: gain.gain.value, pan: gain.pan! });
      },
    }),
  };
  globalThis.StereoPannerNode = class {
    declare pan: number;

    constructor(_: unknown, { pan }: { pan: number }) {
      this.pan = pan;
    }
    connect(next: unknown) {
      return next;
    }
  } as unknown as typeof StereoPannerNode;
  (globalThis as { fetch: unknown }).fetch = async (path: string) => ({ ok: true, arrayBuffer: async () => path.match(/([^/]+)\.m4a$/)![1] });
  return { played, context };
};

/** Поворачивает камеру поддельной игры: yaw вправо, pitch вверх, радианы. */
export const turnCamera = (game: GameDouble, { yaw = 0, pitch = 0 }: { yaw?: number; pitch?: number }) => {
  const [s, c, sp, cp] = [Math.sin(yaw), Math.cos(yaw), Math.sin(pitch), Math.cos(pitch)];
  const place = game.camera.matrixWorld.elements.slice(12);
  game.camera.matrixWorld.elements = [c, 0, s, 0, s * sp, cp, -c * sp, 0, -s * cp, -sp, c * cp, 0, ...place] as typeof game.camera.matrixWorld.elements;
};

/** Человек толпы в y метрах прямо перед стрелком. */
export const createMan = (y: number, extra: object = {}): Walker => (({ x: 0, y, heightScale: 1, yaw: 0, ...extra }) as unknown as Walker);

/** Пули и дробь летят точно в центр прицела. */
export const removeScatter = () => {
  Math.random = () => 0;
};

/** Запускает оружие в поддельной игре и даёт руки игрока (мышь, клавиши), кадры и всё, что видно и слышно. */
export const startRig = async ({ world, overrides, guests, askCrate, battle = false, outfit = battle ? undefined : EVERYTHING }: RigOptions = {}) => {
  const { dom, clock, document } = createWorld({ html: PAGE, ...world });
  const overlay = createOverlayDouble();
  (dom.HTMLCanvasElement.prototype as { getContext: unknown }).getContext = () => null;
  const speaker = createSpeaker();
  const game = createGame({ renderer: { createOverlay: overlay.createOverlay }, freeAt: () => null, sceneManager: { entries: [] }, roofWalker: { surfaceHeight: () => NO_ROOF }, ...overrides });
  Object.assign(game.citySound, { audioContext: speaker.context, out: {}, ouch: (...args: unknown[]) => game.log.push(['SN.ouch', ...args]) });
  const lockPointer = (element: Element | null) => Object.defineProperty(document, 'pointerLockElement', { value: element, configurable: true });
  lockPointer(document.body);
  const witnessed: { people: Man[]; scared: Man[] }[] = [];
  const shots: { name: WeaponName; hits: Hit[]; quiet: boolean; caliber?: string }[] = [];

  const { startWeapon } = await loadWeapon();
  const weapon: Gun = startWeapon(game, { witness: (men, scared) => witnessed.push({ people: [...men], scared: [...scared] }), onShot: (name, hits, quiet, { caliber }) => shots.push({ name, hits, quiet, ...(caliber && { caliber }) }), guests: guests as (() => GuestTarget[]) | undefined, askCrate, outfit: outfit as Outfit | undefined, battle });

  const frames = (count: number, each: (frame: number) => void = () => {}) => {
    for (let i = 0; i < count; i++) {
      each(i);
      game.sharedUniforms.uTime.value += 1 / 60;
      clock.frame();
    }
  };
  const seconds = (time: number, each?: (frame: number) => void) => frames(Math.round(time * 60), each);
  const send = <Sent extends Event>(event: Sent, target: EventTarget = document.body): Sent => {
    target.dispatchEvent(event);
    return event;
  };
  const press = (button = 0) => send(new MouseEvent('mousedown', { button, bubbles: true }));
  const lift = (button = 0) => send(new MouseEvent('mouseup', { button, bubbles: true }));
  const kit = createKit();
  const taken = (): MeshCall[] => overlay.take().map((draw) => Object.assign(draw, { mesh: draw.layer === 'solid' ? MESHES[draw.count] : null }));
  const sounds = (): HeardSound[] => speaker.played.splice(0);

  frames(1);
  await new Promise(setImmediate);
  overlay.take();

  return {
    game, weapon, overlay, clock, document, witnessed, shots, lockPointer, frames, seconds, send, press, lift, sounds,
    speaker: speaker.context,
    find: (selector: string) => document.querySelector(selector) as HTMLElement,
    key: (code: string, options?: KeyboardEventInit, target?: EventTarget) => send(new KeyboardEvent('keydown', { code, bubbles: true, cancelable: true, ...options }), target),
    click() {
      press();
      frames(1);
      lift();
    },
    wheel(deltaY: number, timeStamp: number) {
      const event = new WheelEvent('wheel', { deltaY, bubbles: true });
      Object.defineProperty(event, 'timeStamp', { value: timeStamp });
      send(event);
    },
    /** Рисует ещё один кадр и отдаёт его вызовы рисования. */
    drawFrame() {
      overlay.take();
      frames(1);
      return taken();
    },
    soundNames: () => sounds().map(({ name }) => name),
    calls: (name: string) => game.log.filter(([called]) => called === name).map(([, ...args]) => args),
    /** Экземпляры в мире: пятна на земле и на стенах, ящики, гильзы. */
    scattered() {
      weapon.draw(kit);
      const [floor, walls, ...others] = kit.meshes;
      const [crates, shells] = [isCrate, (mesh: MeshDouble) => !isCrate(mesh)].map((suits) => others.filter(suits).flatMap(instancesOf));
      return { floor: instancesOf(floor), walls: instancesOf(walls), crates, shells };
    },
    /** Берёт оружие заново, ждёт, пока оно поднимется, и начинает журналы с чистого листа. */
    arm(name: string) {
      if (weapon.state.name === name) weapon.select(name as WeaponName);
      weapon.select(name as WeaponName);
      seconds(1);
      overlay.take();
      sounds();
      game.log.length = 0;
    },
  };
};
