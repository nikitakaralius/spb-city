/**
 * Сколько памяти занимает страница: node tools/web-memory.ts [old] ['?at=52,-60,318&t=day&q=2'].
 * old открывает старую игру из client/dist, иначе собранную web.sh.
 */
import { execFileSync } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';

import { openBrowser } from '../../client/scripts/play/browser.ts';

const isOld = process.argv.includes('old');
const query = process.argv.slice(2).find((word) => word.startsWith('?')) ?? '?at=52,-60,318&t=day&q=2';
const { serve } = (await import(isOld ? '../../client/scripts/serve.ts' : './web-serve.ts')) as typeof import('./web-serve.ts');
const site = await serve(0);

interface Process { pid: number; parent: number; kind: string }
const processes = () =>
  execFileSync('ps', ['-axo', 'pid=,ppid=,command='], { encoding: 'utf8', maxBuffer: 1e8 })
    .split('\n')
    .map((line) => /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(line))
    .filter((found) => found !== null)
    .filter(([, , , command]) => command.includes('Chrome'))
    .map(([, pid, parent, command]): Process => ({ pid: Number(pid), parent: Number(parent), kind: /--type=(\S+)/.exec(command)?.[1] ?? 'browser' }));
/** Сколько процесс занял на самом деле, вместе с вытесненным, МБ. */
const footprint = (pid: number) => {
  try {
    const [, size, unit] = /Footprint: ([\d.]+) (KB|MB|GB)/.exec(execFileSync('footprint', [String(pid)], { encoding: 'utf8', stdio: 'pipe' }))!;
    return Number(size) * { KB: 0.001, MB: 1, GB: 1000 }[unit]!;
  } catch {
    // процесс успел закрыться
    return 0;
  }
};
const measure = () => {
  const all = processes();
  const main = all.find(({ parent, kind }) => parent === process.pid && kind === 'browser')!;
  const sums: Record<string, number> = {};
  for (const { pid, kind } of all.filter(({ parent }) => parent === main.pid)) sums[kind] = Math.round((sums[kind] ?? 0) + footprint(pid));
  return sums;
};

/** Память wasm страницы и всех её воркеров. */
const WATCH = `
globalThis.crew = 0;
globalThis.Worker = class extends Worker { constructor(...words) { super(...words); crew++; } terminate() { crew--; super.terminate(); } };
globalThis.crews = {};
new BroadcastChannel('memory').onmessage = ({ data: [name, size] }) => (crews[name] = Math.round(size / 1e6));
globalThis.grown = [];
for (const name of ['instantiate', 'instantiateStreaming']) {
  const real = WebAssembly[name];
  WebAssembly[name] = async (...words) => {
    const made = await real.apply(WebAssembly, words);
    const { memory } = (made.instance ?? made).exports;
    if (memory) grown.push(memory);
    return made;
  };
}`;
const browser = await openBrowser();
try {
  await browser.send('Emulation.setFocusEmulationEnabled', { enabled: true });
  await browser.send('Page.addScriptToEvaluateOnNewDocument', { source: WATCH });
  await browser.go(`http://localhost:${site.port}/${query}${isOld ? '&noscenes' : ''}&server=`);
  const tell = async (when: string) => {
    const wasm = await browser.run<number[]>('grown.map(({ buffer }) => Math.round(buffer.byteLength / 1e6))');
    const heap = await browser.run<number>('Math.round(performance.memory.usedJSHeapSize / 1e6)');
    console.log(when, JSON.stringify({ ...measure(), wasm, heap, workers: await browser.run('crew'), crews: await browser.run('crews') }));
  };
  const key = async (code: string, name: string, time: number) => {
    await browser.send('Input.dispatchKeyEvent', { type: 'keyDown', code, key: name });
    await sleep(time);
    await browser.send('Input.dispatchKeyEvent', { type: 'keyUp', code, key: name });
  };
  if (!isOld) await browser.until("document.documentElement.dataset.left === '0'", 180_000, 'город');
  await sleep(isOld ? 20_000 : 5000);
  await tell('начальный экран');
  await key('Enter', 'Enter', 60);
  await sleep(15_000);
  await tell('в городе       ');
  await key('ArrowUp', 'ArrowUp', 30_000);
  await sleep(3000);
  await tell('прошёл 30 с    ');
} finally {
  await browser.close();
  site.close();
}
