/** Загружает настоящие файлы игры, а их соседей, которым нужна страница, подменяет значениями из `game`. */
import { readFileSync } from 'node:fs';
import { registerHooks } from 'node:module';

const ENGINE = new URL('../../../client/src/engine/', import.meta.url).href;

/** Что отдают подменённые модули: имя экспорта и значение на момент загрузки или последнего `refresh`. */
export const game: Record<string, unknown> = {};

const refreshers: (() => void)[] = [];

/** Отдаёт уже загруженным модулям нынешние значения `game`. */
export const refresh = () => refreshers.forEach((take) => take());

const real = new Set<string>();

/** Имена экспортов из текста модуля. */
const exportsOf = (text: string) => [
  ...[...text.matchAll(/^export (?:async )?(?:let|const|function\*?|class) (\w+)/gm)].map(([, name]) => name),
  ...[...text.matchAll(/^export \{([^}]*)\}/gm)].flatMap(([, names]) => names.split(',').map((name) => name.trim().split(' as ').pop()!)).filter(Boolean),
];

registerHooks({
  resolve: (specifier, context, next) => {
    const parent = context.parentURL ?? '';
    const copy = new URL(parent || ENGINE).searchParams.get('copy');
    if (!copy || !specifier.startsWith('.')) return next(specifier, context);
    const target = new URL(specifier, parent);
    target.search = '';
    const path = target.href.replace(ENGINE, '');
    if (target.href.endsWith('.wgsl') || path.startsWith('shared/')) return next(specifier, context);
    target.searchParams.set('copy', copy);
    if (!real.has(`${copy} ${path}`)) target.searchParams.set('stub', '1');
    return { url: target.href, shortCircuit: true, format: 'module-typescript' };
  },
  load: (url, context, next) => {
    const target = new URL(url);
    if (!target.searchParams.has('stub')) return next(url, context);
    target.search = '';
    const names = exportsOf(readFileSync(target, 'utf8'));
    const source = `const game = globalThis.gameStubs;\n${names.map((name) => `export let ${name} = game.${name};`).join('\n')}
globalThis.gameRefreshers.push(() => { ${names.map((name) => `${name} = game.${name};`).join(' ')} });`;
    return { format: 'module', shortCircuit: true, source };
  },
});
Object.assign(globalThis, { gameStubs: game, gameRefreshers: refreshers });

/** Копия модуля со своим состоянием. Пути от client/src/engine; also: какие ещё модули брать настоящими. */
export const load = async (path: string, copy: string, also: string[] = []) => {
  for (const name of [path, ...also]) real.add(`${copy} ${name}`);
  return (await import(`${ENGINE}${path}?copy=${copy}`)) as any;
};
