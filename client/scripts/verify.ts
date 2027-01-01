// Все проверки перед отправкой в main: типы, тесты, сервер, движок, сборка.
import { spawn } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { cargoEnv } from './cargo.ts';
import { beginCheck } from './claude/verified.ts';

interface Check {
  title: string;
  /** команды идут одна за другой до первой неудачи */
  commands: [folder: string, program: string, ...words: string[]][];
}

const client = fileURLToPath(new URL('../', import.meta.url));
const server = fileURLToPath(new URL('../../server/', import.meta.url));
const engine = fileURLToPath(new URL('../../webgpu/', import.meta.url));
const logs = new URL('../.shots/verify/', import.meta.url);
const TAIL = 40;

const env = cargoEnv();
const tsc = fileURLToPath(new URL('../node_modules/typescript/bin/tsc', import.meta.url));
const checks: Check[] = [
  { title: 'типы', commands: [[client, process.execPath, tsc]] },
  { title: 'тесты', commands: [[client, process.execPath, '--import', './scripts/wgsl-hook.ts', '--test', '--test-reporter=tap', 'tests/**/*.test.ts']] },
  {
    title: 'сервер',
    commands: [
      [server, 'cargo', 'fmt', '--check'],
      [server, 'cargo', 'clippy', '--locked', '--all-targets', '--', '-D', 'warnings'],
      [server, 'cargo', 'test', '--locked'],
    ],
  },
  {
    title: 'движок',
    commands: [
      [engine, 'cargo', 'fmt', '--check'],
      [engine, 'cargo', 'clippy', '--locked', '--all-targets', '--', '-D', 'warnings'],
      [engine, 'cargo', 'test', '--locked'],
    ],
  },
];
const build: Check = { title: 'сборка', commands: [[client, process.execPath, 'scripts/build.ts']] };

const execute = ([cwd, program, ...words]: Check['commands'][number]) =>
  new Promise<{ ok: boolean; output: string }>((resolve) => {
    const child = spawn(program, words, { cwd, env, stdio: ['ignore', 'pipe', 'pipe'] });
    let output = '';
    child.stdout.on('data', (chunk) => (output += chunk));
    child.stderr.on('data', (chunk) => (output += chunk));
    child.once('error', (error) => resolve({ ok: false, output: output + error.message }));
    child.once('close', (code) => resolve({ ok: code === 0, output }));
  });

/** Из вывода тестов показывает упавшие с причиной, из остального конец. */
const explain = (output: string) => {
  const lines = output.split('\n');
  const failures = lines.flatMap((line, i) => (/^\s*not ok /.test(line) ? lines.slice(i, i + 16) : []));
  return (failures.length ? failures : lines.slice(-TAIL)).slice(0, TAIL * 2).join('\n');
};

const run = async ({ title, commands }: Check) => {
  const started = Date.now();
  let log = '';
  for (const command of commands) {
    const { ok, output } = await execute(command);
    log += output;
    if (ok) continue;
    const file = new URL(`${title}.log`, logs);
    writeFileSync(file, log);
    console.log(`✗ ${title}: ${command.slice(1).join(' ')}\n${explain(output)}\nвесь вывод: ${fileURLToPath(file)}`);
    return false;
  }
  console.log(`✓ ${title}, ${Math.round((Date.now() - started) / 1000)} с`);
  return true;
};

rmSync(logs, { recursive: true, force: true });
mkdirSync(logs, { recursive: true });
const check = beginCheck(client);
// Сборка отдельно: тесты гонок собирают тот же wasm.
const passed = (await Promise.all(checks.map(run))).every(Boolean) && (await run(build));
if (!passed) process.exit(1);
if (!check.confirm()) {
  console.log('✗ Пока шла проверка, файлы поменялись. Запустите ещё раз.');
  process.exit(1);
}
console.log('✓ Всё зелёное. Коммит ровно из этих файлов можно отправлять в main.');
