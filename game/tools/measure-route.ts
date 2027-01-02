/**
 * Минутный проезд по одному пути: старая игра, Rust на странице, Rust программой. Строки JSON дописывает в game/measures/route.jsonl.
 * node tools/measure-route.ts <old|web|native> <качество> <ШxВ> [время] [погода] [capped]
 * Без capped предела кадров нет ни у кого: виден запас, а не частота экрана.
 */
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { appendFileSync } from 'node:fs';
import { homedir, loadavg } from 'node:os';
import { fileURLToPath } from 'node:url';

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));
const [version, quality = '2', size = '2560x1325', time = 'day', weather = 'clear'] = process.argv.slice(2);
const isCapped = process.argv.includes('capped');
const [width, height] = size.split('x').map(Number) as [number, number];
/** Размер окна задают в точках, а на экране 4K их вдвое меньше, чем пикселей. */
const windowSize = isCapped ? `${Math.round(width / 2)}x${Math.round(height / 2)}` : size;
const program = process.env.SPB ?? `${homedir()}/Developer/spb-city-rust-agents/targets/spb-city-rust/release/spb`;

interface Lap {
  /** мс от прошлого кадра */
  times: number[];
  /** мс работы процессора в кадре */
  works: number[];
  /** мс видеокарты, если её можно спросить */
  gpu?: number[];
  sharpness: number;
  loading: number;
  memory: number;
}

const share = (values: number[], part: number) => [...values].sort((a, b) => a - b)[Math.min(values.length - 1, Math.floor(values.length * part))] ?? 0;
const spread = (values: number[]) => ({ usual: +share(values, 0.5).toFixed(2), p95: +share(values, 0.95).toFixed(2), p99: +share(values, 0.99).toFixed(2), worst: +Math.max(...values).toFixed(1) });

