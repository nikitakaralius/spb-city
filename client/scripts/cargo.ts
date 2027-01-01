import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, join } from 'node:path';

const NAME = process.platform === 'win32' ? 'cargo.exe' : 'cargo';
/** Сюда Rust ставят rustup и Homebrew. Во втором случае в PATH его нет. */
const USUAL = [join(homedir(), '.cargo/bin'), '/opt/homebrew/opt/rustup/bin', '/usr/local/opt/rustup/bin'];

/** Папка с cargo: сначала из PATH, потом привычные места. */
export const findCargo = (path = process.env.PATH ?? '', usual = USUAL, exists: (file: string) => boolean = existsSync) =>
  [...path.split(delimiter).filter(Boolean), ...usual].find((folder) => exists(join(folder, NAME))) ?? null;

/** Переменные для запуска cargo. Папка дописывается в PATH, чтобы нашёлся и rustc. */
export const cargoEnv = (): NodeJS.ProcessEnv => {
  const folder = findCargo();
  if (!folder) throw Error('Не найден cargo. Поставьте Rust с https://rustup.rs, затем: rustup target add wasm32-unknown-unknown');
  return { ...process.env, PATH: `${folder}${delimiter}${process.env.PATH ?? ''}` };
};
