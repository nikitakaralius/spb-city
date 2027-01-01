import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

interface Reply {
  id?: number;
  method?: string;
  params?: { exceptionDetails?: Exception; type?: string; args?: { description?: string; value?: unknown }[] };
  result?: Record<string, unknown>;
  error?: { message: string };
}

interface Exception {
  text: string;
  exception?: { description?: string };
}

export type Browser = Awaited<ReturnType<typeof openBrowser>>;

const PLACES = [
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
];
const DESKTOP = { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false };
const PHONE = { width: 844, height: 390, deviceScaleFactor: 2, mobile: true };
const START_TIME = 20_000;

const findChrome = () => {
  const path = process.env.CHROME ?? PLACES.find((place) => existsSync(place));
  if (!path) throw Error('Не найден Chrome. Укажите путь в переменной CHROME');
  return path;
};

/** Chrome пишет выбранный порт в файл профиля. */
const portOf = async (profile: string) => {
  const file = join(profile, 'DevToolsActivePort');
  for (const deadline = Date.now() + START_TIME; Date.now() < deadline; await sleep(100)) {
    const port = existsSync(file) && readFileSync(file, 'utf8').split('\n')[0];
    if (port) return port;
  }
  throw Error('Chrome не запустился');
};

const connect = async (port: string) => {
  const pages = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()) as { type: string; webSocketDebuggerUrl: string }[];
  const socket = new WebSocket(pages.find(({ type }) => type === 'page')!.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  return socket;
};

/** Chrome без окна со своим временным профилем. close() убирает и его, и профиль. */
export const openBrowser = async ({ phone = false, size = DESKTOP } = {}) => {
  const profile = mkdtempSync(join(tmpdir(), 'spb-play-'));
  const flags = ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--mute-audio'];
  if (process.platform === 'darwin') flags.push('--use-angle=metal');
  const chrome = spawn(findChrome(), [...flags, 'about:blank'], { stdio: 'ignore' });
  const gone = new Promise((resolve) => chrome.once('exit', resolve));
  const close = async () => {
    chrome.kill();
    await Promise.race([gone, sleep(3000)]);
    rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  };

  try {
    const socket = await connect(await portOf(profile));
    const waiting = new Map<number, (reply: Reply) => void>();
    const errors: string[] = [];
    let last = 0;

    socket.onmessage = ({ data }) => {
      const reply = JSON.parse(String(data)) as Reply;
      if (reply.id) {
        waiting.get(reply.id)?.(reply);
        waiting.delete(reply.id);
      } else if (reply.method === 'Runtime.exceptionThrown') {
        const { text, exception } = reply.params!.exceptionDetails!;
        errors.push(exception?.description ?? text);
      } else if (reply.method === 'Runtime.consoleAPICalled' && reply.params!.type === 'error') {
        errors.push(reply.params!.args!.map(({ description, value }) => description ?? String(value)).join(' '));
      }
    };
    const send = async (method: string, params = {}) => {
      const reply = await new Promise<Reply>((resolve) => {
        waiting.set(++last, resolve);
        socket.send(JSON.stringify({ id: last, method, params }));
      });
      if (reply.error) throw Error(`${method}: ${reply.error.message}`);
      return reply.result!;
    };
    /** Вычисляет выражение на странице, дожидаясь обещания. */
    const run = async <Value = unknown>(expression: string): Promise<Value> => {
      const { result, exceptionDetails } = (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })) as { result: { value: Value }; exceptionDetails?: Exception };
      if (exceptionDetails) throw Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
      return result.value;
    };

    await send('Runtime.enable');
    await send('Page.enable');
    await send('Emulation.setDeviceMetricsOverride', phone ? PHONE : size);
    if (phone) await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });

    return {
      errors,
      send,
      run,
      close,
      go: (url: string) => send('Page.navigate', { url }),
      /** Ждёт, пока выражение на странице станет истинным. */
      async until(expression: string, time: number, what = expression) {
        for (const deadline = Date.now() + time; Date.now() < deadline; await sleep(150)) if (await run(`Boolean(${expression})`)) return;
        throw Error(`Не дождались: ${what}`);
      },
      async click(selector: string) {
        const at = await run<{ x: number; y: number } | null>(`(() => {
          const box = document.querySelector(${JSON.stringify(selector)})?.getBoundingClientRect();
          return box?.width ? { x: box.x + box.width / 2, y: box.y + box.height / 2 } : null;
        })()`);
        if (!at) throw Error(`На странице не видно ${selector}`);
        if (phone) {
          await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [at] });
          await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
          return;
        }
        for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, ...at, button: 'left', clickCount: 1 });
      },
      snap: async () => Buffer.from((await send('Page.captureScreenshot', { format: 'jpeg', quality: 85 })).data as string, 'base64'),
    };
  } catch (error) {
    await close();
    throw error;
  }
};
