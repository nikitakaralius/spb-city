import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import { shaderModule } from '../../scripts/wgsl.ts';
import { fillSlots, withDefines } from '../../src/engine/shared/shader-text.ts';

const src = new URL('../../src/', import.meta.url);
const files = readdirSync(src, { recursive: true }).map(String);
const read = (file: string) => readFileSync(new URL(file, src), 'utf8');

test('Module_FileWithInclude_ImportsPartInItsPlace', () => {
  // Act
  const code = shaderModule('var a: f32;\n#include "./part.wgsl"\nvar b: f32;\n');

  // Assert
  assert.equal(code, 'import part0 from "./part.wgsl";\nexport default "var a: f32;\\n" + part0 + "var b: f32;\\n";\n');
});

test('FillSlots_SlotInShader_IsReplacedByChunk', () => {
  // Act
  const text = fillSlots('var a: f32;\n#include <waves>\nvar b: f32;\n', { waves: 'var $&: f32;' });

  // Assert
  assert.equal(text, 'var a: f32;\nvar $&: f32;\nvar b: f32;\n');
});

test('FillSlots_NoSuchSlot_Throws', () => {
  // Act
  const fill = () => fillSlots('var a: f32;\n', { waves: '' });

  // Assert
  assert.throws(fill);
});

test('WithDefines_TwoValues_PutsThemBeforeShader', () => {
  // Act
  const text = withDefines('fn main() {}\n', { HEIGHT: 2.5, COUNT: 3 });

  // Assert
  assert.equal(text, '#define HEIGHT 2.5\n#define COUNT 3\nfn main() {}\n');
});

test('Source_AnyModule_HasNoShaderText', () => {
  // Arrange
  const modules = files.filter((file) => file.endsWith('.ts') && !file.startsWith('engine/page/gpu/wgsl/'));

  // Act
  const withShader = modules.filter((file) => /fn main\(|clipPosition|fragCoord/.test(read(file)));

  // Assert
  assert.deepEqual(withShader, []);
});

test('Shaders_AnyFile_IsUsed', () => {
  // Arrange
  const texts = files.filter((file) => /\.(ts|wgsl)$/.test(file)).map((file) => [file, read(file)]);
  const used = new Set(
    texts.flatMap(([file, text]) =>
      [...text.matchAll(/(?:from ['"]|#include ")([^'"]+\.wgsl)['"]/g)].map(([, path]) => new URL(path, new URL(file, src)).href)),
  );

  // Act
  const forgotten = files.filter((file) => file.endsWith('.wgsl') && !used.has(new URL(file, src).href));

  // Assert
  assert.deepEqual(forgotten, []);
});

test('Shaders_AnyPlaceOnScreen_IsCountedFromCamera', () => {
  // Arrange
  const shaders = files.filter((file) => file.endsWith('.wgsl') && !file.endsWith('gpu/wgsl/prelude.wgsl'));

  // Act
  const aside = shaders.filter((file) => /\buVP \*/.test(read(file)));

  // Assert
  assert.deepEqual(aside, []);
});
