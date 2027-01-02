/** Переносит изгороди, статуи и скамейки Летнего сада из исходника старой игры в crates/city/data/summer-garden-layout.json. */
import { readFileSync, writeFileSync } from 'node:fs';

const source = readFileSync(new URL('../../client/src/engine/worker/landmarks/central-sights.ts', import.meta.url), 'utf8');
const table = (name: string): number[] => {
  const found = source.match(new RegExp(`const SUMMER_GARDEN_${name}_DATA = (\\[[^\\]]*\\]);`));
  if (!found) {
    throw new Error(`нет таблицы ${name}`);
  }
  return JSON.parse(found[1].replace(/,\s*\]/, ']'));
};
const points = (name: string) => {
  const numbers = table(name);
  return Array.from({ length: numbers.length / 2 }, (_, i) => [numbers[i * 2] / 10, numbers[i * 2 + 1] / 10]);
};
const layout = {
  outline: points('OUTLINE'),
  hedge_beds: table('HEDGE'),
  statues: points('STATUE'),
  busts: points('BUST'),
  benches: points('BENCH'),
};
writeFileSync(new URL('../crates/city/data/summer-garden-layout.json', import.meta.url), `${JSON.stringify(layout)}\n`);
