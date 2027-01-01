import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { BufferAttribute, BufferGeometry, Camera, DataTexture, DoubleSide, Matrix4, Mesh, Scene, ShaderMaterial, Vector3 } from 'three';
import { createRenderer } from '../../../src/engine/page/gpu/renderer.ts';
import { DRAW, PASS } from '../../../src/engine/page/gpu/lists.ts';
import type { Engine } from '../../../src/engine/page/gpu/engine.ts';

const VERTEX = `in position: vec3f;
in color: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vK: vec4f;
fn main() { vK = color; clipPosition = uVP * modelMatrix * vec4f(position, 1); }`;

const FRAGMENT = `in vK: vec4f;
uniform uMap: texture_2d<f32>;
uniform uTint: vec3f;
fn main() { color = vK * textureSample(uMap, uMap_s, vec2f(0.5)) + vec4f(uTint, 0); }`;

const PASS_LENGTH = 18;

interface Drawn {
  pipeline: number;
  bindings: number;
  numbers: number[];
  index: number;
  buffers: number[];
  calls: number[][];
}

/** Читает из списка команд одни рисования. */
const readDraws = (words: Uint32Array, floats: Float32Array) => {
  const draws: Drawn[] = [];
  for (let at = 0; at < words.length; ) {
    if (words[at] === PASS) {
      at += PASS_LENGTH;
      continue;
    }
    if (words[at] !== DRAW) break;
    const [pipeline, bindings, , own, index, , bufferCount, callCount] = words.subarray(at + 1, at + 9);
    const rows = [...words.subarray(at + 9, at + 9 + bufferCount * 2)];
    at += 9 + bufferCount * 2;
    draws.push({
      pipeline,
      bindings,
      index,
      numbers: [...floats.subarray(own / 4, own / 4 + 20)],
      buffers: rows.filter((_, i) => i % 2 === 0),
      calls: Array.from({ length: callCount }, (_, i) => [...words.subarray(at + i * 4, at + i * 4 + 4)]),
    });
    at += callCount * 4;
  }
  return draws;
};

const createFakeEngine = () => {
  const state = { draws: [] as Drawn[], writes: [] as number[], freed: [] as number[], orders: 0, pictures: 0 };
  let last = 0;
  const next = () => ++last;
  const engine: Engine = {
    about: JSON.stringify({ name: '', features: [], alignment: 256 }),
    share: () => {},
    program: next,
    pipeline: () => {
      state.orders++;
      return next();
    },
    free_pipeline: () => {},
    buffer: next,
    write_buffer: (id) => void state.writes.push(id),
    free_buffer: (id) => void state.freed.push(id),
    image: next,
    write_image: () => void state.pictures++,
    free_image: () => {},
    sampler: next,
    bindings: next,
    overlay: next,
    resize: () => {},
    run: (words, bytes) => {
      state.draws = readDraws(words, new Float32Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4));
    },
    answers: () => new Float64Array(),
    finished: () => Promise.resolve(),
    lost: () => new Promise(() => {}),
  };
  return { engine, state };
};

const paint = (shade: number) => {
  const texture = new DataTexture(new Uint8Array(4).fill(shade), 1, 1);
  texture.needsUpdate = true;
  return texture;
};

const createStage = () => {
  const { engine, state } = createFakeEngine();
  const shared = { uVP: { value: new Matrix4() } };
  const renderer = createRenderer(engine, { width: 64, height: 32 } as HTMLCanvasElement, shared);
  const geometry = new BufferGeometry();
  geometry.setAttribute('position', new BufferAttribute(new Float32Array(18), 3));
  geometry.setAttribute('color', new BufferAttribute(new Uint8Array(24), 4, true));
  geometry.setIndex(new BufferAttribute(new Uint16Array([0, 1, 2, 3, 4, 5]), 1));
  const uniforms = { ...shared, uMap: { value: paint(1) }, uTint: { value: new Vector3(1, 2, 3) } };
  const material = new ShaderMaterial({ vertexShader: VERTEX, fragmentShader: FRAGMENT, uniforms });
  const mesh = new Mesh(geometry, material);
  mesh.frustumCulled = false;
  const scene = new Scene();
  scene.add(mesh);
  /** Один кадр. Отдаёт то, что ушло в видеокарту. */
  const draw = async () => {
    state.draws = [];
    state.writes = [];
    renderer.render(scene, new Camera());
    await Promise.resolve();
    return state.draws;
  };
  return { renderer, state, geometry, material, mesh, scene, draw };
};

beforeEach(() => {
  const globals = globalThis as unknown as { [name: string]: unknown };
  globals.GPUDevice = class {
    createRenderPipeline() {}
  };
  globals.OffscreenCanvas = class {
    getContext() {
      return null;
    }
  };
});

test('Render_NothingChanged_RepeatsDrawWithoutUploads', async () => {
  // Arrange
  const { draw, state } = createStage();
  const first = await draw();

  // Act
  const second = await draw();

  // Assert
  assert.equal(first.length, 1);
  assert.deepEqual(second, first);
  assert.deepEqual(state.writes, []);
  assert.equal(state.orders, 1);
});

test('Render_TwoPassesOfOneFrame_DrawBothWithOwnPlaces', async () => {
  // Arrange
  const { draw, scene, mesh, geometry, material } = createStage();
  const neighbour = new Mesh(geometry, material);
  neighbour.frustumCulled = false;
  neighbour.position.x = 7;
  scene.add(neighbour);
  await draw();
  mesh.position.x = 5;

  // Act
  const draws = await draw();

  // Assert
  const places = draws.map(({ numbers }) => (numbers.includes(5) ? 5 : numbers.includes(7) ? 7 : 0));
  assert.deepEqual(places.sort(), [5, 7]);
});

