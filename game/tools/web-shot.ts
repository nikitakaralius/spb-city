/**
 * Открывает собранную web.sh игру в Chrome без окна и без звука и снимает её.
 * node tools/web-shot.ts кадр.jpg '?at=52,-60,318&t=day&q=2' [что нажать после загрузки: KeyW:1000 click Look:300 ждать:2000 …]
 * Нажатия: КодКлавиши[:сколько держать, мс]; click[:x,y]; look:dx,dy; wait:мс; shot:файл.
 */
import { writeFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';

import { openBrowser } from '../../client/scripts/play/browser.ts';
import { serve } from './web-serve.ts';

const [path, query = '', ...steps] = process.argv.slice(2);
const server = await serve(0);
const browser = await openBrowser({ phone: process.argv.includes('phone') });
const { send, run } = browser;
await send('Emulation.setFocusEmulationEnabled', { enabled: true });
const mouse = (type: string, x: number, y: number, more = {}) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1, ...more });
const act = async (step: string) => {
  const [name, value = ''] = step.split(/:(.*)/);
  const [x = 640, y = 360] = value.split(',').filter(Boolean).map(Number);
  if (name === 'phone') return;
  if (name === 'wait') return sleep(x);
  if (name === 'shot') return writeFileSync(value, await browser.snap());
  if (name === 'look') return mouse('mouseMoved', 640 + x, 360 + y, { button: 'none' });
  if (name === 'run') return console.log(JSON.stringify(await run(value)));
  if (name === 'click') {
    await mouse('mouseMoved', x, y, { button: 'none' });
    await mouse('mousePressed', x, y);
    await sleep(50);
    return mouse('mouseReleased', x, y);
  }
  const key = { code: name, key: name.replace(/^Key/, '').toLowerCase() };
  await send('Input.dispatchKeyEvent', { type: 'keyDown', ...key });
  await sleep(Number(value) || 50);
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...key });
};
try {
  const started = Date.now();
  await browser.go(`http://localhost:${server.port}/${query}`);
  await browser.until("document.body?.className === 'open' || document.body?.className === 'failed'", 120_000, 'первый кадр');
  console.log(`первый кадр через ${Date.now() - started} мс`);
  await browser.until("document.body.className === 'failed' || document.documentElement.dataset.left === '0'", 180_000, 'город').catch(async (error) =>
    console.error(error.message, 'осталось', await run('document.documentElement.dataset.left')),
  );
  console.log(`город через ${Date.now() - started} мс`);
  await sleep(1500);
  for (const step of steps) await act(step);
  writeFileSync(path, await browser.snap());
  const reason = await run<string>("document.getElementById('reason').textContent");
  if (reason) console.error(`Страница сдалась: ${reason}`);
  const errors = [...new Set(browser.errors)];
  for (const error of errors.slice(0, 20)) console.error(error.slice(0, 1500));
  if (reason || errors.length) process.exitCode = 1;
} finally {
  await browser.close();
  server.close();
}
