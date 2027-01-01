import assert from 'node:assert/strict';
import { test } from 'node:test';
import { composeShaders, placeShared } from '../../../src/engine/page/gpu/wgsl/compose.ts';
import { placeFields, sizeOf } from '../../../src/engine/page/gpu/wgsl/numbers.ts';
import { resolveConditions } from '../../../src/engine/page/gpu/wgsl/source.ts';

const shared = placeShared([{ name: 'uSun', kind: 'vec3', count: 0 }]);
const VERTEX = 'in aP: vec3f;\nout vP: vec3f;\nfn main() {\n  vP = aP;\n  clipPosition = vec4f(aP, 1);\n}\n';
const FRAGMENT = 'in vP: vec3f;\nout O: vec4f;\nfn main() {\n  O = vec4f(vP, 1);\n}\n';

const compose = (vertex: string, fragment: string, integers = {}, isSoft = false) =>
  composeShaders(vertex, fragment, shared, integers, isSoft);

const conditions: [name: string, source: string, expected: string][] = [
  ['Ifdef', '#define A\n#ifdef A\nyes\n#else\nno\n#endif', 'yes'],
  ['Ifndef', '#ifndef A\nyes\n#endif', 'yes'],
  ['Elif', '#define B\n#ifdef A\n1\n#elif defined(B)\n2\n#else\n3\n#endif', '2'],
  ['ElifAfterMetBranch', '#define A\n#define B\n#ifdef A\n1\n#elif defined(B)\n2\n#endif', '1'],
  ['NestedInClosed', '#ifdef A\n#ifndef B\n1\n#else\n2\n#endif\n#endif\nend', 'end'],
  ['AndOr', '#define A\n#if defined(A) && !defined(B) || defined(C)\nyes\n#endif', 'yes'],
  ['Undef', '#define A\n#undef A\n#ifdef A\n1\n#else\n2\n#endif', '2'],
  ['Value', '#define SIZE 2.5\nlet a = SIZE * SIZES;', 'let a = 2.5 * SIZES;'],
  ['Comment', 'let a = 1; // пояснение', 'let a = 1;'],
];

for (const [name, source, expected] of conditions)
  test(`ResolveConditions_${name}_LeavesRightLines`, () => {
    // Act
    const text = resolveConditions(source);

    // Assert
    assert.equal(text.join('\n'), expected);
  });

test('ResolveConditions_NoEndif_Throws', () => {
  // Act
  const resolve = () => resolveConditions('#ifdef A\n');

  // Assert
  assert.throws(resolve);
});

test('PlaceFields_MixedValues_FollowGpuAlignment', () => {
  // Arrange
  const values = [
    ['float', 0],
    ['vec3', 0],
    ['float', 0],
    ['vec2', 0],
    ['vec2', 3],
    ['mat4', 2],
    ['float', 0],
  ] as const;

  // Act
  const fields = placeFields(values.map(([kind, count], i) => ({ name: `v${i}`, kind, count })));

  // Assert
  assert.deepEqual(
    fields.map(({ offset }) => offset),
    [0, 4, 7, 8, 12, 24, 56],
  );
  assert.equal(sizeOf(fields), 60);
});

test('Compose_UnusedFunctionAndValue_AreDropped', () => {
  // Arrange
  const extra = 'uniform uOld: f32;\nfn old() -> f32 {\n  return uOld;\n}\n';

  // Act
  const { fragment, own } = compose(VERTEX, extra + FRAGMENT);

  // Assert
  assert.doesNotMatch(fragment, /old/i);
  assert.deepEqual(own, []);
});

test('Compose_SharedAndOwnValues_AreReadFromTheirBuffers', () => {
  // Arrange
  const fragment = 'uniform uSun: vec3f;\nuniform uK: array<vec2f, 3>;\n' + FRAGMENT.replace('vP, 1', 'vP * uSun, uK[1].x');

  // Act
  const program = compose(VERTEX, fragment);

  // Assert
  assert.match(program.fragment, /vP \* game\.uSun, own\.uK\[1\]\.x/);
  assert.match(program.fragment, /uK: array<vec4f, 3>/);
  assert.deepEqual(program.own, [{ name: 'uK', kind: 'vec2', count: 3, offset: 0 }]);
  assert.equal(program.uses_shared, true);
});

test('Compose_SharedNameWithOtherKind_IsOwn', () => {
  // Arrange
  const fragment = 'uniform uSun: f32;\n' + FRAGMENT.replace('vP, 1', 'vP, uSun');

  // Act
  const { own } = compose(VERTEX, fragment);

  // Assert
  assert.deepEqual(
    own.map(({ name, kind }) => [name, kind]),
    [['uSun', 'float']],
  );
});

test('Compose_ArrayOfMatrices_KeepsMatrices', () => {
  // Arrange
  const vertex = 'uniform uParts: array<mat4x4f, 4>;\n' + VERTEX.replace('vec4f(aP, 1)', 'uParts[2] * vec4f(aP, 1)');

  // Act
  const program = compose(vertex, FRAGMENT);

  // Assert
  assert.match(program.vertex, /uParts: array<mat4x4f, 4>/);
  assert.equal(program.own_size, 64);
});

test('Compose_ImageInVertexShader_TakesTopLevel', () => {
  // Arrange
  const vertex = 'uniform uMap: texture_2d<f32>;\n' + VERTEX.replace('vP = aP', 'vP = textureSample(uMap, uMapSampler, aP.xy).xyz');

  // Act
  const program = compose(vertex, FRAGMENT);

  // Assert
  assert.match(program.vertex, /textureSampleLevel\(uMap, uMapSampler, aP\.xy, 0\.0\)/);
  assert.deepEqual(program.textures, [{ name: 'uMap', kind: 'sampler2D', binding: 0, in_vertex: true, in_fragment: false }]);
});

test('Compose_WholeNumbersInMesh_AreReadWholeAndTurnedIntoFloats', () => {
  // Act
  const { vertex } = compose(VERTEX, FRAGMENT, { aP: 'i' });

  // Assert
  assert.match(vertex, /given_aP: vec3i/);
  assert.match(vertex, /aP = vec3f\(given_aP\)/);
});

test('Compose_ShaderSetsPointSize_DrawsSquares', () => {
  // Arrange
  const vertex = VERTEX.replace('vP = aP', 'vP = aP;\n  pointSize = 4.0');

  // Act
  const program = compose(vertex, FRAGMENT.replace('vP, 1', 'vP, pointCoord.x'));

  // Assert
  assert.equal(program.is_points, true);
  assert.match(program.vertex, /given_corner/);
  assert.match(program.fragment, /pointCoord = given_pointCoord/);
});

test('Compose_SoftEdges_ReturnSampleMask', () => {
  // Act
  const soft = compose(VERTEX, FRAGMENT, {}, true);
  const hard = compose(VERTEX, FRAGMENT);

  // Assert
  assert.match(soft.fragment, /@builtin\(sample_mask\)/);
  assert.doesNotMatch(hard.fragment, /sample_mask|coverageOf/);
});

test('Compose_FragmentNeedsWhatVertexDoesNotGive_Throws', () => {
  // Act
  const build = () => compose('fn main() {\n  clipPosition = vec4f(0);\n}\n', FRAGMENT);

  // Assert
  assert.throws(build, /vP/);
});
