import { average } from './bench.ts';
import type { Result } from './bench.ts';

/** Ради меньшего выигрыша переписывать игру незачем. */
const WORTH = 0.3;
const SMALL = 0.1;

export interface Machine {
  gpu: string;
  browser: string;
  size: string;
  /** мс от открытия страницы до первого кадра пробника */
  firstFrame: number;
}

const number = (value: number, digits = 0) => value.toFixed(digits).replace('.', ',');
const time = (value: number) => `${number(value, 2)} мс`;
const percent = (now: number, was: number) => `${now < was ? '−' : '+'}${number(Math.abs(now / was - 1) * 100)} %`;

const verdictOf = (game: number, best: number) => {
  const saved = 1 - best / game;
  if (saved >= WORTH) return `Через WebGPU тот же город дешевле на ${number(saved * 100)} %`;
  if (saved >= SMALL) return `Через WebGPU дешевле на ${number(saved * 100)} %, но это меньше ${WORTH * 100} %, ради которых стоит переезжать`;
  return saved > -SMALL ? 'Разницы почти нет' : `Через WebGPU дороже на ${number(-saved * 100)} %`;
};

/** Числа превращаются в вывод, таблицу и текст, который пришлют в ответ. */
export const createReport = (results: Result[], machine: Machine) => {
  const { game, probe, culled } = average(results);
  const verdict = verdictOf(game.total, Math.min(probe.total, culled.total));
  const rows = results.map(({ title, ...means }) => ({
    title,
    game: time(means.game.total),
    probe: `${time(means.probe.total)} (${percent(means.probe.total, means.game.total)})`,
    culled: `${time(means.culled.total)} (${percent(means.culled.total, means.game.total)})`,
  }));
  const about = [
    `Процессор на кадр: игра ${time(game.work)}, WebGPU ${time(probe.work)}, с отсечением ${time(culled.work)}`,
    `Треугольников, тысяч: игра ${number(game.triangles / 1000)}, WebGPU ${number(probe.triangles / 1000)}, с отсечением ${number(culled.triangles / 1000)}`,
    `Видеокарта: ${machine.gpu}`,
    `Картинка: ${machine.size}`,
    `Первый кадр: ${number(machine.firstFrame / 1000, 1)} с`,
    `Браузер: ${machine.browser}`,
  ];
  const lines = rows.map((row) => `${row.title}: игра ${row.game}, WebGPU ${row.probe}, с отсечением ${row.culled}`);
  return { verdict, rows, about, text: [`Невский на WebGPU: ${verdict}`, ...lines, ...about].join('\n') };
};
