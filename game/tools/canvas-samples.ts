/**
 * Снимает, как старая игра рисует на холсте: список вызовов и пиксели Chrome. Игру не запускает, окна не открывает.
 * node game/tools/canvas-samples.ts
 * Потом: cargo run --release -p canvas --example compare
 */
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { build } from '../../client/node_modules/esbuild/lib/main.js';
import { openBrowser } from '../../client/scripts/play/browser.ts';

interface Sample {
  name: string;
  width: number;
  height: number;
  calls: unknown[][];
  pixels: string;
}

const folder = new URL('../reference/canvas/', import.meta.url);
const { outputFiles } = await build({
  entryPoints: [fileURLToPath(new URL('canvas-samples/page.ts', import.meta.url))],
  bundle: true,
  format: 'iife',
  globalName: 'samples',
  target: 'es2022',
  write: false,
  nodePaths: [fileURLToPath(new URL('../../client/node_modules', import.meta.url))],
});
const browser = await openBrowser();
try {
  await browser.run(`${outputFiles[0].text}; globalThis.samples = samples; 0`);
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  for (const name of await browser.run<string[]>('samples.names')) {
    const { pixels, ...sample } = await browser.run<Sample>(`samples.take(${JSON.stringify(name)})`);
    writeFileSync(new URL(`${name}.json`, folder), JSON.stringify(sample));
    writeFileSync(new URL(`${name}.rgba`, folder), Buffer.from(pixels, 'base64'));
    console.log(name, `${sample.width}x${sample.height}`, `вызовов ${sample.calls.length}`);
  }
} finally {
  await browser.close();
}
