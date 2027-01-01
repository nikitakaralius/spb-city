/** Ставит куски, собранные кодом, на строки #include <имя>. Каждое место обязано быть в шейдере. */
export const fillSlots = (source: string, chunks: Record<string, string>) =>
  Object.entries(chunks).reduce((text, [name, chunk]) => {
    const parts = text.split(`#include <${name}>\n`);
    if (parts.length < 2) throw new Error(`В шейдере нет места <${name}>`);
    return parts.join(`${chunk}\n`);
  }, source);

/** Передаёт шейдеру значения из кода через #define. */
export const withDefines = (source: string, values: Record<string, string | number>) =>
  Object.entries(values).map(([name, value]) => `#define ${name} ${value}\n`).join('') + source;
