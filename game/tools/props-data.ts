/** Переводит таблицы предметов из client/ в файлы, которые берёт ящик city: crates/city/data. */
import { readFileSync, writeFileSync } from 'node:fs';
import { encodedFencesPacked } from '../../client/src/engine/worker/props/fences.data.ts';

const save = (name: string, text: string) => writeFileSync(new URL(`../crates/city/data/${name}`, import.meta.url), text);

save('fences.txt', encodedFencesPacked);

// таблица мест не вынесена из модуля, поэтому берётся из текста
const source = readFileSync(new URL('../../client/src/engine/worker/props/sidewalk-furniture.ts', import.meta.url), 'utf8');
const table = source.match(/const cafeSites = \[([^\]]*)\]/)![1];
const numbers = table.split(',').map((value) => value.trim()).filter(Boolean).map(Number);
if (numbers.length % 4 || numbers.some((value) => !Number.isInteger(value))) throw new Error('таблица кафе разобралась неверно');
save('cafes.txt', Array.from({ length: numbers.length / 4 }, (_, i) => numbers.slice(i * 4, i * 4 + 4).join(' ')).join('\n') + '\n');
console.log(`оград: ${encodedFencesPacked.length} знаков, кафе: ${numbers.length / 4}`);
