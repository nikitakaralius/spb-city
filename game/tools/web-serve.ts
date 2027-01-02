/** Раздаёт game/dist-web на своём компьютере: node tools/web-serve.ts, порт в PORT. */
import { createReadStream, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { AddressInfo } from 'node:net';

const dist = fileURLToPath(new URL('../dist-web/', import.meta.url));
const types: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json',
  '.wasm': 'application/wasm',
  '.webp': 'image/webp',
  '.m4a': 'audio/mp4',
};
const packings = [
  ['br', '.br'],
  ['gzip', '.gz'],
];

const app = createServer(({ url, headers }, response) => {
  const { pathname } = new URL(url!, 'http://localhost');
  const name = normalize(pathname === '/' ? '/index.html' : decodeURIComponent(pathname));
  const path = join(dist, name);
  const find = (tail: string) => statSync(path + tail, { throwIfNoEntry: false });
  if (!find('')?.isFile()) return response.writeHead(404).end();
  const accepted = headers['accept-encoding'] ?? '';
  const [encoding, tail] = packings.find(([encoding, tail]) => accepted.includes(encoding) && find(tail)) ?? [null, ''];
  const file = find(tail)!;
  const tag = `"${file.mtimeMs.toString(36)}-${file.size.toString(36)}"`;
  const about = { ETag: tag, 'Cache-Control': 'no-cache', Vary: 'Accept-Encoding' };
  if (headers['if-none-match'] === tag) return response.writeHead(304, about).end();
  response.writeHead(200, {
    ...about,
    'Content-Type': types[extname(name)] ?? 'application/octet-stream',
    'Content-Length': file.size,
    ...(encoding && { 'Content-Encoding': encoding }),
  });
  createReadStream(path + tail).pipe(response);
});

/** Порт 0 значит любой свободный. */
export const serve = (port: number) =>
  new Promise<{ port: number; close: () => void }>((resolve, reject) => {
    app.once('error', reject).listen(port, '127.0.0.1', () =>
      resolve({
        port: (app.address() as AddressInfo).port,
        close: () => {
          app.close();
          app.closeAllConnections();
        },
      }),
    );
  });

if (import.meta.main) console.log(`http://localhost:${(await serve(Number(process.env.PORT ?? 5199))).port}`);
