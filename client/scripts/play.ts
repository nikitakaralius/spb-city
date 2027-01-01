import { spawnSync } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

import { createActions } from './play/actions.ts';
import { startBattleServer } from './play/battle-server.ts';
import { openBrowser } from './play/browser.ts';
import { parsePlan, STEPS } from './play/steps.ts';
import type { Plan } from './play/steps.ts';

const HELP = `Открывает игру в Chrome без окна, выполняет шаги по порядку и закрывает всё за собой.

    npm run play -- at:-443,265,320 snap:мост car hold:KeyW,3000 state snap:поездка

Шаги:
${Object.entries(STEPS).map(([name, { sample, about }]) => `    ${(sample ? `${name}:${sample}` : name).padEnd(26)}${about}`).join('\n')}

Настройки:
    --battle                  бой со своим сервером, сбор идёт 15 секунд
    --phone                   экран и касания телефона
    --no-build                не пересобирать игру
    --query=gs=1              добавить к ссылке
    --url=https://…           проверить другой адрес, например сайт. Без других игроков, оружие не выдать
    --limit=120               не дольше стольких секунд

Код ответа 1: шаг не удался или в консоли страницы была ошибка.`;

const say = (text: string) => console.log(text);

const openGame = async ({ options: { battle, phone, build, url, query } }: Plan, cleanup: (() => unknown)[]) => {
  let address = url;
  let server = '';
  if (!address) {
    if (build && spawnSync(process.execPath, [fileURLToPath(new URL('./build.ts', import.meta.url))], { stdio: ['ignore', 'ignore', 'inherit'] }).status) throw Error('Игра не собралась');
    const { serve } = await import('./serve.ts');
    const site = await serve(0);
    cleanup.push(site.close);
    address = `http://localhost:${site.port}/`;
    if (battle) {
      const fight = await startBattleServer();
      cleanup.push(fight.close);
      server = fight.url;
    }
  }
  const browser = await openBrowser({ phone });
  cleanup.push(browser.close);
  const extra = [battle && 'battle', `server=${server}`, query].filter(Boolean).join('&');
  await browser.go(`${address}${extra && (address.includes('?') ? '&' : '?')}${extra}`);
  await browser.until("document.getElementById('start')?.classList.contains('ready')", 60_000, 'игра загрузилась');
  await browser.run("document.getElementById('go').click(), 0");
  await sleep(1200);
  // Без окна браузер не отдаёт мышь странице, а без неё игра не слушает кнопки.
  await browser.run("Object.defineProperty(document, 'pointerLockElement', { value: document.body, configurable: true }), 0");
  return browser;
};

const play = async (plan: Plan) => {
  const cleanup: (() => unknown)[] = [];
  const close = async () => {
    for (const undo of cleanup.splice(0).reverse()) await undo();
  };
  const stop = (reason: string) => close().finally(() => {
    console.error(reason);
    process.exit(1);
  });
  process.once('SIGINT', () => stop('Остановлено'));
  process.once('SIGTERM', () => stop('Остановлено'));
  const timer = setTimeout(() => stop(`Не уложились в ${plan.options.limit} с, время задаёт --limit`), plan.options.limit * 1000);

  let failed = false;
  try {
    const browser = await openGame(plan, cleanup);
    const actions = createActions(browser, say);
    for (const { name, value } of plan.steps) {
      try {
        await actions[name](value);
      } catch (error) {
        failed = true;
        console.error(`✗ ${name}${value && `:${value}`}: ${(error as Error).message}`);
        await actions.snap('сбой');
        break;
      }
    }
    for (const error of new Set(browser.errors)) console.error(`ошибка на странице: ${error}`);
    failed ||= browser.errors.length > 0;
  } catch (error) {
    failed = true;
    console.error(`✗ ${(error as Error).message}`);
  } finally {
    clearTimeout(timer);
    await close();
  }
  say(failed ? '✗ есть ошибки' : '✓ без ошибок');
  process.exit(Number(failed));
};

const words = process.argv.slice(2);
if (!words.length || words.includes('--help')) say(HELP);
else {
  try {
    await play(parsePlan(words));
  } catch (error) {
    console.error((error as Error).message);
    process.exit(1);
  }
}
