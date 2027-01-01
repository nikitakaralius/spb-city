import { Numbers } from './values.ts';

export const PASS = 1;
export const DRAW = 2;
export const COPY = 3;
export const MIPMAPS = 4;
export const RESOLVE_DEPTH = 5;
export const PRESENT = 6;
export const FILL = 7;
export const PROBE_BEGIN = 8;
export const PROBE_END = 9;

/** Команды движку: растут по мере кадра, память одна на все кадры. */
export class CommandList {
  length = 0;
  #numbers = new Numbers(1 << 16);

  #grow(extra: number) {
    if (this.length + extra <= this.#numbers.floats.length) return;
    const larger = new Numbers((this.length + extra) * 2);
    larger.floats.set(this.#numbers.floats);
    this.#numbers = larger;
  }

  push(...words: number[]) {
    this.#grow(words.length);
    for (const word of words) this.#numbers.integers[this.length++] = word;
  }

  pushFloats(...values: number[]) {
    this.#grow(values.length);
    for (const value of values) this.#numbers.floats[this.length++] = value;
  }

  /** Место под столько чисел: пишет их тот, кто просил, сразу в integers. */
  reserve(count: number) {
    this.#grow(count);
    const start = this.length;
    this.length += count;
    return start;
  }

  get integers() {
    return this.#numbers.integers;
  }

  /** Дописывает признаки в уже готовую команду. */
  mark(at: number, flags: number) {
    this.#numbers.integers[at] |= flags;
  }

  get words() {
    return new Uint32Array(this.#numbers.floats.buffer, 0, this.length);
  }
}

/** Числа шейдеров за одну отправку: куски начинаются с шага, которого требует видеокарта. */
export class NumberList {
  /** занято, в числах по 4 байта */
  length = 0;
  numbers = new Numbers(1 << 18);
  #step: number;

  constructor(alignment: number) {
    this.#step = Math.max(4, alignment / 4);
  }

  #grow() {
    if (this.length <= this.numbers.floats.length) return;
    const larger = new Numbers(this.length * 2);
    larger.floats.set(this.numbers.floats);
    this.numbers = larger;
  }

  /** Место под кусок такой длины, заполненное нулями. */
  take(size: number) {
    const start = this.length;
    this.length = Math.ceil((start + Math.max(4, size)) / this.#step) * this.#step;
    this.#grow();
    // WebGL читает незаданное значение нулём; мусор в числе повторов цикла вешает видеокарту
    this.numbers.floats.fill(0, start, this.length);
    return start;
  }

  /** Место под такой же кусок, как уже лежащий с этого места, вместе с его числами. */
  copy(from: number, size: number) {
    const start = this.length;
    this.length = Math.ceil((start + Math.max(4, size)) / this.#step) * this.#step;
    this.#grow();
    this.numbers.floats.copyWithin(start, from, from + this.length - start);
    return start;
  }

  get used() {
    return this.numbers.bytes.subarray(0, this.length * 4);
  }
}
