/**
 * Проходит собранную web.sh игру в Chrome без окна и звука и проверяет, что всё работает, а не только рисуется.
 * node tools/web-check.ts [папка для кадров] [city meet battle refusal]: без имён проходит все сценарии по очереди.
 * Сервер поднимает свой, из server/, на свободном порту.
 */
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

import { startBattleServer } from '../../client/scripts/play/battle-server.ts';
import { openBrowser } from '../../client/scripts/play/browser.ts';
import { serve } from './web-serve.ts';

interface Peer { name: string; x: number; y: number; height: number; mode: string; health: number }
interface State {
  page: string; isVeiled: boolean; mode: string; x: number; y: number; height: number; camera: number; yaw: number; pitch: number;
  health: number; isCaptured: boolean; stars: number; time: string; quality: number;
  car: { x: number; y: number; speed: number };
  parked: [number, number] | null;
  gun: { name: string; loaded: number } | null;
  net: { isReady: boolean; peers: Peer[]; kills: number; refused: string | null } | null;
  battle: { screen: string; phase: string; left: number | null; place: number | null; circle: [number, number, number] | null } | null;
  crates: { x: number; y: number; isWeapon: boolean }[];
}

const scenarios = ['city', 'meet', 'battle', 'refusal'];
const words = process.argv.slice(2);
const chosen = words.filter((word) => scenarios.includes(word));
const folder = words.find((word) => !scenarios.includes(word)) ?? 'target/web-check';
mkdirSync(folder, { recursive: true });

/** Chrome без окна мышь не отдаёт: отвечаем за него, как ответило бы окно. */
const MOUSE = `
let holder = null;
const tell = (next) => queueMicrotask(() => { holder = next; document.dispatchEvent(new Event('pointerlockchange')); });
Object.defineProperty(document, 'pointerLockElement', { get: () => holder });
HTMLElement.prototype.requestPointerLock = function () { tell(this); return Promise.resolve(); };
Document.prototype.exitPointerLock = () => holder && tell(null);
addEventListener('keydown', ({ code }) => code === 'Escape' && holder && tell(null), true);
`;
/** Сокеты страницы лежат в `sockets`: их можно оборвать. */
const SOCKETS = `
globalThis.sockets = [];
globalThis.WebSocket = class extends WebSocket { constructor(...words) { super(...words); sockets.push(this); } };
`;
const HIDE = `(isHidden) => { Object.defineProperty(document, 'hidden', { configurable: true, get: () => isHidden }); document.dispatchEvent(new Event('visibilitychange')); }`;

let failures = 0;
const check = (isTrue: boolean, what: string, seen: unknown = '') => {
  if (!isTrue) failures++;
  console.log(`${isTrue ? 'да ' : 'НЕТ'} ${what} ${seen === '' ? '' : JSON.stringify(seen)}`);
};

const site = await serve(0);

