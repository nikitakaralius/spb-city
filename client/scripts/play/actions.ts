import { mkdirSync, writeFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

import { parseHold } from './steps.ts';
import type { Browser } from './browser.ts';

const SHOTS = new URL('../../.shots/', import.meta.url);
const WORLD_TIME = 30_000;
const LONG_TIME = 90_000;

const STATE = `(() => {
  const { player, playerCar, mode, streetAt } = __spb;
  const round = (value) => Math.round(value * 100) / 100;
  const inCar = mode === 'car';
  const { carState } = playerCar;
  const at = inCar ? carState : player;
  const gun = globalThis.__parts?.weapon;
  return {
    mode, x: round(at.x), y: round(at.y), yaw: round(((inCar ? carState.a : player.yaw) * 180) / Math.PI),
    street: streetAt(at.x, at.y) || null,
    ...(inCar && { car: carState.vehicleProfile?.id, speed: round(carState.speed), sideSpeed: round(carState.sideSpeed), gear: carState.gear }),
    ...(gun?.state.name && { gun: gun.state.name, ammo: gun.ammo[gun.state.name], aiming: gun.aiming }),
    page: document.body.className,
  };
})()`;

/** Что делает каждый шаг. Игра уже открыта, заставка снята. */
export const createActions = (browser: Browser, say: (text: string) => void): Record<string, (value: string) => Promise<unknown>> => {
  const { run, until } = browser;
  const text = JSON.stringify;
  const keyboard = (type: 'keydown' | 'keyup', code: string) => run(`document.body.dispatchEvent(new KeyboardEvent('${type}', { code: ${text(code)}, key: ${text(code)}, bubbles: true })), 0`);
  const mouse = (type: 'mousedown' | 'mouseup', button: number) => run(`document.body.dispatchEvent(new MouseEvent('${type}', { button: ${button}, bubbles: true })), 0`);
  const all = async (type: 'keydown' | 'keyup', keys: string[]) => {
    for (const key of keys) await keyboard(type, key);
  };
  const tap = async (code: string) => {
    await keyboard('keydown', code);
    await sleep(60);
    await keyboard('keyup', code);
  };
  const needWeapon = async () => {
    if (!(await run('Boolean(globalThis.__parts?.weapon)'))) throw Error('Оружие доступно проверке только в игре на своём компьютере');
  };

  return {
    async at(value) {
      const [x, y, yaw = 0] = value.split(',').map(Number);
      await run(`__spb.placePlayer(${x}, ${y}, ${yaw}), 0`);
      await until(`__spb.areTilesReady(${x}, ${y}, 300, 150)`, WORLD_TIME, `город вокруг ${x}, ${y}`);
      await sleep(1500);
    },
    look(value) {
      const [yaw, pitch = 0] = value.split(',').map((angle) => (Number(angle) * Math.PI) / 180);
      return run(`Object.assign(__spb.player, { yaw: ${yaw}, pitch: ${pitch} }), 0`);
    },
    async time(value) {
      if (!(await run(`${text(value)} in __spb.timeOfDayPresets`))) throw Error(`Нет такого времени: ${value}. Есть: ${await run('Object.keys(__spb.timeOfDayPresets).join(", ")')}`);
      await run(`__spb.setTime(${text(value)}), 0`);
      await sleep(3000);
    },
    async weather(value) {
      await run(`__spb.setWeather(${text(value)}), 0`);
      await sleep(3000);
    },
    async car(value) {
      if (value) await run(`document.querySelector('[data-car=' + ${text(value)} + ']').click(), 0`);
      // Первая F зовёт машину и показывает, где она, вторая сажает того, кто стоит рядом.
      if (!(await run('Boolean(__spb.playerCar.parkedCar)'))) await tap('KeyF');
      await until('__spb.playerCar.parkedCar', WORLD_TIME, 'машина у тротуара');
      await run(`{
        const { player, playerCar: { parkedCar: { x, y, yaw } } } = __spb;
        Object.assign(player, { x: x - Math.cos(yaw) * 1.9, y: y + Math.sin(yaw) * 1.9 });
      } 0`);
      await sleep(1200);
      await tap('KeyF');
      await until("__spb.mode === 'car' && __spb.playerCar.isReady", WORLD_TIME, 'посадка в машину');
      await sleep(1000);
    },
    async gun(value) {
      await needWeapon();
      if (!(await run(`${text(value)} in __parts.weapon.weapons`))) throw Error(`Нет такого оружия: ${value}. Есть: ${await run('Object.keys(__parts.weapon.weapons).join(", ")')}`);
      await run(`{
        const { weapon } = __parts;
        if (!weapon.arsenal.has(${text(value)})) weapon.arsenal.take(${text(value)}, weapon.state.name);
        if (weapon.state.name !== ${text(value)}) weapon.select(${text(value)});
      } 0`);
      await sleep(1000);
    },
    async fit(value) {
      await needWeapon();
      const [slot, option] = value.split('=');
      const choice = `__parts.weapon.modules.rack(__parts.weapon.state.name)`;
      if (!(await run(`Boolean(${choice}?.[${text(slot)}]?.options.some(({ name }) => name === ${text(option)}))`)))
        throw Error(`Не поставить ${value}. Есть: ${await run(`Object.entries(${choice}).map(([slot, { options }]) => slot + '=' + options.map(({ name }) => name).join('|')).join(', ')`)}`);
      await run(`__parts.weapon.modules.fit(__parts.weapon.state.name, ${text(slot)}, ${text(option)}), 0`);
      await sleep(400);
    },
    key: tap,
    async hold(value) {
      const { keys, duration } = parseHold(value);
      await all('keydown', keys);
      await sleep(duration);
      await all('keyup', keys);
    },
    down: (value) => all('keydown', value.split('+')),
    up: (value) => all('keyup', value.split('+')),
    async fire(value) {
      await mouse('mousedown', 0);
      await sleep(Number(value));
      await mouse('mouseup', 0);
    },
    async aim(value) {
      await mouse(value === 'off' ? 'mouseup' : 'mousedown', 2);
      await sleep(600);
    },
    click: browser.click,
    until: (value) => until(`document.querySelector(${text(value)})`, LONG_TIME, value),
    wait: (value) => sleep(Number(value)),
    async snap(value) {
      mkdirSync(SHOTS, { recursive: true });
      const file = new URL(`${value.replace(/[^\p{L}\p{N}_-]/gu, '-')}.jpg`, SHOTS);
      writeFileSync(file, await browser.snap());
      say(`снимок ${fileURLToPath(file)}`);
    },
    state: async () => say(JSON.stringify(await run(STATE))),
    js: async (value) => say(JSON.stringify(await run(value)) ?? 'undefined'),
  };
};
