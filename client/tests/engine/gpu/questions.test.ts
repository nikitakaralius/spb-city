import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createQuestions } from '../../../src/engine/page/gpu/questions.ts';

const createCase = () => {
  const state = { turn: 5, answers: [] as number[] };
  const engine = { answers: () => Float64Array.from(state.answers.splice(0)) };
  return { state, questions: createQuestions(engine, () => state.turn) };
};

test('Answer_TimeOverTwoTurns_SumsThem', () => {
  // Arrange
  const { state, questions } = createCase();
  const question = questions.create();
  questions.beginTime(question);
  questions.isTimed();
  state.turn = 6;
  questions.endTime();
  questions.isTimed();
  state.turn = 7;
  state.answers = [5, 1.5, -1, 6, 2, -1];

  // Act
  const answer = questions.answer(question);

  // Assert
  assert.equal(answer, 3.5e6);
});

test('Answer_NotArrivedYet_IsNull', () => {
  // Arrange
  const { state, questions } = createCase();
  const question = questions.create();
  questions.askVisible(question);
  state.turn = 6;

  // Act
  const before = questions.answer(question);
  state.answers = [5, -1, 0];
  const after = questions.answer(question);

  // Assert
  assert.deepEqual([before, after], [null, 0]);
});

test('IsTimed_AfterEnd_StopsNextTurn', () => {
  // Arrange
  const { state, questions } = createCase();
  questions.beginTime(questions.create());
  questions.endTime();

  // Act
  const current = questions.isTimed();
  state.turn = 6;
  const next = questions.isTimed();

  // Assert
  assert.deepEqual([current, next], [true, false]);
});
