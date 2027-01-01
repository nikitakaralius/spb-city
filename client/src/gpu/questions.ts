import type { Engine } from './engine.ts';

/** Вопрос игры видеокарте: сколько заняли кадры с from по to или видно ли нарисованное. */
export interface Question {
  isTime: boolean;
  from: number;
  to: number;
  answer: number | null;
}

const KEPT = 240;

/** Раздаёт ответы видеокарты вопросам игры. Ответ приходит позже отправки на несколько кадров. */
export const createQuestions = (engine: Pick<Engine, 'answers'>, turn: () => number) => {
  const times = new Map<number, number | null>();
  const seen = new Map<number, number | null>();
  let open: Question | null = null;
  let ended: Question | null = null;

  const receive = () => {
    const answers = engine.answers();
    for (let i = 0; i < answers.length; i += 3) {
      const at = answers[i];
      if (times.has(at)) times.set(at, Math.max(0, answers[i + 1]));
      if (seen.has(at)) seen.set(at, answers[i + 2]);
    }
    for (const known of [times, seen]) for (const at of known.keys()) if (at < turn() - KEPT) known.delete(at);
  };

  const sumTimes = ({ from, to }: Question) => {
    let sum = 0;
    for (let at = from; at <= to; at++) {
      const time = times.get(at);
      // потерянный ответ держать игру не должен
      if (time === null && at >= turn() - KEPT) return null;
      sum += time ?? 0;
    }
    return sum * 1e6;
  };

  return {
    create: (): Question => ({ isTime: false, from: 0, to: Infinity, answer: null }),
    beginTime: (question: Question) => {
      Object.assign(question, { isTime: true, from: turn(), to: Infinity, answer: null });
      open = question;
    },
    endTime: () => {
      if (open) open.to = turn();
      ended = open;
      open = null;
    },
    askVisible: (question: Question) => {
      Object.assign(question, { isTime: false, from: turn(), to: turn(), answer: null });
      seen.set(turn(), null);
    },
    /** Мерить ли отправку, которая сейчас уйдёт. */
    isTimed: () => {
      const isNeeded = !!open || ended?.to === turn();
      if (isNeeded) times.set(turn(), null);
      return isNeeded;
    },
    /** null: ответа ещё нет. Время в наносекундах, как в WebGL. */
    answer: (question: Question) => {
      if (question.answer !== null) return question.answer;
      if (question.to >= turn()) return null;
      receive();
      const isLost = question.from < turn() - KEPT;
      return (question.answer = question.isTime ? sumTimes(question) : (seen.get(question.from) ?? (isLost ? 1 : null)));
    },
  };
};

export type Questions = ReturnType<typeof createQuestions>;
