/** Снимает отпечатки стройки памятников во всех её видах. Кладёт в crates/city/tests/landmarks_construction.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { createDigest } from './lib/digest.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';
import { makeHeightProfile } from '../../client/src/engine/worker/geometry/mesh-processing.ts';
import { handleBuildRequest } from '../../client/src/engine/worker/tiles/worker-pipeline/handle-build-request.ts';
import { CHUNKED_MAGIC, inflateToBuffer } from '../../client/src/engine/shared/geometry/mesh-unpack.ts';
import type { LandmarkCellReply, LandmarkReply } from '../../client/src/engine/shared/landmarks/landmark-reply.ts';

type AnyReply = Record<string, never> & LandmarkReply;

const request = JSON.parse(readFileSync(new URL('../../client/tests/engine/requests/landmarks.json', import.meta.url), 'utf8'));
const VIEW = [-200, 100];

const build = async (options: object) => {
  const replies: AnyReply[] = [];
  const prepared = { ...structuredClone(request), sub: packedMetroData, at: VIEW, prof: makeHeightProfile(request.bridgeProfile), ...options };
  await handleBuildRequest(prepared, (reply) => replies.push(reply as AnyReply));
  return replies as unknown as Record<string, any>[];
};

const inflateBlocks = async (packed: ArrayBuffer) => {
  const head = new Uint32Array(packed.slice(0, 8));
  if (head[0] !== CHUNKED_MAGIC) return new Uint8Array(await inflateToBuffer(packed));
  const sizes = new Uint32Array(packed, 8, head[1]);
  let offset = 8 + head[1] * 4;
  const blocks: ArrayBuffer[] = [];
  for (const size of sizes) {
    blocks.push(await inflateToBuffer(packed.slice(offset, offset + size)));
    offset += size;
  }
  return new Uint8Array(await new Blob(blocks).arrayBuffer());
};

const prints: Record<string, unknown> = {};

const digestCells = async (replies: Record<string, any>[], cells: LandmarkCellReply[]) => {
  const digest = createDigest();
  for (const cell of cells) {
    digest.numbers([Math.floor(cell.x / 180), Math.floor(cell.z / 180), cell.indexCount, cell.src, cell.x, cell.z, cell.rangeClass, ...cell.b]);
    digest.number(cell.packedMesh ? 1 : 0);
    if (cell.packedMesh) digest.numbers(cell.packedMesh.meshCounts).numbers(new Uint8Array(cell.packedMesh.b));
  }
  let levels = 0;
  for (const reply of replies) {
    if (!('level' in reply)) continue;
    levels++;
    digest.numbers([reply.cellId, reply.level]).numbers(reply.counts).numbers(new Uint8Array(reply.b));
  }
  return { cells: cells.length, levels, print: digest.hex };
};

const core = await build({});
prints.core = await digestCells(core, core[0].cells);
for (const [source, name] of [[2, 'outskirts'], [3, 'shells'], [4, 'ground'], [5, 'western-diameter']] as const) {
  const replies = await build({ far: source, no: 0 });
  const digest = createDigest();
  for (const solid of replies[0].landmarkSegments) digest.numbers(solid);
  const { keys, heights } = replies[0].tops;
  digest.numbers(keys).numbers(heights);
  prints[name] = { ...(await digestCells(replies, replies[0].cells)), walls: digest.hex };
}

const digestWanted = async (options: object) => {
  const digest = createDigest();
  let levels = 0;
  for (const { level, counts, z, cellId } of await build(options)) {
    if (!z) continue;
    levels++;
    digest.numbers([cellId, level]).numbers(counts).numbers(await inflateBlocks(z));
  }
  return { levels, print: digest.hex };
};
const keysOf = (cells: LandmarkCellReply[], count: number) => cells.slice(0, count).map((cell, id) => [id, cell.y]);
const coreCells = core[0].cells.filter((cell: LandmarkCellReply) => cell.src === 0);
const shellCells = (await build({ far: 3, no: 0 }))[0].cells;
const grid = (cells: LandmarkCellReply[], count: number) => cells.slice(0, count).map(({ x, z }) => [Math.floor(x / 180), Math.floor(z / 180)]);
const circle = [coreCells[0].x, -coreCells[0].z, 300];
prints['wanted-core'] = { keys: grid(coreCells, 6), circle, ...(await digestWanted({ src: 0, more: keysOf(coreCells, 6), nearCircle: circle })) };
prints['wanted-shells'] = { keys: grid(shellCells, 4), ...(await digestWanted({ src: 3, more: keysOf(shellCells, 4), nearCircle: null, needsOcclusion: 0 })) };

const [{ preview }] = await build({ preview: 450 });
const previewDigest = createDigest();
for (const { x, z, b, counts, buffer } of preview) previewDigest.numbers([x, z, ...b]).numbers(counts).numbers(new Uint8Array(buffer));
prints.preview = { cells: preview.length, print: previewDigest.hex };

const [{ sbox }] = await build({ box: 1 });
const boxDigest = createDigest();
for (const [source, boxes] of sbox) {
  boxDigest.number(source);
  for (const box of boxes) boxDigest.numbers(box);
}
prints.boxes = boxDigest.hex;

writeFileSync(new URL('../crates/city/tests/landmarks_construction.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
console.log(prints);
