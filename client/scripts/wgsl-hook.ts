import { readFileSync } from 'node:fs';
import { registerHooks } from 'node:module';

import { shaderModule } from './wgsl.ts';

/** Шейдеры для тестов: Node сам не умеет импортировать .wgsl. */
registerHooks({
  load: (url, context, next) =>
    url.endsWith('.wgsl') ? { format: 'module', shortCircuit: true, source: shaderModule(readFileSync(new URL(url), 'utf8')) } : next(url, context),
});
