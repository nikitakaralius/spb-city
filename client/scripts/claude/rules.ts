import { isAbsolute, resolve } from 'node:path';

/** Файл на JavaScript или описание типов рядом с ним. */
export const isForbiddenScript = (file: string) => /\.([cm]?jsx?|d\.[cm]?ts)$/i.test(file) && !/client[\\/]src[\\/]globals\.d\.ts$/.test(file);

export interface Push {
  /** папка репозитория, если команда её меняет */
  folder: string;
  /** куда: ветка или null, если не названа */
  target: string | null;
}

const WITH_VALUE = new Set(['-o', '--push-option', '--receive-pack', '--exec', '--repo']);

const unquote = (word: string) => word.replace(/^(['"])(.*)\1$/, '$2');

/** Находит в команде git push и говорит, из какой папки и в какую ветку он идёт. */
export const findPushes = (command: string, cwd: string): Push[] => {
  const pushes: Push[] = [];
  let folder = cwd;
  const enter = (path: string) => {
    const home = path.replace(/^~(?=\/|$)/, process.env.HOME ?? '~');
    return isAbsolute(home) ? home : resolve(folder, home);
  };
  for (const part of command.split(/&&|\|\||[;|&\n()]/)) {
    const words = (part.match(/"[^"]*"|'[^']*'|\S+/g) ?? []).map(unquote);
    while (/^\w+=/.test(words[0] ?? '')) words.shift();
    if (words[0] === 'cd' && words[1]) folder = enter(words[1]);
    if (words[0] !== 'git') continue;
    let from = folder;
    let i = 1;
    for (; words[i]?.startsWith('-'); i++) {
      if (words[i] === '-C') from = enter(words[++i]);
      else if (words[i] === '-c') i++;
    }
    if (words[i] !== 'push') continue;
    const rest = words.slice(i + 1).filter((word, at, all) => !word.startsWith('-') && !WITH_VALUE.has(all[at - 1]) && !/^\d*>/.test(word));
    const refs = rest.slice(1);
    if (!refs.length) pushes.push({ folder: from, target: null });
    for (const ref of refs) pushes.push({ folder: from, target: ref.replace(/^\+/, '').split(':').at(-1)!.replace(/^refs\/heads\//, '') });
  }
  return pushes;
};