const openPage = async (query: string, source = '') => {
  const browser = await openBrowser();
  const { send, run } = browser;
  await send('Emulation.setFocusEmulationEnabled', { enabled: true });
  await send('Page.addScriptToEvaluateOnNewDocument', { source: MOUSE + SOCKETS + source });
  const state = () => run<State>('JSON.parse(spy.state())');
  const arrive = async () => {
    await browser.until("document.body?.className === 'open' || document.body?.className === 'failed'", 120_000, 'первый кадр');
    await browser.until("document.body.className === 'failed' || document.documentElement.dataset.left === '0'", 180_000, 'город');
    await sleep(1500);
  };
  const event = (type: string, code: string) => {
    const letter = code.replace(/^Key/, '').toLowerCase();
    const key = { Space: ' ' }[code] ?? (/^(Key|Digit)/.test(code) ? letter.replace('digit', '') : code.replace(/(Left|Right)$/, ''));
    return send('Input.dispatchKeyEvent', { type, code, key });
  };
  const mouse = (type: string, x: number, y: number, button = 'left') => send('Input.dispatchMouseEvent', { type, x, y, button, clickCount: 1 });
  const page = {
    ...browser,
    state,
    arrive,
    down: (code: string) => event('keyDown', code),
    up: (code: string) => event('keyUp', code),
    async press(code: string, time = 60) {
      await event('keyDown', code);
      await sleep(time);
      await event('keyUp', code);
      await sleep(60);
    },
    async type(text: string) {
      for (const key of text) await send('Input.dispatchKeyEvent', { type: 'keyDown', text: key, key });
    },
    async point(x: number, y: number) {
      await mouse('mouseMoved', x, y, 'none');
      await mouse('mousePressed', x, y);
      await sleep(60);
      await mouse('mouseReleased', x, y);
      await sleep(150);
    },
    turn: (dx: number, dy: number) => run(`dispatchEvent(new MouseEvent('mousemove', { movementX: ${dx}, movementY: ${dy} }))`),
    /** Смотрит в точку, двигая мышь, как игрок. */
    async aim(x: number, y: number, height: number, tries = 6) {
      for (let attempt = 0; attempt < tries; attempt++) {
        const now = await state();
        const [dx, dy] = [x - now.x, y - now.y];
        const around = Math.atan2(dx, dy) - now.yaw;
        const turn = Math.atan2(Math.sin(around), Math.cos(around));
        const lift = Math.atan2(height - now.camera, Math.hypot(dx, dy)) - now.pitch;
        if (Math.abs(turn) < 0.008 && Math.abs(lift) < 0.008) return;
        await page.turn(Math.round(turn / PER_DOT), Math.round(-lift / PER_DOT));
        await sleep(40);
      }
    },
    /** Идёт в точку. Упёрся: пробует обойти. */
    async walk(x: number, y: number, near: number, longest = 40_000) {
      const until = Date.now() + longest;
      await page.down('KeyW');
      let last = Infinity;
      for (;;) {
        const now = await state();
        const away = Math.hypot(x - now.x, y - now.y);
        if (away < near || Date.now() > until) break;
        await page.aim(x, y, now.camera, 2);
        if (last - away < 0.2) {
          await page.press('Space');
          await page.press(Math.random() < 0.5 ? 'KeyA' : 'KeyD', 700);
        }
        last = away;
        await sleep(300);
      }
      await page.up('KeyW');
      return Math.hypot(x - (await state()).x, y - (await state()).y) <= near * 1.5;
    },
    async shot(name: string) {
      writeFileSync(`${folder}/${name}.jpg`, await browser.snap());
    },
    async wait(what: string, longest: number, isReady: (now: State) => boolean | Promise<boolean>) {
      const until = Date.now() + longest;
      for (;;) {
        const now = await state();
        if (await isReady(now)) return true;
        if (Date.now() > until) {
          console.log(`    не дождались: ${what}`);
          return false;
        }
        await sleep(50);
      }
    },
    complain() {
      const errors = [...new Set(browser.errors)];
      check(errors.length === 0, 'страница ни на что не пожаловалась', errors.slice(0, 5).map((error) => error.slice(0, 400)));
    },
  };
  await browser.go(`http://localhost:${site.port}/${query}`);
  return page;
};
type Page = Awaited<ReturnType<typeof openPage>>;
/** Поворот на одну точку мыши, меряем по самой игре. */
let PER_DOT = 0.002;

const learnMouse = async (page: Page) => {
  const before = await page.state();
  await page.turn(100, 0);
  await sleep(200);
  PER_DOT = Math.abs((await page.state()).yaw - before.yaw) / 100 || PER_DOT;
};

