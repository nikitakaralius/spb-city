/** Сетка, нарезанная по порядку на куски; у каждого своя коробка: середина и половины сторон. */
export interface Chunks {
  /** строк (индексов или экземпляров) в куске */
  size: number;
  /** всего строк */
  rows: number;
  /** по шесть чисел на кусок: x, y, z середины и половины сторон; последняя коробка общая */
  boxes: Float32Array;
}

type Numbers = ArrayLike<number>;

/** Меньше стольких строк резать незачем. */
const SMALLEST = 2;

class Box {
  #low = [Infinity, Infinity, Infinity];
  #high = [-Infinity, -Infinity, -Infinity];

  add(x: number, y: number, z: number, reach: number) {
    const low = this.#low;
    const high = this.#high;
    if (x - reach < low[0]) low[0] = x - reach;
    if (y - reach < low[1]) low[1] = y - reach;
    if (z - reach < low[2]) low[2] = z - reach;
    if (x + reach > high[0]) high[0] = x + reach;
    if (y + reach > high[1]) high[1] = y + reach;
    if (z + reach > high[2]) high[2] = z + reach;
  }

  join(box: Box) {
    for (let axis = 0; axis < 3; axis++) {
      this.#low[axis] = Math.min(this.#low[axis], box.#low[axis]);
      this.#high[axis] = Math.max(this.#high[axis], box.#high[axis]);
    }
  }

  write(to: Float32Array, at: number) {
    for (let axis = 0; axis < 3; axis++) {
      to[at + axis] = (this.#low[axis] + this.#high[axis]) / 2;
      to[at + axis + 3] = (this.#high[axis] - this.#low[axis]) / 2;
    }
  }
}

const slice = (rows: number, size: number, measure: (box: Box, row: number) => void): Chunks | null => {
  const count = Math.ceil(rows / size);
  if (count < SMALLEST) return null;
  const boxes = new Float32Array((count + 1) * 6);
  const whole = new Box();
  for (let chunk = 0; chunk < count; chunk++) {
    const box = new Box();
    const end = Math.min(rows, (chunk + 1) * size);
    for (let row = chunk * size; row < end; row++) measure(box, row);
    box.write(boxes, chunk * 6);
    whole.join(box);
  }
  whole.write(boxes, count * 6);
  return { size, rows, boxes };
};

/** Треугольники сетки: по индексам, место вершины в первых трёх числах строки. */
export const sliceTriangles = (index: Numbers, places: Numbers, width: number, size: number) =>
  slice(index.length, size, (box, row) => {
    const at = index[row] * width;
    box.add(places[at], places[at + 1], places[at + 2], 0);
  });

/** Предметы: место в iA, размер по осям в iB, reach это радиус самой сетки. */
export const sliceThings = (places: Numbers, sizes: Numbers, rows: number, reach: number, size: number) =>
  slice(rows, size, (box, row) => {
    const at = row * 4;
    const scale = Math.max(Math.abs(sizes[at]), Math.abs(sizes[at + 1]), Math.abs(sizes[at + 2]));
    box.add(places[at], places[at + 1], places[at + 2], reach * scale);
  });

/** Трава: пучок не выше и не шире reach. */
export const sliceTufts = (places: Numbers, rows: number, reach: number, size: number) =>
  slice(rows, size, (box, row) => box.add(places[row * 4], places[row * 4 + 1], places[row * 4 + 2], reach));

const WALL_UNIT = 0.05;
/** карниз выступает над стеной и вперёд */
const WALL_REACH = 1.2;

/** Стены: aE это концы x, z, x, z, aY низ и верх; единица двадцатая метра. */
export const sliceWalls = (ends: Numbers, heights: Numbers, rows: number, size: number) =>
  slice(rows, size, (box, row) => {
    const at = row * 4;
    const low = heights[at] * WALL_UNIT;
    const high = heights[at + 1] * WALL_UNIT;
    box.add(ends[at] * WALL_UNIT, low, ends[at + 1] * WALL_UNIT, WALL_REACH);
    box.add(ends[at + 2] * WALL_UNIT, high, ends[at + 3] * WALL_UNIT, WALL_REACH);
  });

/** Плоскости обзора в мерках сетки: по четыре числа, внутри значение не меньше нуля. toScreen и place по столбцам. */
export const writeLocalPlanes = (to: Float32Array, toScreen: Numbers, place: Numbers) => {
  const m = new Float64Array(16);
  for (let column = 0; column < 4; column++)
    for (let row = 0; row < 4; row++) {
      let sum = 0;
      for (let i = 0; i < 4; i++) sum += toScreen[i * 4 + row] * place[column * 4 + i];
      m[column * 4 + row] = sum;
    }
  for (let plane = 0; plane < 6; plane++) {
    const axis = plane >> 1;
    const sign = plane & 1 ? -1 : 1;
    for (let i = 0; i < 4; i++) to[plane * 4 + i] = m[i * 4 + 3] + sign * m[i * 4 + axis];
  }
};

const OUTSIDE = 0;
const CROSSING = 1;
const INSIDE = 2;

/** Где коробка: снаружи обзора, на краю или целиком внутри. */
const placeOf = (boxes: Float32Array, at: number, planes: Float32Array, margin: number) => {
  let place = INSIDE;
  for (let p = 0; p < 24; p += 4) {
    const a = planes[p];
    const b = planes[p + 1];
    const c = planes[p + 2];
    const middle = a * boxes[at] + b * boxes[at + 1] + c * boxes[at + 2] + planes[p + 3];
    const reach = Math.abs(a) * (boxes[at + 3] + margin) + Math.abs(b) * (boxes[at + 4] + margin) + Math.abs(c) * (boxes[at + 5] + margin);
    if (middle + reach < 0) return OUTSIDE;
    if (middle - reach < 0) place = CROSSING;
  }
  return place;
};

/** Лишний вызов дороже одного невидимого куска, поэтому через такой промежуток куски тоже склеиваются. */
const BRIDGE = 1;

/** Видимые участки строк от first до end, парами начало и длина. Соседние видимые куски склеены. */
export const findSeen = ({ size, rows, boxes }: Chunks, planes: Float32Array, margin: number, first: number, end: number) => {
  const ranges: number[] = [];
  const last = Math.min(end, rows);
  const whole = placeOf(boxes, boxes.length - 6, planes, margin);
  if (whole === OUTSIDE || last <= first) return ranges;
  if (whole === INSIDE) return [first, last - first];
  let from = -1;
  let to = -1;
  for (let chunk = Math.floor(first / size); chunk * size < last; chunk++) {
    if (placeOf(boxes, chunk * 6, planes, margin) === OUTSIDE) continue;
    const start = Math.max(first, chunk * size);
    if (from >= 0 && start - to > BRIDGE * size) {
      ranges.push(from, to - from);
      from = -1;
    }
    if (from < 0) from = start;
    to = Math.min(last, (chunk + 1) * size);
  }
  if (from >= 0) ranges.push(from, to - from);
  return ranges;
};
