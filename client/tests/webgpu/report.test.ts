import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createReport } from '../../webgpu/report.ts';
import type { Result } from '../../webgpu/bench.ts';

const machine = { gpu: 'Intel', browser: 'Chrome/150', size: '1366 на 768', firstFrame: 2500 };
const run = (total: number) => ({ total, work: 0.1, triangles: 100_000 });
const result = (game: number, probe: number, culled: number, title = 'День'): Result => ({ title, game: run(game), probe: run(probe), culled: run(culled) });

test('createReport_ВыигрышТретьИБольше_ГоворитНасколькоДешевле', () => {
  // Arrange
  const measured = [result(10, 8, 6)];

  // Act
  const { verdict } = createReport(measured, machine);

  // Assert
  assert.match(verdict, /дешевле на 40 %$/);
});

test('createReport_ВыигрышМеньшеПорога_ГоворитЧтоПереезжатьНезачем', () => {
  // Arrange
  const measured = [result(10, 8, 8.5)];

  // Act
  const { verdict } = createReport(measured, machine);

  // Assert
  assert.match(verdict, /20 %, но это меньше/);
});

test('createReport_ПробникДороже_НеВыдаётЭтоЗаВыигрыш', () => {
  // Arrange
  const measured = [result(10, 13, 12)];

  // Act
  const { verdict } = createReport(measured, machine);

  // Assert
  assert.match(verdict, /дороже на 20 %/);
});

test('createReport_НесколькоПогод_ВыводПоСреднему', () => {
  // Arrange
  const measured = [result(10, 5, 5), result(30, 15, 15)];

  // Act
  const { verdict, rows } = createReport(measured, machine);

  // Assert
  assert.match(verdict, /дешевле на 50 %$/);
  assert.equal(rows.length, 2);
});