test('Render_AttributeMarkedDirty_UploadsSameBuffer', async () => {
  // Arrange
  const { draw, state, geometry } = createStage();
  const [{ buffers }] = await draw();
  (geometry.attributes.position as BufferAttribute).needsUpdate = true;

  // Act
  const [again] = await draw();

  // Assert
  assert.deepEqual(again.buffers, buffers);
  assert.equal(state.writes.length, 1);
  assert.ok(buffers.includes(state.writes[0]));
});

test('Render_AttributeReplaced_ReadsNewBuffer', async () => {
  // Arrange
  const { draw, geometry } = createStage();
  const [{ buffers }] = await draw();
  geometry.setAttribute('position', new BufferAttribute(new Float32Array(18), 3));

  // Act
  const [again] = await draw();

  // Assert
  assert.equal(again.buffers.filter((id) => buffers.includes(id)).length, buffers.length - 1);
});

test('Render_AttributeGrown_ReplacesBufferAndFreesOld', async () => {
  // Arrange
  const { draw, state, geometry } = createStage();
  const [{ buffers }] = await draw();
  const places = geometry.attributes.position as BufferAttribute;
  places.array = new Float32Array(36);
  places.needsUpdate = true;

  // Act
  const [again] = await draw();

  // Assert
  assert.equal(state.freed.length, 1);
  assert.ok(buffers.includes(state.freed[0]));
  assert.ok(!again.buffers.includes(state.freed[0]));
});

test('Render_IndexReplaced_ReadsNewIndex', async () => {
  // Arrange
  const { draw, geometry } = createStage();
  const [{ index }] = await draw();
  geometry.setIndex(new BufferAttribute(new Uint16Array([0, 1, 2]), 1));

  // Act
  const [again] = await draw();

  // Assert
  assert.notEqual(again.index, index);
  assert.deepEqual(again.calls, [[0, 3, 0, 1]]);
});

test('Render_DrawRangeChanged_DrawsNewPart', async () => {
  // Arrange
  const { draw, geometry } = createStage();
  await draw();
  geometry.setDrawRange(3, 3);

  // Act
  const [again] = await draw();

  // Assert
  assert.deepEqual(again.calls, [[3, 3, 0, 1]]);
});

test('Render_GeometryDisposedAndDrawnAgain_UploadsEverythingAnew', async () => {
  // Arrange
  const { draw, state, geometry } = createStage();
  const [{ buffers, index }] = await draw();
  geometry.dispose();

  // Act
  const [again] = await draw();

  // Assert
  assert.deepEqual([...state.freed].sort(), [...buffers, index].sort());
  assert.equal(again.buffers.filter((id) => buffers.includes(id)).length, 0);
  assert.notEqual(again.index, index);
});

test('Render_NeighbourWithSharedAttributesDisposed_UploadsThemAgain', async () => {
  // Arrange
  const { draw, state, geometry, material, mesh, scene } = createStage();
  const neighbour = new Mesh(new BufferGeometry(), material);
  neighbour.frustumCulled = false;
  for (const name of ['position', 'color']) neighbour.geometry.setAttribute(name, geometry.attributes[name]);
  scene.add(neighbour);
  await draw();
  scene.remove(mesh);
  geometry.dispose();

  // Act
  const [again] = await draw();

  // Assert
  assert.equal(again.buffers.filter((id) => state.freed.includes(id)).length, 0);
});

test('Render_TextureReplaced_TakesOtherBindingsAndReturnsToOld', async () => {
  // Arrange
  const { draw, material } = createStage();
  const old = material.uniforms.uMap.value;
  const [{ bindings }] = await draw();
  material.uniforms.uMap.value = paint(2);

  // Act
  const [other] = await draw();
  material.uniforms.uMap.value = old;
  const [back] = await draw();

  // Assert
  assert.notEqual(other.bindings, bindings);
  assert.equal(back.bindings, bindings);
});

test('Render_TextureDisposed_MakesNewBindings', async () => {
  // Arrange
  const { draw, material } = createStage();
  const [{ bindings }] = await draw();
  material.uniforms.uMap.value.dispose();

  // Act
  const [again] = await draw();

  // Assert
  assert.notEqual(again.bindings, bindings);
});

test('Render_MaterialSideChanged_TakesOtherPipeline', async () => {
  // Arrange
  const { draw, material } = createStage();
  const [{ pipeline }] = await draw();
  material.side = DoubleSide;

  // Act
  const [again] = await draw();

  // Assert
  assert.notEqual(again.pipeline, pipeline);
});

test('Render_UniformChanged_SendsNewNumber', async () => {
  // Arrange
  const { draw, material } = createStage();
  await draw();
  material.uniforms.uTint.value.set(41, 42, 43);

  // Act
  const [again] = await draw();

  // Assert
  assert.ok([41, 42, 43].every((number) => again.numbers.includes(number)));
});

test('InitMesh_BeforeFirstDraw_LeavesNothingToUpload', async () => {
  // Arrange
  const { draw, renderer, state, geometry, material } = createStage();
  renderer.initMesh(geometry, material);
  const early = [...state.writes];
  const pictures = state.pictures;

  // Act
  const [drawn] = await draw();

  // Assert
  assert.ok([...drawn.buffers, drawn.index].every((id) => early.includes(id)));
  assert.equal(pictures, 1);
  assert.equal(state.pictures, 1);
  assert.deepEqual(state.writes, []);
});
