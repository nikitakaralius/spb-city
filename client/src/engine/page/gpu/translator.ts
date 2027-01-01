import { engineFile } from './engine.ts';

export interface Order {
  key: string;
  values: string;
  vertex: string;
  fragment: string;
  integers: string;
}

/** text: перевод в JSON, null: не вышло */
export interface Translation {
  key: string;
  text: string | null;
}

interface Background {
  onmessage: ((event: { data: Translation }) => void) | null;
  onerror: ((event: unknown) => void) | null;
  postMessage(order: Order): void;
}

const startWorker = (): Background => new Worker(engineFile('translator.js'), { type: 'module' }) as unknown as Background;

/** Переводит шейдеры в фоновом потоке, чтобы кадры не вставали. Не завёлся поток: игра переводит сама. */
export const createTranslator = (create = startWorker) => {
  const texts = new Map<string, string | null>();
  const asked = new Set<string>();
  let waiting: (() => void)[] = [];
  let worker: Background | null = null;
  let values = '';

  const wake = () => {
    if (asked.size) return;
    for (const resolve of waiting.splice(0)) resolve();
  };

  return {
    start: (sharedValues: string) => {
      values = sharedValues;
      worker = create();
      worker.onmessage = ({ data: { key, text } }) => {
        asked.delete(key);
        if (!texts.has(key)) texts.set(key, text);
        wake();
      };
      worker.onerror = () => {
        worker = null;
        asked.clear();
        wake();
      };
    },
    get pending() {
      return asked.size;
    },
    get: (key: string) => texts.get(key),
    keep: (key: string, text: string | null) => {
      texts.set(key, text);
      return text;
    },
    /** false: в фоне не получится. */
    ask: (key: string, vertex: string, fragment: string, integers: string) => {
      if (!worker) return false;
      if (!asked.has(key)) {
        asked.add(key);
        worker.postMessage({ key, values, vertex, fragment, integers });
      }
      return true;
    },
    /** Когда переведётся всё заказанное. */
    settled: () =>
      new Promise<void>((resolve) => {
        waiting.push(resolve);
        wake();
      }),
  };
};

export type Translator = ReturnType<typeof createTranslator>;
