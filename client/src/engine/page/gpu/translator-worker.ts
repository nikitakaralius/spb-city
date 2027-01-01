import type { EngineModule } from './engine.ts';
import type { Order, Translation } from './translator.ts';

const page = globalThis as unknown as { onmessage: (event: { data: Order }) => void; postMessage: (answer: Translation) => void };

const address = new URL('engine.js', import.meta.url).href;
const ready = (import(address) as Promise<EngineModule>).then(async (module) => {
  await module.default();
  return module;
});

// отказ обещания страница не видит, а ошибку видит и переходит на свой перевод
ready.catch((error: unknown) => setTimeout(() => {
  throw error;
}));

page.onmessage = async ({ data: { key, values, vertex, fragment, integers } }) => {
  const module = await ready;
  let text: string | null = null;
  try {
    text = module.translate_pair(values, vertex, fragment, integers);
  } catch (error) {
    console.error(`Шейдер не перевёлся: ${error}`);
  }
  page.postMessage({ key, text });
};
