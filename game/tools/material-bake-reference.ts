/**
 * Отпечатки шейдеров, которыми игра печёт узоры. Кладёт в crates/render/src/material_bake.json.
 * Запуск из корня копии: node --import ./client/scripts/wgsl-hook.ts game/tools/material-bake-reference.ts
 */
import { writeFileSync } from 'node:fs';
import { bakeShaders, layerCount, layerNumbers } from '../../client/src/engine/page/render/material-bake.ts';
import { createDigest } from './lib/digest.ts';

const prints = Array.from({ length: layerCount }, (_, layer) => {
  const { tile, depth, occlusion, slope } = layerNumbers(layer);
  return createDigest().numbers([tile, depth, occlusion, slope]).text(bakeShaders.layer(layer)).hex;
});
writeFileSync(new URL('../crates/render/src/material_bake.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
