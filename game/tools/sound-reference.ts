/**
 * Записывает, как звучала старая игра: её же код считает звук в память в Chrome без окна и без колонок.
 * node game/tools/sound-reference.ts [сцена…]
 * Целиком звук ложится в game/reference/sound, громкость по кускам в crates/sound/tests/chrome.json.
 * Потом: cargo run --release -p sound --example compare
 */
import { createReadStream, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { fileURLToPath } from 'node:url';
import type { AddressInfo } from 'node:net';

import { build } from '../../client/node_modules/esbuild/lib/main.js';
import { openBrowser } from '../../client/scripts/play/browser.ts';

const sounds = new URL('../../client/sounds/', import.meta.url);
const folder = new URL('../reference/sound/', import.meta.url);
const scenes = JSON.parse(readFileSync(new URL('../crates/sound/tests/scenes.json', import.meta.url), 'utf8')) as Record<string, object>;

const { outputFiles } = await build({
  entryPoints: [fileURLToPath(new URL('sound-samples/page.ts', import.meta.url))],
  bundle: true,
  format: 'iife',
  globalName: 'samples',
  target: 'es2022',
  write: false,
  nodePaths: [fileURLToPath(new URL('../../client/node_modules', import.meta.url))],
  loader: { '.glsl': 'text', '.wgsl': 'text', '.m4a': 'text' },
});

const server = createServer(({ url }, response) => {
  const file = /^\/sounds\/([\w/-]+\.(?:m4a|json))$/.exec(url ?? '')?.[1];
  if (!file) return response.setHeader('content-type', 'text/html').end('<!doctype html>');
  const path = new URL(file, sounds);
  if (!existsSync(path)) return response.writeHead(404).end();
  createReadStream(path).pipe(response);
});
await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
const address = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;

const browser = await openBrowser();
const fresh = async () => {
  await browser.go(address);
  await browser.until(`location.href === '${address}' && document.readyState === 'complete'`, 10_000);
  await browser.run(`${outputFiles[0].text}; globalThis.samples = samples; 0`);
};
const loudness = new URL('../crates/sound/tests/chrome.json', import.meta.url);
const WINDOW = 8192;
const loud: Record<string, number[][]> = existsSync(loudness) ? JSON.parse(readFileSync(loudness, 'utf8')) : {};
const measure = (bytes: Buffer) => {
  const samples = new Float32Array(Uint8Array.from(bytes).buffer);
  return Array.from({ length: samples.length / WINDOW }, (_, i) => {
    const sum = samples.subarray(i * WINDOW, (i + 1) * WINDOW).reduce((total, value) => total + value * value, 0);
    return Number(Math.sqrt(sum / WINDOW).toFixed(6));
  });
};
const save = (name: string, packed: string[]) => {
  const sides = packed.map((side) => Buffer.from(side, 'base64'));
  writeFileSync(new URL(`${name}.f32`, folder), Buffer.concat(sides));
  loud[name] = sides.map(measure);
  console.log(name);
};
try {
  mkdirSync(folder, { recursive: true });
  const wanted = process.argv.slice(2);
  const is = (name: string) => !wanted.length || wanted.includes(name);
  await fresh();
  for (const name of (await browser.run<string[]>('samples.names')).filter(is)) save(name, await browser.run(`samples.takeGraph('${name}')`));
  for (const [name, scene] of Object.entries(scenes)) {
    if (!is(name)) continue;
    await fresh();
    save(name, await browser.run(`samples.take(${JSON.stringify(scene)})`));
  }
  for (const error of browser.errors) console.error(error);
  writeFileSync(loudness, `{\n${Object.entries(loud).map(([name, sides]) => `  "${name}": ${JSON.stringify(sides)}`).join(',\n')}\n}\n`);
} finally {
  await browser.close();
  server.close();
}
