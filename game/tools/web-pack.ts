/** Последний шаг web.sh: вписывает в страницу размеры файлов и кладёт рядом сжатые копии того, что хорошо жмётся. */
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';

const [dist, profile] = process.argv.slice(2);
const size = (path: string) => statSync(join(dist, path)).size;
const loaded = ['spb_bg.wasm', 'data/city.bin', 'data/roads/routes.json'];
const page = readFileSync(new URL('../web/index.html', import.meta.url), 'utf8');
writeFileSync(join(dist, 'index.html'), page.replace('{{sizes}}', JSON.stringify(Object.fromEntries(loaded.map((path) => [path, size(path)])))));

const megabytes = (bytes: number) => `${(bytes / 1e6).toFixed(2)} МБ`;
const files = (readdirSync(dist, { recursive: true }) as string[]).filter((path) => statSync(join(dist, path)).isFile());
/** Данные меняются редко, а жмутся минуты: сжатое помним в папке сборки. */
const shelf = join(process.env.CARGO_TARGET_DIR!, 'web-pack');
mkdirSync(shelf, { recursive: true });
const pack = (bytes: Buffer, tail: string, run: (bytes: Buffer) => Buffer) => {
  const kept = join(shelf, createHash('sha256').update(bytes).digest('hex') + tail);
  if (!existsSync(kept)) writeFileSync(kept, run(bytes));
  return readFileSync(kept);
};
const brotliOf = (bytes: Buffer) =>
  brotliCompressSync(bytes, {
    params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length },
  });
const isFast = profile === 'web-dev';
for (const path of isFast ? [] : files.filter((path) => /\.(wasm|js|html|json|bin|glb|txt)$/.test(path))) {
  const bytes = readFileSync(join(dist, path));
  const brotli = pack(bytes, '.br', brotliOf);
  if (brotli.length < bytes.length * 0.97) {
    writeFileSync(join(dist, `${path}.br`), brotli);
    writeFileSync(join(dist, `${path}.gz`), pack(bytes, '.gz', (bytes) => gzipSync(bytes, { level: 9 })));
  }
}
const packed = (path: string, tail: string) => statSync(join(dist, path + tail), { throwIfNoEntry: false })?.size ?? size(path);
for (const path of [...loaded, 'spb.js'])
  console.log(`${path}: ${megabytes(size(path))}, gzip ${megabytes(packed(path, '.gz'))}, brotli ${megabytes(packed(path, '.br'))}`);
