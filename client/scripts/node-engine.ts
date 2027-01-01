import { fileURLToPath } from 'node:url';

import { build } from 'esbuild';

import { shaderFiles } from './wgsl.ts';
import type { BuildOptions } from 'esbuild';

const HOOKS = 'export const hooks = { battle: true, crash: { block: () => null }, player: { carry: () => null, boost: () => 1, pace: 1, lowered: 0, jump: () => true, land() {}, cadence: () => 0 }, car: {}, police: {} };';

/** Настоящие модули движка для Node: вместо нашей половины игры пустые hooks. */
export const bundleForNode = async (root: URL, entry: Pick<BuildOptions, 'stdin' | 'entryPoints'>) => {
  const { outputFiles } = await build({
    ...entry,
    absWorkingDir: fileURLToPath(root),
    bundle: true, format: 'esm', platform: 'node', target: 'es2022', write: false, logLevel: 'error', legalComments: 'none',
    define: { __SPB_MODELS__: '{}' },
    plugins: [shaderFiles, {
      name: 'no-game',
      setup(context) {
        context.onLoad({ filter: /[\\/]src[\\/]game\.ts$/ }, () => ({ contents: HOOKS }));
      },
    }],
  });
  return outputFiles[0].contents;
};
