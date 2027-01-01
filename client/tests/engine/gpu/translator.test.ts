import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createTranslator } from '../../../src/engine/page/gpu/translator.ts';
import type { Order, Translation } from '../../../src/engine/page/gpu/translator.ts';

const createCase = () => {
  const orders: Order[] = [];
  const worker = {
    onmessage: null as ((event: { data: Translation }) => void) | null,
    onerror: null as ((event: unknown) => void) | null,
    postMessage: (order: Order) => void orders.push(order),
  };
  const translator = createTranslator(() => worker);
  translator.start('[]');
  return { orders, worker, translator };
};

test('Ask_SameShaderTwice_OrdersOnce', () => {
  // Arrange
  const { orders, translator } = createCase();

  // Act
  translator.ask('1|2|{}', 'v', 'f', '{}');
  translator.ask('1|2|{}', 'v', 'f', '{}');

  // Assert
  assert.equal(orders.length, 1);
});

test('Settled_AllAnswered_GivesTexts', async () => {
  // Arrange
  const { worker, translator } = createCase();
  translator.ask('a', 'v', 'f', '{}');
  const settled = translator.settled();

  // Act
  worker.onmessage!({ data: { key: 'a', text: 'готово' } });
  await settled;

  // Assert
  assert.deepEqual([translator.get('a'), translator.pending], ['готово', 0]);
});

test('Ask_BrokenWorker_RefusesAndFreesWaiting', async () => {
  // Arrange
  const { worker, translator } = createCase();
  translator.ask('a', 'v', 'f', '{}');
  const settled = translator.settled();

  // Act
  worker.onerror!('нет файла');
  await settled;

  // Assert
  assert.equal(translator.ask('a', 'v', 'f', '{}'), false);
});
