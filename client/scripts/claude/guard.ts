// Сторож для Claude Code: его зовёт .claude/settings.json перед записью файла и перед командой.
// Код ответа 2 останавливает действие, а текст ошибки видит Claude.
import { readFileSync } from 'node:fs';

import { findPushes, isForbiddenScript } from './rules.ts';
import { branchOf, hasOnlyTexts, isHeadVerified } from './verified.ts';

interface Call {
  cwd: string;
  tool_input: { file_path?: string; command?: string };
}

const refuse = (reason: string): never => {
  console.error(reason);
  process.exit(2);
};

const { cwd, tool_input: { file_path: file, command } } = JSON.parse(readFileSync(0, 'utf8')) as Call;
const project = process.env.CLAUDE_PROJECT_DIR ?? cwd;

if (file && file.startsWith(project) && isForbiddenScript(file)) refuse('В репозитории только TypeScript: создайте файл .ts, а типы пишите в самом модуле.');

for (const { folder, target } of command ? findPushes(command, cwd) : []) {
  const branch = target === 'HEAD' || target === null ? branchOf(folder) : target;
  if (branch !== 'main' || hasOnlyTexts(folder) || isHeadVerified(folder)) continue;
  refuse('Этот коммит не проверен, а push в main сразу выкладывает сайт и сервер. Запустите в client/ npm run verify и закоммитьте всё, что проверяли. После rebase проверка нужна снова.');
}
