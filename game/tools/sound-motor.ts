/**
 * Мотор машины для звукового потока браузера: client/src/car/engine-processor.ts, собранный в crates/sound/src/graph/motor.js.
 * node game/tools/sound-motor.ts
 */
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { build } from '../../client/node_modules/esbuild/lib/main.js';

const { outputFiles } = await build({
  stdin: { contents: `import { engineProcessor } from './engine-processor.ts'; engineProcessor();`, resolveDir: fileURLToPath(new URL('../../client/src/car/', import.meta.url)) },
  bundle: true,
  format: 'iife',
  target: 'es2022',
  charset: 'utf8',
  write: false,
});
writeFileSync(new URL('../crates/sound/src/graph/motor.js', import.meta.url), outputFiles[0].text);
