/** Подменяет соседей модуля старой игры, чтобы снять эталон с него самого, без страницы и видеокарты. */
import { registerHooks } from 'node:module';

const stands: Record<string, unknown>[] = [];
Object.assign(globalThis, { stands });

/** `file`: хвост пути модуля, `neighbours`: что он увидит вместо своих импортов. Звать до его загрузки. */
export const standIn = (file: string, neighbours: Record<string, Record<string, unknown>>) => {
  const urls = new Map(
    Object.entries(neighbours).map(([specifier, parts]) => {
      const at = stands.push(parts) - 1;
      const source = Object.keys(parts).map((name) => `export const ${name} = globalThis.stands[${at}].${name};`).join('\n');
      return [specifier, `data:text/javascript,${encodeURIComponent(source)}//${at}`];
    }),
  );
  registerHooks({
    resolve: (specifier, context, next) => {
      const url = context.parentURL?.endsWith(file) ? urls.get(specifier) : undefined;
      return url ? { url, shortCircuit: true } : next(specifier, context);
    },
  });
};