/** Вход, ходьба, стрельба, машина, меню и память после перезагрузки. */
const walkCity = async () => {
  // ник спрашивают, только когда есть с кем играть
  const server = await startBattleServer();
  const page = await openPage(`?server=${server.url}&t=day&at=52,-60,318`);
  try {
    await page.arrive();
    check((await page.state()).page === 'Start', 'сначала начальный экран');
    await page.point(640, 563);
    await page.type('Вася');
    await page.point(503, 628);
    await sleep(1500);
    const entered = await page.state();
    check(entered.page === 'Game' && entered.isCaptured, 'кнопка «Играть» впускает в город и забирает мышь', [entered.page, entered.isCaptured]);
    check((await page.run('localStorage.getItem("nickname")')) === 'Вася', 'ник помнится', await page.run('({ ...localStorage })'));
    await learnMouse(page);

    await page.press('KeyW', 2000);
    const walked = await page.state();
    check(Math.hypot(walked.x - entered.x, walked.y - entered.y) > 2, 'ходит', Math.hypot(walked.x - entered.x, walked.y - entered.y));
    await page.shot('city-1-walk');

    const { loaded } = walked.gun!;
    for (let shot = 0; shot < 3; shot++) {
      await page.point(640, 360);
      await sleep(300);
    }
    const fired = await page.state();
    check(fired.gun!.loaded === loaded - 3, 'стреляет', [loaded, fired.gun!.loaded]);
    await page.press('KeyR');
    check(await page.wait('перезарядка', 5000, (now) => now.gun!.loaded >= loaded - 1), 'перезаряжает', (await page.state()).gun);

    await page.press('KeyF');
    await page.wait('машина рядом', 5000, ({ parked }) => parked !== null);
    const { parked } = await page.state();
    if (parked) await page.walk(parked[0], parked[1], 1.8);
    await page.press('KeyF');
    check(await page.wait('машина', 5000, ({ mode }) => mode === 'Car'), 'садится в машину');
    await sleep(1500);
    const start = (await page.state()).car;
    await page.down('KeyW');
    await sleep(4000);
    const driven = (await page.state()).car;
    await page.shot('city-2-car');
    await page.up('KeyW');
    check(Math.hypot(driven.x - start.x, driven.y - start.y) > 8, 'едет', Math.hypot(driven.x - start.x, driven.y - start.y));
    await sleep(2500);
    await page.press('KeyF');
    await sleep(1500);
    check((await page.state()).mode === 'Walk', 'выходит из машины', (await page.state()).mode);

    await page.press('Tab');
    await sleep(700);
    const menu = await page.state();
    check(menu.page === 'Menu' && !menu.isCaptured, 'меню открывается и отдаёт мышь', [menu.page, menu.isCaptured]);
    await page.shot('city-3-menu');
    await page.press('Tab');
    await sleep(500);
    check((await page.state()).page === 'Game', 'меню закрывается');
    await page.press('KeyM');
    await sleep(700);
    check((await page.state()).page === 'Map', 'карта открывается');
    await page.shot('city-4-map');
    await page.press('KeyM');
    await page.press('KeyO');
    await sleep(700);
    await page.shot('city-5-graphics');
    const { page: graphics } = await page.state();
    check(graphics === 'Graphics', 'настройки графики открываются', graphics);
    await page.point(1068, 95);
    await page.point(936, 294);
    await sleep(800);
    await page.press('KeyO');
    const kept = await page.run<Record<string, string>>('({ ...localStorage })');
    check((await page.state()).quality === 1 && 'spbgs' in kept, 'уровень и настройка меняются', kept);

    await page.run("setTimeout(() => location.reload(), 0)");
    await sleep(700);
    const asked = await page.send('Page.handleJavaScriptDialog', { accept: true }).then(() => true, () => false);
    check(asked, 'посреди игры браузер переспрашивает, прежде чем закрыть страницу');
    await page.until('!globalThis.spy', 10_000, 'страница обновилась');
    await page.arrive();
    await page.shot('city-6-reloaded');
    check((await page.state()).quality === 1, 'после перезагрузки уровень тот же');
    check(JSON.stringify(await page.run('({ ...localStorage })')) === JSON.stringify(kept), 'и память та же', await page.run('({ ...localStorage })'));
    await page.press('Enter');
    check(await page.wait('город', 15_000, (now) => now.page === 'Game' && !now.isVeiled), 'Enter впускает сразу');

    page.complain();
  } finally {
    await server.close();
    await page.close();
  }
};