/** Память процессов, МБ: та же, что показывает «Мониторинг системы». */
const memoryOf = (pids: string[]) => {
  const report = execFileSync('footprint', pids.flatMap((pid) => ['-p', pid]), { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
  const sizes = [...report.matchAll(/Footprint: ([\d.]+) (KB|MB|GB)/g)].map(([, size, unit]) => Number(size) * { KB: 1 / 1024, MB: 1, GB: 1024 }[unit as 'KB' | 'MB' | 'GB']);
  return Math.round(sizes.reduce((sum, one) => sum + one, 0));
};

/** Процессы браузеров, открытых для проверок. */
const browsers = () => spawnSync('pgrep', ['-f', 'spb-play-'], { encoding: 'utf8' }).stdout.split('\n').filter(Boolean);

/** Одинаково для обеих страниц: сколько прошло между кадрами и сколько заняли их вызовы. */
const WATCH = `(() => {
  const lap = globalThis.lap = { times: [], works: [], on: false };
  const ask = requestAnimationFrame.bind(globalThis);
  let last = 0, work = 0, stamp = -1;
  globalThis.requestAnimationFrame = (call) => ask((now) => {
    const from = performance.now();
    if (now !== stamp) { if (lap.on && last) { lap.times.push(from - last); lap.works.push(work); } last = from; stamp = now; work = 0; }
    call(now);
    work += performance.now() - from;
  });
})()`;

const inBrowser = async (): Promise<Lap> => {
  if (!isCapped) process.env.CHROME = here('./uncapped-chrome.sh');
  const { openBrowser } = await import('../../client/scripts/play/browser.ts');
  const { serve } = version === 'old' ? await import('../../client/scripts/serve.ts') : await import('./web-serve.ts');
  const site = await serve(0);
  const known = browsers().length;
  const browser = await openBrowser({ size: { width, height, deviceScaleFactor: 1, mobile: false } });
  try {
    await browser.send('Emulation.setFocusEmulationEnabled', { enabled: true });
    await browser.send('Page.addScriptToEvaluateOnNewDocument', { source: WATCH });
    const started = Date.now();
    await browser.go(`http://localhost:${site.port}/?bench&noscenes&server=&q=${quality}&t=${time}&w=${weather}`);
    const [flying, done] = version === 'old'
      ? ["document.getElementById('speedtest')?.textContent.startsWith('Меряю')", "document.getElementById('speedtest')?.classList.contains('done')"]
      : ["document.documentElement.dataset.bench", "document.documentElement.dataset.bench?.startsWith('{')"];
    const loaded = version === 'old' ? "document.getElementById('start')?.classList.contains('ready')" : "document.documentElement.dataset.left === '0'";
    await browser.until(loaded, 120_000, 'город');
    const loading = (Date.now() - started) / 1000;
    await browser.until(flying, 120_000, 'старт');
    if (version === 'web') await new Promise((resolve) => setTimeout(resolve, 3100));
    await browser.run('lap.on = true, 0');
    if (process.env.SHOT) {
      await new Promise((resolve) => setTimeout(resolve, 10_000));
      (await import('node:fs')).writeFileSync(process.env.SHOT, await browser.snap());
    }
    await browser.until(done, 120_000, 'конец проезда');
    const lap = await browser.run<{ times: number[]; works: number[] }>('(lap.on = false, { times: lap.times, works: lap.works })');
    const sharpness = version === 'old' ? await browser.run<number>('__spb.qualityState.scale') : await browser.run<number>('JSON.parse(document.documentElement.dataset.bench).sharpness');
    const gpu = version === 'web' ? await browser.run<number[]>('JSON.parse(document.documentElement.dataset.bench).frames.map(({ gpu }) => gpu).filter((one) => one !== null)') : undefined;
    const memory = memoryOf(browsers());
    if (browser.errors.length) console.error(browser.errors.slice(0, 3).join('\n').slice(0, 900));
    if (known) console.error('рядом открыт ещё один такой браузер: память завышена');
    return { ...lap, gpu, sharpness, loading, memory };
  } finally {
    await browser.close();
    site.close();
  }
};

const inWindow = () =>
  new Promise<Lap>((resolve, reject) => {
    const game = spawn(program, ['--mute', '--bench', ...(isCapped ? [] : ['--hidden']), '--quality', quality, '--size', windowSize, '--time', time, '--weather', weather], { stdio: ['ignore', 'pipe', 'ignore'] });
    let out = '';
    let memory = 0;
    const watch = setInterval(() => (memory = Math.max(memory, memoryOf([String(game.pid)]))), 15_000);
    game.stdout.on('data', (piece) => (out += piece));
    game.once('exit', (code) => {
      clearInterval(watch);
      if (code) return reject(Error(`программа закрылась с кодом ${code}`));
      const { frames, sharpness, loading } = JSON.parse(out) as { frames: { time: number; work: number; gpu: number | null }[]; sharpness: number; loading: number };
      resolve({ times: frames.map(({ time }) => time), works: frames.map(({ work }) => work), gpu: frames.flatMap(({ gpu }) => gpu ?? []), sharpness, loading, memory });
    });
  });

/** За заблокированным экраном macOS показывает окна рывками: такие числа ничего не значат. */
const isLocked = () => execFileSync('ioreg', ['-n', 'Root', '-d1', '-a'], { encoding: 'utf8' }).includes('CGSSessionScreenIsLocked');
if (version === 'native' && isCapped && isLocked()) throw Error('Экран заблокирован, окно так не померить');

const load = loadavg()[0]!;
const { times, works, gpu, sharpness, loading, memory } = await (version === 'native' ? inWindow() : inBrowser());
const line = {
  date: new Date().toISOString().slice(0, 16),
  commit: execFileSync('git', ['rev-parse', '--short', 'HEAD'], { cwd: here('.'), encoding: 'utf8' }).trim(),
  version, quality: Number(quality), size, time, weather, isCapped, load: +load.toFixed(1),
  fps: +((times.length * 1000) / times.reduce((sum, one) => sum + one, 0)).toFixed(1),
  frame: spread(times), cpu: spread(works), ...(gpu?.length && { gpu: spread(gpu) }),
  over25: times.filter((one) => one > 25).length, over50: times.filter((one) => one > 50).length, frames: times.length,
  sharpness, loading: +loading.toFixed(1), memory,
};
appendFileSync(here('../measures/route.jsonl'), `${JSON.stringify(line)}\n`);
console.log(JSON.stringify(line));
process.exit(0);
