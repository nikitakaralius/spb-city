import { loadRenderer } from './renderer.ts';
import type { Probe } from './renderer.ts';
import { runBench } from './bench.ts';
import { openGame } from './game.ts';
import { unpack } from './load.ts';
import { MOODS } from './moods.ts';
import { createReport } from './report.ts';
import { createWalk } from './walk.ts';

const find = <T extends Element>(selector: string) => document.querySelector<T>(selector)!;
const canvas = find<HTMLCanvasElement>('#screen');
const status = find('#status');
const button = find<HTMLButtonElement>('#start');
const culling = find<HTMLInputElement>('#culling');
const say = (text: string) => void (status.textContent = text);

/** Где лежит игра: рядом, на том же сайте, иначе в неё не заглянуть. */
const GAME = new URL(`${document.documentElement.dataset.game}?q=0&fix=1`, location.href).href;
const START = { x: 300, y: -349, height: 2.05, yaw: 1.81, pitch: 0.05 };

const gpuName = () => {
  const gl = document.createElement('canvas').getContext('webgl2', { powerPreference: 'high-performance' });
  const info = gl?.getExtension('WEBGL_debug_renderer_info');
  return String((info && gl?.getParameter(info.UNMASKED_RENDERER_WEBGL)) ?? 'неизвестна');
};
const browserName = () => navigator.userAgent.match(/(YaBrowser|OPR|Edg|Firefox|Chrome|Version)\/\d+/g)?.at(-1) ?? navigator.userAgent;

const fit = (probe: Probe) => {
  const [width, height] = [innerWidth, innerHeight].map((side) => Math.round(side * Math.min(devicePixelRatio, 1.5))) as [number, number];
  if (canvas.width !== width || canvas.height !== height) probe.resize(width, height);
};

const load = async () => {
  if (!navigator.gpu) throw Error('В этом браузере нет WebGPU. Открой в свежем Chrome или Edge.');
  const [city, materials, renderer] = await Promise.all([
    unpack('city.bin.gz', (share) => say(`Качаю кусок Невского: ${Math.round(share * 100)} %`)),
    fetch('materials.json').then((response) => response.text()),
    loadRenderer(),
  ]);
  say('Готовлю видеокарту');
  const probe = await renderer.create(canvas, new Uint8Array(city), materials);
  fit(probe);
  probe.draw(START.x, START.y, START.height, START.yaw, START.pitch);
  await probe.finish();
  return probe;
};

const showReport = (report: ReturnType<typeof createReport>) => {
  find('#verdict').textContent = report.verdict;
  find('#rows').replaceChildren(
    ...report.rows.map(({ title, game, probe, culled }) => {
      const row = document.createElement('tr');
      const name = Object.assign(document.createElement('th'), { textContent: title, scope: 'row' });
      row.append(name, ...[game, probe, culled].map((textContent) => Object.assign(document.createElement('td'), { textContent })));
      return row;
    }),
  );
  find('#about').textContent = report.about.join('\n');
  find<HTMLButtonElement>('#copy').onclick = async ({ currentTarget }) => {
    await navigator.clipboard.writeText(report.text);
    (currentTarget as HTMLButtonElement).textContent = 'Скопировано';
  };
  find<HTMLDialogElement>('#report').showModal();
};

const addMoods = (probe: Probe) => {
  const choices = MOODS.map(({ name, title }, i) => {
    const input = Object.assign(document.createElement('input'), { type: 'radio', name: 'mood', value: name, checked: i === 0 });
    const label = document.createElement('label');
    label.append(input, title);
    return label;
  });
  const choose = () => probe.mood(find<HTMLInputElement>('[name=mood]:checked').value);
  const group = find('#moods');
  group.append(...choices);
  group.addEventListener('change', choose);
  return choose;
};

const start = async () => {
  const probe = await load();
  const firstFrame = performance.now();
  const walk = createWalk(canvas, START);
  const showMood = addMoods(probe);
  let isMeasuring = false;
  let last = firstFrame;
  const step = (now: number) => {
    if (!isMeasuring) {
      fit(probe);
      probe.cull(culling.checked);
      const seconds = Math.min(0.1, Math.max(0, now - last) / 1000);
      const { x, y, height, yaw, pitch } = walk(seconds);
      probe.advance(seconds);
      probe.draw(x, y, height, yaw, pitch);
    }
    last = now;
    requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
  say('');
  button.disabled = false;

  button.addEventListener('click', async () => {
    const frame = Object.assign(document.createElement('iframe'), { title: 'Игра для замера' });
    button.disabled = isMeasuring = true;
    say('Открываю игру, это до минуты');
    document.body.append(frame);
    try {
      const results = await runBench(probe, await openGame(frame, GAME), say);
      const report = createReport(results, { gpu: gpuName(), browser: browserName(), size: `${canvas.width} на ${canvas.height}`, firstFrame });
      say('');
      showReport(report);
      document.documentElement.dataset.report = report.text;
    } catch (error) {
      say(`Замер не вышел. ${(error as Error).message}`);
      document.documentElement.dataset.report = String((error as Error).stack);
    } finally {
      frame.remove();
      showMood();
      button.disabled = isMeasuring = false;
    }
  });
};

start().catch((error: Error) => {
  say(error.message);
  document.documentElement.dataset.report = String(error.stack);
});