/** Вторая игра: программа без окна, её ведут словами. */
const startNeighbor = async (server: string, at: string) => {
  const target = process.env.CARGO_TARGET_DIR ?? 'target';
  const cwd = fileURLToPath(new URL('..', import.meta.url));
  execFileSync('cargo', ['build', '--quiet', '-p', 'app', '--example', 'neighbor'], { cwd, stdio: 'inherit' });
  const args = ['--server', server, '--at', at, '--screen', 'game', '--quality', '0', '--time', 'day'];
  const program = spawn(`${target}/debug/examples/neighbor`, args, { cwd, stdio: ['pipe', 'pipe', 'inherit'] });
  let state: State | null = null;
  createInterface({ input: program.stdout }).on('line', (line) => (state = JSON.parse(line)));
  for (const until = Date.now() + 120_000; !state && Date.now() < until; ) await sleep(100);
  if (!state) throw Error('Программа не запустилась');
  return {
    state: () => state!,
    say: (line: string) => program.stdin.write(`${line}\n`),
    close: () => program.kill(),
  };
};

const play = async (page: Page) => {
  await page.arrive();
  await page.press('Enter');
  await page.wait('город', 20_000, (now) => now.page === 'Game' && !now.isVeiled);
  await sleep(500);
  if (!(await page.state()).isCaptured) await page.point(640, 300);
  await learnMouse(page);
};

const shootUntil = async (page: Page, target: () => Promise<Peer | null> | Peer | null, isDone: () => Promise<boolean> | boolean, longest: number) => {
  for (const until = Date.now() + longest; Date.now() < until && !(await isDone()); ) {
    const at = await target();
    if (at) {
      await page.aim(at.x, at.y, at.height + 1.2);
      await page.point(640, 360);
    }
    const { gun } = await page.state();
    if (gun?.loaded === 0) {
      await page.press('KeyR');
      await sleep(2600);
    }
    await sleep(60);
  }
  return isDone();
};

