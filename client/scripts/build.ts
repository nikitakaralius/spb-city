import { createHash } from 'node:crypto';
import { copyFileSync, cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { deflateRawSync } from 'node:zlib';

import { transform } from 'esbuild';

import { bytes as raceWasm } from './race-wasm.ts';
import { writeRaceData } from './race-data.ts';
import { bundlePage, bundleTranslator, bundleWorker } from './bundle.ts';
import { buildEngine } from './engine.ts';
import type { Loader } from 'esbuild';

const root = new URL('../', import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root));

/** Архив: длина каждого файла по четыре байта, затем сами сжатые файлы. */
const pack = (...files: Uint8Array[]) => {
  const parts = files.map((file) => deflateRawSync(file, { level: 9 }));
  const header = Buffer.alloc(files.length * 4);
  parts.forEach((part, index) => header.writeUInt32LE(part.length, index * 4));
  return Buffer.concat([header, ...parts]);
};

const fill = (template: string, values: Record<string, string | number>) =>
  template.replace(/\{\{([\w.]+)\}\}/g, (mark, name: string) => {
    if (!(name in values)) throw new Error(`Нечем заполнить ${mark}`);
    return values[name] as string;
  });

const minify = async (path: string, loader: Loader) => (await transform(read(path).toString('utf8'), { loader, minify: true, target: 'es2022' })).code.trim();

const [page, worker, styles, loader] = await Promise.all([
  bundlePage(root),
  bundleWorker(root),
  minify('page/styles.css', 'css'),
  minify('page/loader.ts', 'ts'),
]);
if (worker.length < 1000) throw Error('Empty city worker');
const base = read('data/city.bin');
if (createHash('sha256').update(base).digest('hex') !== '16bca3eec90a61d927ba6ff27b4b0d50d160183e5c655c0d85215d9b4364721c')
  throw Error('Revalidate city road and building IDs before enabling extensions');

/** Файл с отпечатком в имени: браузер хранит его, пока он не поменяется. */
const describe = (title: string, bytes: Buffer) => {
  const sha256 = createHash('sha256').update(bytes).digest('hex');
  return { name: `${title}-${sha256.slice(0, 10)}.bin`, size: bytes.length, sha256, bytes };
};
const archives = {
  app: describe('app', pack(page, worker)),
  spb: describe('spb', pack(Buffer.concat([base, read('data/roads/routes.json')]))),
};
const list = Object.fromEntries(Object.entries(archives).map(([key, { bytes: _, ...about }]) => [key, about]));
const engineFiles = { ...buildEngine(), 'translator.js': await bundleTranslator(root) };
const engineHash = createHash('sha256');
for (const bytes of Object.values(engineFiles)) engineHash.update(bytes);
const engine = `engine-${engineHash.digest('hex').slice(0, 10)}`;
const template = read('page/index.html').toString('utf8');
const build = createHash('sha256').update(JSON.stringify([template, styles, loader, list, engine])).digest('hex').slice(0, 10);
const html = fill(template, {
  build,
  engine,
  styles,
  loader: fill(loader, { archives: JSON.stringify(list).replaceAll('"', '\\"') }),
});

const dist = new URL('dist/', root);
rmSync(dist, { recursive: true, force: true });
mkdirSync(dist);
writeFileSync(new URL('index.html', dist), html);
writeFileSync(new URL('version.json', dist), JSON.stringify({ build }));
for (const { name, bytes } of Object.values(archives)) writeFileSync(new URL(name, dist), bytes);
for (const file of ['hero-22073f62.webp', 'hero-p-43266833.webp', 'manifest.webmanifest', 'icon-192.png', 'icon-512.png', 'icon-full-512.png'])
  copyFileSync(new URL(`page/${file}`, root), new URL(file, dist));
cpSync(new URL('sounds/', root), new URL('sounds/', dist), { recursive: true });
copyFileSync(new URL('../licenses/randomation-vehicle-physics.txt', root), new URL('randomation-vehicle-physics.LICENSE.txt', dist));

for (const name of ['drift-gang', 'vehicles', 'roads'])
  copyFileSync(new URL('../licenses/' + name + '.txt', root), new URL(name + '.LICENSE.txt', dist));
copyFileSync(new URL('data/facades/credits.json', root), new URL('facades.json', dist));
mkdirSync(new URL(`${engine}/`, dist));
for (const [name, bytes] of Object.entries(engineFiles)) writeFileSync(new URL(`${engine}/${name}`, dist), bytes);
writeRaceData(dist);
writeFileSync(new URL('race.wasm', dist), raceWasm);

for (const { name, size } of Object.values(archives)) console.log(`dist/${name}: ${(size / 1e6).toFixed(2)} МБ`);
