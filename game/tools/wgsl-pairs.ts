/**
 * Эталон сборщика шейдеров: каждая вершинная часть игры с каждой фрагментной, под всеми #define, которые в них встречаются.
 * Запуск из корня копии: node --import ./client/scripts/wgsl-hook.ts game/tools/wgsl-pairs.ts
 * Отпечатки файлов из client/src кладёт в crates/gpu/tests/golden/wgsl.json, его читает тест.
 * Тексты, которые игра собирает кодом (вода, машины, метро, выпечка, обработка), сверяет сразу, запуская пример compose.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { TYPES_OF, placeAll } from './wgsl-pairs/shared.ts';
import { builtTexts } from './wgsl-pairs/built-texts.ts';
import { composeShaders } from '../../client/src/engine/page/gpu/wgsl/compose.ts';

const src = new URL('../../client/src/', import.meta.url);
const golden = new URL('../crates/gpu/tests/golden/wgsl.json', import.meta.url);
const reference = new URL('../reference/', import.meta.url);

const expand = (file: URL): string =>
  readFileSync(file, 'utf8').replace(/^#include "(.+)"\n/gm, (_, path: string) => expand(new URL(path, file)));

const texts: { [name: string]: string } = {};
for (const file of readdirSync(src, { recursive: true }).map(String).sort())
  if (/\.(vert|frag)\.wgsl$/.test(file)) texts[file] = expand(new URL(file, src));

const common = {
  uniforms: expand(new URL('engine/page/shaders/common/common-uniforms.wgsl', src)),
  lib: expand(new URL('engine/page/shaders/common/common-lib.wgsl', src)),
};

const macrosOf = (text: string) => {
  const found = new Set<string>();
  for (const [, condition] of text.matchAll(/^\s*#(?:ifdef|ifndef|if|elif)\s+(.*)$/gm))
    for (const [word] of condition.matchAll(/[A-Za-z_]\w*/g)) if (word !== 'defined') found.add(word);
  return [...found].sort();
};

/** Без признаков, с каждым по одному и со всеми парами. */
const definesFor = (...sources: string[]) => {
  const macros = [...new Set(sources.flatMap(macrosOf))].sort();
  const sets = [[] as string[], ...macros.map((one) => [one]), ...macros.flatMap((one, i) => macros.slice(i + 1).map((two) => [one, two]))];
  return sets.map((set) => set.map((name) => `#define ${name}\n`).join(''));
};

const { fields, values } = placeAll();
const INTEGERS = { aP: 'i', aE: 'i', aN: 'i', iA: 'u', position: 'u' };

const composeOne = (vertex: string, fragment: string, integers: { [name: string]: string }, isSoft: boolean) => {
  try {
    const made = composeShaders(vertex, fragment, fields, integers, isSoft);
    const text = [
      made.vertex,
      made.fragment,
      made.own_size,
      made.is_points,
      ...made.own.map((field) => `${field.name} ${TYPES_OF[field.kind]} ${field.count} ${field.offset}`),
      ...made.textures.map((one) => `${one.name} ${one.kind} ${one.binding} ${one.in_vertex} ${one.in_fragment}`),
      ...made.attributes.map((one) => `${one.name} ${TYPES_OF[one.kind]} ${one.location}`),
    ].join('\0');
    // без заданной игрой длины массива оригинал пишет в шейдер слово undefined, а перенос сразу отказывается
    return /\bundefined\b/.test(text) ? 'не собирается' : text;
  } catch {
    return 'не собирается';
  }
};

let pairs = 0;
let failed = 0;
const hashPairs = (vertex: string, fragments: string[]) => {
  const hash = createHash('sha1');
  for (const fragment of fragments)
    for (const defines of definesFor(vertex, fragment))
      for (const isCommon of [false, true])
        for (const [integers, isSoft] of [[{}, false], [INTEGERS, true]] as const) {
          const top = isCommon ? defines + common.uniforms : defines;
          const text = composeOne(top + vertex, top + (isCommon ? common.lib : '') + fragment, integers, isSoft);
          if (text === 'не собирается') failed++;
          pairs++;
          hash.update(text).update('\0');
        }
  return hash.digest('hex');
};

const names = Object.keys(texts);
const fragments = names.filter((name) => name.includes('.frag.')).map((name) => texts[name]);
const fromFiles = Object.fromEntries(names.filter((name) => name.includes('.vert.')).map((name) => [name, hashPairs(texts[name], fragments)]));
writeFileSync(golden, `${JSON.stringify({ shared: values, pairs: fromFiles }, null, 1)}\n`);
console.log(`файлы: ${pairs} сборок, из них ${failed} не собираются и в оригинале`);

pairs = failed = 0;
const built = builtTexts(texts);
const list = built.map(({ vertex, fragment }) => ({ vertex, fragment, hash: hashPairs(vertex, [fragment]) }));
mkdirSync(reference, { recursive: true });
writeFileSync(new URL('wgsl-built.json', reference), JSON.stringify(list));
console.log(`собранные кодом: ${list.length} пар, ${pairs} сборок, из них ${failed} не собираются и в оригинале`);

const check = spawnSync('cargo', ['run', '-q', '--release', '-p', 'gpu', '--example', 'compose', '--', new URL('wgsl-built.json', reference).pathname], {
  cwd: new URL('..', import.meta.url),
  stdio: 'inherit',
});
process.exit(check.status ?? 1);
