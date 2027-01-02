/** Отпечаток вызовов холста, которыми рисуют картинки ткани: node --import ./client/scripts/wgsl-hook.ts game/tools/cloth-atlas-reference.ts */
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import { paintClothAtlas } from '../../client/src/engine/page/props/cloth/atlas.ts';

const source = readFileSync(new URL('../../client/scripts/worker-in-node.ts', import.meta.url), 'utf8');
const body = source.match(/^class FakeCanvas \{.*?^\}/ms)![0];
const FakeCanvas = new Function(`${stripTypeScriptTypes(body)}; return FakeCanvas;`)();

let context: any;
const element = { width: 0, height: 0, getContext: () => (context = new FakeCanvas(element.width, element.height).getContext('2d')) };
(globalThis as any).document = { createElement: () => element };
const steps = [...paintClothAtlas()].length;
const { data } = context.getImageData(0, 0, element.width, element.height);
const print = createHash('md5').update(Buffer.from(data.buffer)).digest('hex');
writeFileSync(new URL('../crates/world/tests/cloth_atlas.json', import.meta.url), `${JSON.stringify({ steps, size: data.length, print })}\n`);
console.log(steps, data.length, print);
