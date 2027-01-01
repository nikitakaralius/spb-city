import { runInNewContext } from 'node:vm';

import { bundleWorker } from './bundle.ts';

/** ответ воркера, поля у каждого вида свои */
export type WorkerAnswer = Record<string, unknown>;

/** глобальная область воркера; onmessage ставит он сам */
interface WorkerScope extends Record<string, unknown> {
  onmessage?: (event: { data: unknown }) => void;
}

/** Холст без рисования: запоминает команды, вместо пикселей отдаёт их предсказуемую смесь. */
class FakeCanvas {
  declare width: number;
  declare height: number;

  constructor(width: number, height: number) {
    Object.assign(this, { width, height });
  }

  getContext() {
    let mix = 1;
    const target: Record<string | symbol, unknown> = { canvas: this };
    const note = (name: string, args: unknown[]) => {
      for (const letter of `${name}${args.map((value) => (typeof value === 'number' ? value.toFixed(2) : typeof value)).join()}`)
        mix = Math.imul(mix ^ letter.charCodeAt(0), 16777619);
    };
    return new Proxy(target, {
      get: (_, name) => {
        if (name in target) return target[name];
        if (name === 'getImageData')
          return (x: number, y: number, width: number, height: number) => {
            const data = new Uint8ClampedArray(width * height * 4);
            for (let i = 0; i < data.length; i++) data[i] = (mix >>> i % 24) & 255;
            return { data, width, height };
          };
        if (name === 'measureText') return (text: string) => ({ width: text.length * 10 });
        return (...args: unknown[]) => {
          note(String(name), args);
          return { addColorStop() {} };
        };
      },
      set: (_, name, value) => {
        note(String(name), [value]);
        target[name] = value;
        return true;
      },
    });
  }
}

/** Настоящий воркер движка в отдельной области видимости: сообщения туда, ответы обратно. */
export const startWorker = async (root: URL) => {
  const code = (await bundleWorker(root)).toString('utf8');
  const answers: WorkerAnswer[] = [];
  const errors: unknown[] = [];
  const scope: WorkerScope = {
    Blob, DecompressionStream, OffscreenCanvas: FakeCanvas, Response, TextDecoder, atob, btoa, clearTimeout, console, performance, queueMicrotask, setTimeout, structuredClone,
    postMessage: (message: WorkerAnswer) => (message.error ? errors.push(message.error) : answers.push(message)),
  };
  scope.self = scope;
  scope.globalThis = scope;
  runInNewContext(code, scope);
  return {
    send: (message: unknown) => scope.onmessage!({ data: message }),
    async settle(isDone: (answers: WorkerAnswer[]) => boolean) {
      while (!isDone(answers) && !errors.length) await new Promise((next) => setTimeout(next, 5));
      if (errors.length) throw new Error(errors.join('; '));
      return answers.splice(0);
    },
  };
};