/** Страница и программа в одном городе: видят друг друга, стреляют, страница теряет связь и прячется. */
const meet = async () => {
  const server = await startBattleServer();
  const neighbor = await startNeighbor(server.url, '45,-52').catch((error) => (server.close(), Promise.reject(error)));
  const page = await openPage(`?server=${encodeURIComponent(server.url)}&t=day&at=52,-60,318&q=1`);
  try {
    await play(page);
    const other = async () => (await page.state()).net?.peers[0] ?? null;
    check(await page.wait('соседка', 15_000, ({ net }) => net?.peers.length === 1), 'страница видит программу', await other());
    await sleep(1500);
    const [seen, own, back] = [await other(), neighbor.state(), neighbor.state().net?.peers[0]];
    check(!!seen && Math.hypot(seen.x - own.x, seen.y - own.y) < 0.5, 'на своём месте', [seen?.x, seen?.y, own.x, own.y]);
    const here = await page.state();
    check(!!back && Math.hypot(back.x - here.x, back.y - here.y) < 0.5, 'и программа видит страницу', back);
    await page.aim(seen!.x, seen!.y, seen!.height + 1.2);
    await page.shot('meet-1-neighbor');

    const isKilled = await shootUntil(page, other, () => neighbor.state().health <= 0, 60_000);
    await page.shot('meet-2-killed');
    check(isKilled, 'страница убивает соседку', neighbor.state().health);
    check(await page.wait('убийство', 3000, ({ net }) => net?.kills === 1), 'убийство засчитано');
    check(await page.wait('возвращение', 30_000, () => neighbor.state().health === 100), 'соседка возвращается');

    await sleep(2000);
    for (let shot = 0; shot < 80 && (await page.state()).health > 0; shot++) {
      const { x, y, camera } = await page.state();
      const from = neighbor.state();
      neighbor.say(`aim ${x},${y},${camera - 0.5}`);
      neighbor.say('down MouseLeft');
      await sleep(120);
      neighbor.say('up MouseLeft');
      if (from.gun?.loaded === 0) {
        neighbor.say('down KeyR');
        neighbor.say('up KeyR');
        await sleep(2600);
      }
      await sleep(200);
    }
    await sleep(300);
    await page.shot('meet-3-dead');
    check((await page.state()).health <= 0, 'соседка убивает страницу', (await page.state()).health);
    check(await page.wait('возвращение', 30_000, ({ health }) => health === 100), 'страница возвращается живой');

    await page.run('sockets.at(-1).close()');
    await sleep(300);
    const lost = (await page.state()).net!;
    await page.shot('meet-4-lost');
    check(!lost.isReady && lost.peers.length === 0, 'связь оборвалась: соседка пропала, игра идёт', lost);
    check(await page.wait('связь', 15_000, ({ net }) => net!.isReady && net!.peers.length === 1), 'связь вернулась сама');

    const memory = () => page.run<number>('spy.memory()');
    const before = await memory();
    await page.run(`(${HIDE})(true)`);
    await page.run('globalThis.realFrame = requestAnimationFrame, globalThis.requestAnimationFrame = (call) => (globalThis.waiting = call, 0)');
    await sleep(15_000);
    const hidden = (await page.state()).net!;
    check(hidden.isReady && hidden.peers.length <= 1, 'спрятанная вкладка остаётся на связи', hidden);
    await page.run('globalThis.requestAnimationFrame = realFrame, requestAnimationFrame(waiting)');
    await page.run(`(${HIDE})(false)`);
    await sleep(1500);
    check((await page.state()).net!.isReady, 'вернулась: связь та же', [before, await memory()]);

    server.close();
    check(await page.wait('обрыв', 15_000, ({ net }) => !net!.isReady), 'сервер закрылся: игра это видит');
    const at = await page.state();
    await page.press('KeyS', 1500);
    const moved = await page.state();
    await page.shot('meet-5-alone');
    check(Math.hypot(moved.x - at.x, moved.y - at.y) > 1.5, 'и по городу можно гулять дальше');
    const errors = page.errors.filter((error) => !/WebSocket/.test(error));
    check(errors.length === 0, 'страница ни на что не пожаловалась', [...new Set(errors)].slice(0, 5));
  } finally {
    await page.close();
    neighbor.close();
    server.close();
  }
};

