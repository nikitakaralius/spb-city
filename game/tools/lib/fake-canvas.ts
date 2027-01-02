/** Холст для сверки из client/scripts/worker-in-node.ts: вместо рисования мешает вызовы в число. */
import { readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';

const source = readFileSync(new URL('../../../client/scripts/worker-in-node.ts', import.meta.url), 'utf8');
const body = source.match(/^class FakeCanvas \{.*?^\}/ms)![0];

export const FakeCanvas = new Function(`${stripTypeScriptTypes(body)}; return FakeCanvas;`)() as new (width: number, height: number) => OffscreenCanvas;
