import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, join } from 'node:path';

const NAME = process.platform === 'win32' ? 'cargo.exe' : 'cargo';
/** Сюда cargo install кладёт программы, и в PATH этой папки может не быть. */
const INSTALLED = join(homedir(), '.cargo/bin');
/** Сюда Rust ставят rustup и Homebrew. Во втором случае в PATH его нет. */
const USUAL = [INSTALLED, '/opt/homebrew/opt/rustup/bin', '/usr/local/opt/rustup/bin'];

/** Папка с cargo: сначала из PATH, потом привычные места. */
export const findCargo = (path = process.env.PATH ?? '', usual = USUAL, exists: (file: string) => boolean = existsSync) =>
  [...path.split(delimiter).filter(Boolean), ...usual].find((folder) => exists(join(folder, NAME))) ?? null;

/** Переменные для запуска cargo. Папки дописываются в PATH, чтобы нашлись rustc и поставленные программы. */
export const cargoEnv = (): NodeJS.ProcessEnv => {
  const folder = findCargo();
  if (!folder) throw Error('Не найден cargo. Поставьте Rust с https://rustup.rs, затем: rustup target add wasm32-unknown-unknown');
  return { ...process.env, PATH: [folder, process.env.PATH ?? '', INSTALLED].join(delimiter) };
};
