// Качает игру и город, показывает, сколько осталось, и запускает.
import init, { Luggage, play } from './spb.js';

const find = (id) => document.getElementById(id);
const sizes = JSON.parse(find('sizes').textContent);
const total = Object.values(sizes).reduce((sum, size) => sum + size, 0);
const megabytes = (bytes) => (bytes / 1e6).toFixed(1).replace('.', ',');
const TRIES = 4;
const pause = (ms) => new Promise((done) => setTimeout(done, ms));

globalThis.showFailure = (reason) => {
  if (!find('failure').hidden) return;
  document.body.className = 'failed';
  find('failure').hidden = false;
  find('reason').textContent = reason;
};

const came = {};
const count = (path, bytes) => {
  came[path] = bytes;
  const all = Object.values(came).reduce((sum, size) => sum + size, 0);
  find('bar').style.width = `${(all / total) * 100}%`;
  find('words').textContent = all < total ? `Качаю город: ${megabytes(all)} из ${megabytes(total)} МБ` : 'Открываю город';
};

/** Ответ, который по дороге считает свои байты. */
const ask = async (path) => {
  const response = await fetch(path);
  if (!response.ok) throw Error(`${path}: ответ ${response.status}`);
  let bytes = 0;
  const counter = new TransformStream({
    transform(piece, out) {
      count(path, (bytes += piece.length));
      out.enqueue(piece);
    },
  });
  return new Response(response.body.pipeThrough(counter), { headers: { 'content-type': response.headers.get('content-type') } });
};

const load = async (path, open) => {
  for (let attempt = 1; ; attempt++) {
    try {
      return await open(await ask(path));
    } catch (error) {
      if (attempt === TRIES) {
        console.error(error);
        throw Error('Город не скачался. Проверь интернет и обнови страницу');
      }
      count(path, 0);
      await pause(attempt * 1000);
    }
  }
};
const bytesOf = async (response) => new Uint8Array(await response.arrayBuffer());

const findObstacle = async () => {
  if (!navigator.gpu) return 'Игре нужен WebGPU, а этот браузер его не умеет. Открой её в свежем Chrome, Edge или Safari';
  if (!(await navigator.gpu.requestAdapter().catch(() => null)))
    return 'Браузер рисует без видеокарты. Включи в его настройках, в разделе «Система», графическое ускорение и перезапусти браузер';
  return null;
};

try {
  const obstacle = await findObstacle();
  if (obstacle) throw obstacle;
  const [module, city, routes] = await Promise.all([
    load('spb_bg.wasm', (response) => WebAssembly.compileStreaming(response)),
    load('data/city.bin', bytesOf),
    load('data/roads/routes.json', bytesOf),
  ]);
  await init({ module_or_path: module });
  const spy = await play(find('city'), new Luggage(module, city, routes));
  // на своём компьютере проверки видят, что происходит в игре: JSON.parse(spy.state())
  if (['localhost', '127.0.0.1'].includes(location.hostname)) globalThis.spy = spy;
  document.body.className = 'open';
} catch (error) {
  console.error(error);
  showFailure(String(error?.message ?? error));
}