/** Бой против ботов: сбор, самолёт, прыжок, земля, перестрелка, конец и снова сбор. */
const fight = async () => {
  const server = await startBattleServer();
  const page = await openPage(`?server=${encodeURIComponent(server.url)}&battle&q=1`);
  try {
    await page.arrive();
    await page.press('Enter');
    const on = (name: string) => (now: State) => now.battle?.screen === `Some(${name})`;
    check(await page.wait('сбор', 30_000, on('Gathering')), 'сбор начался', (await page.state()).battle);
    await page.shot('battle-1-gathering');
    await sleep(1500);
    await page.press('Enter');
    check(await page.wait('самолёт', 60_000, on('Plane')), 'самолёт летит');
    await learnMouse(page);
    await sleep(3000);
    await page.shot('battle-2-plane');
    await page.press('Space');
    check(await page.wait('прыжок', 5000, on('Air')), 'прыгает');
    await page.wait('низко', 40_000, ({ height }) => height < 150);
    await page.press('Space');
    await sleep(1500);
    await page.shot('battle-3-glider');
    check(await page.wait('земля', 120_000, on('Fight')), 'приземляется', (await page.state()).battle);
    await page.shot('battle-4-ground');

    const isOver = (now: State) => /Defeat|Victory|Over/.test(now.battle?.screen ?? '');
    for (let attempt = 0; attempt < 4 && !(await page.state()).gun && !isOver(await page.state()); attempt++) {
      const now = await page.state();
      const near = now.crates.filter(({ isWeapon }) => isWeapon).sort((one, two) => Math.hypot(one.x - now.x, one.y - now.y) - Math.hypot(two.x - now.x, two.y - now.y))[attempt];
      if (!near) break;
      await page.walk(near.x, near.y, 1.5, 45_000);
      await page.press('KeyE', 900);
      await sleep(500);
    }
    console.log('    оружие', JSON.stringify((await page.state()).gun), 'здоровье', (await page.state()).health);
    await page.shot('battle-5-armed');
    const nearest = async () => {
      const now = await page.state();
      const alive = (now.net?.peers ?? []).filter(({ health, mode }) => health > 0 && mode === 'Walk');
      return alive.sort((one, two) => Math.hypot(one.x - now.x, one.y - now.y) - Math.hypot(two.x - now.x, two.y - now.y))[0] ?? null;
    };
    if ((await page.state()).gun) await shootUntil(page, nearest, async () => isOver(await page.state()), 90_000);
    const isDone = await page.wait('конец боя', 300_000, isOver);
    await sleep(1500);
    await page.shot('battle-6-result');
    const result = await page.state();
    check(isDone && (result.battle?.place ?? 0) >= 1, 'бой кончился, место названо', [result.battle, result.net?.kills]);
    await page.press('Space');
    await sleep(2500);
    await page.shot('battle-7-watch');
    await page.wait('общий конец', 200_000, ({ battle }) => battle?.phase === 'Some(Over)');
    await page.press('Enter');
    check(await page.wait('новый сбор', 30_000, (now) => on('Gathering')(now) && now.health === 100), 'и снова сбор');
    page.complain();
  } finally {
    await page.close();
    server.close();
  }
};

/** Сервера нет, видеокарты нет, WebGPU нет, файлы не приезжают. */
const refuse = async () => {
  const words = (page: Page) => page.run<string>("document.getElementById('reason').textContent");
  const noServer = await openPage('?server=ws://127.0.0.1:9/play&q=0&at=52,-60,318');
  try {
    await play(noServer);
    const before = await noServer.state();
    await noServer.press('KeyW', 1500);
    const after = await noServer.state();
    await noServer.shot('refusal-1-no-server');
    check(Math.hypot(after.x - before.x, after.y - before.y) > 1.5 && after.net?.isReady === false, 'без сервера игра идёт');
  } finally {
    await noServer.close();
  }
  for (const [name, source] of [
    ['no-webgpu', "Object.defineProperty(Navigator.prototype, 'gpu', { get: () => undefined });"],
    ['no-adapter', 'GPU.prototype.requestAdapter = async () => null;'],
    ['no-city', "const real = fetch; globalThis.fetch = (path, ...rest) => String(path).includes('city.bin') ? Promise.reject(Error('нет сети')) : real(path, ...rest);"],
  ]) {
    const page = await openPage('?server=', source);
    try {
      await page.until("document.body?.className === 'failed'", 60_000, 'отказ');
      await page.shot(`refusal-${name}`);
      check((await words(page)).length > 20, `${name}: страница объясняет`, await words(page));
    } catch (error) {
      check(false, `${name}: ${String(error)}`);
    } finally {
      await page.close();
    }
  }
};

const plans = { city: walkCity, meet, battle: fight, refusal: refuse } as Record<string, () => Promise<void>>;
for (const name of chosen.length ? chosen : scenarios) {
  console.log(`— ${name}`);
  await plans[name]?.();
}
site.close();
if (failures) console.log(`Не сошлось: ${failures}`);
process.exitCode = failures ? 1 : 0;
