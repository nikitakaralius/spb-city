import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, test } from 'node:test';

import { findCargo } from '../../scripts/cargo.ts';
import { findPushes, isForbiddenScript } from '../../scripts/claude/rules.ts';
import { beginCheck, hasOnlyTexts, isHeadVerified } from '../../scripts/claude/verified.ts';

let folder: string;

const git = (...args: string[]) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'commit.gpgsign=false', ...args], { cwd: folder, stdio: 'ignore' });
const commit = (file: string, text: string) => {
  writeFileSync(join(folder, file), text);
  git('add', file);
  git('commit', '-m', file);
};

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), 'spb-guard-'));
  git('init', '-b', 'main');
  commit('a.ts', '1');
  git('update-ref', 'refs/remotes/origin/main', 'HEAD');
});

afterEach(() => rmSync(folder, { recursive: true, force: true }));

for (const [file, expected] of [['client/a.js', true], ['a.mjs', true], ['a.d.ts', true], ['client/src/globals.d.ts', false], ['a.ts', false], ['a.json', false]] as const)
  test(`IsForbiddenScript_${file}_${expected}`, () => {
    // Act
    const forbidden = isForbiddenScript(file);

    // Assert
    assert.equal(forbidden, expected);
  });

for (const [command, expected] of [
  ['git push', [{ folder: '/r', target: null }]],
  ['cd /x && git push origin HEAD:main 2>&1 | tail -2', [{ folder: '/x', target: 'main' }]],
  ['git -C sub push -u origin feature', [{ folder: '/r/sub', target: 'feature' }]],
  ['GIT_TRACE=1 git push --force origin +main', [{ folder: '/r', target: 'main' }]],
  ['git commit -m "git push origin main"', []],
  ['echo git push', []],
  ['git stash push', []],
] as const)
  test(`FindPushes_${command}_FindsTarget`, () => {
    // Act
    const pushes = findPushes(command, '/r');

    // Assert
    assert.deepEqual(pushes, expected);
  });

test('IsHeadVerified_CommitOfCheckedFiles_IsTrue', () => {
  // Arrange
  writeFileSync(join(folder, 'b.ts'), '2');

  // Act
  const confirmed = beginCheck(folder).confirm();
  git('add', 'b.ts');
  git('commit', '-m', 'b');

  // Assert
  assert.ok(confirmed && isHeadVerified(folder));
});

test('IsHeadVerified_ChangedAfterCheck_IsFalse', () => {
  // Arrange
  beginCheck(folder).confirm();

  // Act
  commit('a.ts', '3');

  // Assert
  assert.equal(isHeadVerified(folder), false);
});

test('Confirm_FilesChangedDuringCheck_IsFalse', () => {
  // Arrange
  const check = beginCheck(folder);
  writeFileSync(join(folder, 'a.ts'), '4');

  // Act
  const confirmed = check.confirm();

  // Assert
  assert.equal(confirmed, false);
});

test('HasOnlyTexts_CodeAfterText_IsFalse', () => {
  // Arrange
  commit('README.md', 'x');
  const before = hasOnlyTexts(folder);

  // Act
  commit('a.ts', '5');

  // Assert
  assert.deepEqual([before, hasOnlyTexts(folder)], [true, false]);
});

test('FindCargo_NotInPath_LooksInUsualPlaces', () => {
  // Act
  const found = findCargo('/nowhere', ['/a', '/b'], (file) => file.startsWith('/b'));

  // Assert
  assert.equal(found, '/b');
});
