import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { cargoEnv } from './cargo.ts';

const cwd = fileURLToPath(new URL('../../webgpu/', import.meta.url));

/** Версия в Cargo.lock: с другой wasm-bindgen собирать откажется. */
const bindgenVersion = () =>
  /name = "wasm-bindgen"\nversion = "([\d.]+)"/.exec(readFileSync(join(cwd, 'Cargo.lock'), 'utf8').replaceAll('\r', ''))![1];

/** Собирает движок на Rust. Отдаёт файлы, которые грузит страница. */
export const buildEngine = (): Record<string, Buffer> => {
  const target = resolve(cwd, process.env.CARGO_TARGET_DIR || 'target');
  const env = { ...cargoEnv(), CARGO_TARGET_DIR: target };
  const run = (program: string, words: string[], advice: string) => {
    const { status, error } = spawnSync(program, words, { cwd, env, stdio: 'inherit', windowsHide: true });
    if (status !== 0) throw Error(`${program} не справился. ${advice}`, { cause: error });
  };
  run(
    'cargo',
    ['build', '--release', '--locked', '-p', 'engine', '--target', 'wasm32-unknown-unknown'],
    'Нужен Rust: https://rustup.rs, затем rustup target add wasm32-unknown-unknown',
  );
  const out = mkdtempSync(join(tmpdir(), 'spb-engine-'));
  try {
    run(
      'wasm-bindgen',
      ['--target', 'web', '--no-typescript', '--out-dir', out, join(target, 'wasm32-unknown-unknown/release/engine.wasm')],
      `Нужна версия из Cargo.lock: cargo install wasm-bindgen-cli --locked --version ${bindgenVersion()}`,
    );
    return Object.fromEntries(
      readdirSync(out)
        .sort()
        .map((name) => [name, readFileSync(join(out, name))]),
    );
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
};
