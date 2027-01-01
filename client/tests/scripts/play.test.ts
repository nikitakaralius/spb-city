import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createActions } from '../../scripts/play/actions.ts';
import { parseHold, parsePlan, parseStep, STEPS } from '../../scripts/play/steps.ts';
import type { Browser } from '../../scripts/play/browser.ts';

test('ParsePlan_StepsAndFlags_KeepsOrderAndSettings', () => {
  // Act
  const { steps, options } = parsePlan(['at:1,2,3', '--battle', 'car', '--limit=30', 'snap:двор', '--no-build']);

  // Assert
  assert.deepEqual(steps, [{ name: 'at', value: '1,2,3' }, { name: 'car', value: '' }, { name: 'snap', value: 'двор' }]);
  assert.deepEqual([options.battle, options.phone, options.build, options.limit], [true, false, false, 30]);
});

test('ParseStep_ExpressionWithColons_StaysWhole', () => {
  // Act
  const step = parseStep('js:({ a: 1 })');

  // Assert
  assert.deepEqual(step, { name: 'js', value: '({ a: 1 })' });
});

for (const [word, reason] of [['jump:1', /Нет такого шага/], ['gun', /gun:ak12/], ['--fast', /Нет такой настройки/], ['--limit=0', /Нет такой настройки/]] as const)
  test(`ParsePlan_Wrong${word}_ExplainsWhy`, () => {
    // Act
    const parse = () => parsePlan([word]);

    // Assert
    assert.throws(parse, reason);
  });

test('ParsePlan_BattleOnSite_Refuses', () => {
  // Act
  const parse = () => parsePlan(['--battle', '--url=https://example.com/']);

  // Assert
  assert.throws(parse, /на своём сервере/);
});

test('ParseHold_TwoKeys_SplitsKeysAndTime', () => {
  // Act
  const hold = parseHold('KeyW+KeyD,700');

  // Assert
  assert.deepEqual(hold, { keys: ['KeyW', 'KeyD'], duration: 700 });
  assert.throws(() => parseHold('KeyW'));
});

test('CreateActions_EveryStep_HasAction', () => {
  // Act
  const actions = createActions({} as Browser, () => {});

  // Assert
  assert.deepEqual(Object.keys(actions).sort(), Object.keys(STEPS).sort());
});
