import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const git = (folder: string, args: string[], env = process.env) => execFileSync('git', args, { cwd: folder, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();

/** Отпечаток файлов в рабочей папке, такой же будет у коммита из них. Ни файлы, ни индекс не меняются. */
const treeOf = (folder: string) => {
  const root = git(folder, ['rev-parse', '--show-toplevel']);
  const temporary = mkdtempSync(join(tmpdir(), 'spb-index-'));
  const env = { ...process.env, GIT_INDEX_FILE: join(temporary, 'index') };
  try {
    git(root, ['read-tree', 'HEAD'], env);
    git(root, ['add', '--all'], env);
    return git(root, ['write-tree'], env);
  } finally {
    rmSync(temporary, { recursive: true, force: true });
  }
};

const noteOf = (folder: string) => resolve(folder, git(folder, ['rev-parse', '--git-path', 'spb-verified']));

/** Снимок проверяемых файлов. Вызванный потом confirm запоминает его, если за время проверки ничего не поменялось. */
export const beginCheck = (folder: string) => {
  const tree = treeOf(folder);
  return {
    confirm() {
      if (treeOf(folder) !== tree) return false;
      writeFileSync(noteOf(folder), tree);
      return true;
    },
  };
};

/** Проверен ли ровно тот код, что лежит в последнем коммите. */
export const isHeadVerified = (folder: string) => {
  const note = noteOf(folder);
  return existsSync(note) && readFileSync(note, 'utf8') === git(folder, ['rev-parse', 'HEAD^{tree}']);
};

/** Меняют ли ещё не отправленные коммиты что-то, кроме текстов. */
export const hasOnlyTexts = (folder: string) => {
  const files = git(folder, ['diff', '--name-only', 'origin/main...HEAD']).split('\n').filter(Boolean);
  return files.every((file) => file.endsWith('.md'));
};

export const branchOf = (folder: string) => git(folder, ['branch', '--show-current']);
