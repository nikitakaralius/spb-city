import { drawParts } from './picture.ts';
import { layOut, scaleFor, TILE } from './layout.ts';
import { STYLE } from './style.ts';
import type { Vec2 } from '../../engine/shared/math/vec3.ts';
import type { WeaponName } from '../catalog.ts';
import type { MeshParts } from '../models/unpack.ts';
import type { ModuleOption, Rack } from '../modules/catalog.ts';
import type { Fitted } from '../modules.ts';
import type { Tile } from './layout.ts';

interface ShownTile extends Tile {
  element: HTMLElement;
  about: ModuleOption;
}

/** линия от ряда плиток к модулю на оружии */
interface Line {
  slot: string;
  line: SVGElement;
  dot: SVGElement;
  from: number[];
}

interface Shown {
  pointer: number[];
  near: Tile | null;
  fitted: Fitted;
  points: Record<string, number[]>;
  title: string;
  idle: string[];
}

const ICON = { width: 116, height: 46 };
const MISSING = 'ещё не найден';
const CLOSING = 160;
const HEADING = 14;
const SVG = 'http://www.w3.org/2000/svg';

const create = (tag: string, props = {}, ...children: Node[]) => {
  const element = Object.assign(document.createElement(tag), props);
  element.append(...children);
  return element;
};

const at = (element: HTMLElement, x: number, y: number) => (element.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`);

/** Крестовина с модулями поверх игры. meshes(name) отдаёт детали оружия, из них рисуются значки. */
export const createBenchScreen = (meshes: (name: WeaponName) => MeshParts) => {
  document.head.append(create('style', { textContent: STYLE }));
  const root = create('div', { id: 'bench', hidden: true });
  document.body.append(root);
  const cursor = create('div', { className: 'cursor' });
  const about = create('p');
  const built = create('h3');
  let [tiles, lines, hiding, described]: [ShownTile[], Line[], number | undefined, Tile | null] = [[], [], 0, null];


  const createLine = (svg: SVGElement) => {
    const [line, dot] = ['line', 'circle'].map((tag) => document.createElementNS(SVG, tag));
    dot.setAttribute('r', 3.5 as unknown as string);
    svg.append(line, dot);
    return { line, dot };
  };

  const heading = (title: string, own: Tile[], scale: number) => {
    const element = create('h4', { textContent: title });
    const [x, y] = [own[0].x, Math.min(...own.map((tile) => tile.y))];
    const middle = (x + own.at(-1)!.x) / 2;
    element.style.transform = `translate(${middle}px,${y - (TILE.height / 2) * scale - HEADING}px) translate(-50%,-50%)`;
    return element;
  };

  return {
    root,
    get tiles() {
      return tiles;
    },
    /** has: найден ли модуль, остальные видны, но не ставятся. */
    open(name: WeaponName, rack: Rack, has: (slot: string, option: string) => boolean) {
      clearTimeout(hiding);
      const [size, parts] = [{ width: innerWidth, height: innerHeight }, meshes(name)];
      const scale = scaleFor(size);
      const svg = document.createElementNS(SVG, 'svg');
      svg.setAttribute('class', 'lines');
      root.replaceChildren(svg);
      described = null;
      const icons = new Map(Object.values(rack).flatMap(({ options }) => {
        const drawn = drawParts(options.map(({ part = 'frame', icon, tip, behind }) => ({ mesh: parts[icon?.part ?? part!], above: icon?.above, tip, behind })), ICON);
        return options.map((option, i: number) => [option, drawn[i] ?? create('i', { textContent: '×' })] as const);
      }));
      tiles = layOut(rack, size).map((tile) => {
        const option = rack[tile.slot].options.find((one) => one.name === tile.option)!;
        const element = create('div', { className: has(tile.slot, tile.option) ? 'tile' : 'tile missing' }, icons.get(option)!, create('span', { textContent: option.title }));
        Object.assign(element.style, { width: `${TILE.width}px`, height: `${TILE.height}px`, margin: `${-TILE.height / 2}px 0 0 ${-TILE.width / 2}px` });
        element.style.transform = `translate(${tile.x}px,${tile.y}px) scale(${scale})`;
        root.append(element);
        return { ...tile, element, about: has(tile.slot, tile.option) ? option : { ...option, good: [], bad: [MISSING] } };
      });
      lines = Object.entries(rack).map(([slot, { title, side }]) => {
        const own = tiles.filter((tile) => tile.slot === slot);
        root.append(heading(title, own, scale));
        const middle = { x: (own[0].x + own.at(-1)!.x) / 2, y: (own[0].y + own.at(-1)!.y) / 2 };
        const edge = { up: [0, 1], down: [0, -1], left: [1, 0], right: [-1, 0], corner: [0, -1] }[side];
        return { slot, ...createLine(svg), from: [middle.x + (edge[0] * TILE.width * scale) / 2, middle.y + (edge[1] * TILE.height * scale) / 2] };
      });
      root.append(built, cursor, about);
      root.hidden = false;
      root.offsetWidth;
      root.classList.add('on');
      document.body.classList.add('benching');
    },
    close() {
      root.classList.remove('on');
      document.body.classList.remove('benching');
      hiding = setTimeout(() => (root.hidden = true), CLOSING) as unknown as number;
    },
    /** near: плитка под курсором, fitted: что стоит, points: где модули видны на экране, от его середины. */
    show({ pointer, near, fitted, points, title, idle }: Shown) {
      if (built.textContent !== title) built.textContent = title;
      at(cursor, ...(pointer as Vec2));
      for (const { element, slot, option } of tiles) {
        element.classList.toggle('near', near?.slot === slot && near.option === option);
        element.classList.toggle('fitted', fitted[slot] === option && !idle.includes(slot));
        element.classList.toggle('idle', idle.includes(slot));
      }
      for (const { slot, line, dot, from } of lines) {
        for (const mark of [line, dot]) mark.toggleAttribute('hidden', idle.includes(slot));
        const to = points[slot];
        const [half, middle] = [innerWidth / 2, innerHeight / 2];
        for (const [key, value] of Object.entries({ x1: from[0] + half, y1: from[1] + middle, x2: to[0] + half, y2: to[1] + middle })) line.setAttribute(key, value.toFixed(1));
        dot.setAttribute('cx', (to[0] + half).toFixed(1));
        dot.setAttribute('cy', (to[1] + middle).toFixed(1));
      }
      if (described === near) return;
      described = near;
      const { good = [], bad = [] }: Partial<ModuleOption> = near ? tiles.find(({ slot, option }) => slot === near.slot && option === near.option)!.about : {};
      about.replaceChildren(...good.map((text) => create('span', { className: 'good', textContent: `+ ${text}` })), ...bad.map((text) => create('span', { className: 'bad', textContent: `− ${text}` })));
    },
  };
};
