import { spawn } from 'node:child_process';
import { createServer } from 'node:net';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import type { AddressInfo } from 'node:net';

import { cargoEnv } from '../cargo.ts';

/** Сбор длится 15 секунд вместо пяти минут. */
const PACE = '20';
const BUILD_TIME = 240_000;

const freePort = () =>
  new Promise<number>((resolve) => {
    const probe = createServer().listen(0, '127.0.0.1', () => {
      const { port } = probe.address() as AddressInfo;
      probe.close(() => resolve(port));
    });
  });

/** Свой сервер боя на свободном порту. */
export const startBattleServer = async () => {
  const port = await freePort();
  const cwd = fileURLToPath(new URL('../../../server/', import.meta.url));
  const env = { ...cargoEnv(), ADDRESS: `127.0.0.1:${port}`, ORIGINS: '*', BATTLE_PACE: PACE };
  // Отдельная группа: вместе с cargo остановится и сам сервер.
  const server = spawn('cargo', ['run', '--locked', '--quiet', '--bin', 'spb-server'], { cwd, env, stdio: ['ignore', 'ignore', 'inherit'], detached: true });
  const close = () => {
    try {
      process.kill(-server.pid!);
    } catch {
      server.kill();
    }
  };
  for (const deadline = Date.now() + BUILD_TIME; Date.now() < deadline && server.exitCode === null; await sleep(300)) {
    const health = await fetch(`http://127.0.0.1:${port}/health`).catch(() => null);
    if (health?.ok) return { url: `ws://localhost:${port}/play`, close };
  }
  close();
  throw Error('Сервер боя не запустился');
};
