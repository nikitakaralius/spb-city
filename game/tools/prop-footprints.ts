/** Меряет, какой прямоугольник уличные модели занимают на высоте бампера. Кладёт в crates/play/src/car/obstacles/footprints.json. */
import { writeFileSync } from 'node:fs';

import { standIn } from './lib/stand-ins.ts';

const nothing = () => {};
const propGeometries: Record<string, { attributes: { position: { array: Float32Array } }; index: { array: Uint16Array } }> = {};
const { buildPropGeometry } = await import('../../client/src/engine/page/props/build-shape.ts');
standIn('props/prop-catalog.ts', {
  './greenery.ts': { createGreenery: nothing },
  '../render/shared-uniforms.ts': { sharedUniforms: {} },
  '../render/renderer.ts': { isMobile: false, renderer: {} },
  '../render/materials.ts': { createMaterial: nothing },
  '../boot/quality-level.ts': { qualityLevel: 2 },
  '../render/mesh-registry.ts': { addMesh: nothing, withBoundingSphere: nothing },
  '../tiles/tile-streaming.ts': { detailTiles: new Map(), tiles: new Map(), tileStreamingState: {} },
  '../tiles/visibility.ts': { instancedGeometry: nothing },
  '../player/placement.ts': { player: {} },
  './prop-geometries.ts': { buildPropGeometry, grassField: {}, propGeometries },
  '../render/post-processing.ts': { postPipeline: {} },
});
const { buildPropCatalog } = await import('../../client/src/engine/page/props/prop-catalog.ts');
const { measureFootprint } = await import('../../client/src/engine/page/player/car-drive/prop-footprint.ts');
buildPropCatalog();
const kinds = ['trafficLight', 'crossingSign', 'stop', 'metro', 'stat', 'bust', 'bench', 'metroStairs', 'play', 'swing', 'porch', 'mdoor'];
const footprints = kinds.map((kind) => [kind, measureFootprint(propGeometries[kind].attributes.position.array, propGeometries[kind].index.array)]);
writeFileSync(new URL('../crates/play/src/car/obstacles/footprints.json', import.meta.url), `${JSON.stringify(Object.fromEntries(footprints), null, 1)}\n`);
console.log(footprints);
