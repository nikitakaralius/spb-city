import { vertexFormat, widen } from './formats.ts';
import type { BufferAttribute, BufferGeometry, InterleavedBuffer, InterleavedBufferAttribute, TypedArray } from 'three';
import type { Engine } from './engine.ts';

type Source = BufferAttribute | InterleavedBuffer;

/** Массив игры в видеокарте. */
export interface StoredBuffer {
  id: number;
  version: number;
  bytes: number;
  /** в какой отправке его уже читают */
  usedIn: number;
  /** вершин или экземпляров */
  rows: number;
  /** дополненные строки: сколько было мест и сколько стало */
  size: number;
  places: number;
  isNormalized: boolean;
  /** удалён: пользоваться им больше нельзя */
  isGone: boolean;
}

export interface Column {
  format: string;
  offset: number;
  source: Source;
  isInstanced: boolean;
  stride: number;
  /** i или u: в памяти целое, а шейдер ждёт дробное */
  integer: string;
}

/** Как лежат вершины сетки: одинаковые раскладки получают одно имя. */
export interface Layout {
  /** у одинаковых раскладок одно число */
  id: number;
  key: string;
  columns: { [attribute: string]: Column };
  /** по чему видно, что столбцы сетки заменили */
  attributes: (BufferAttribute | InterleavedBufferAttribute)[];
  /** сетку удалили: если её нарисуют снова, всё загружается заново */
  isGone: boolean;
}

const bytesOf = (array: TypedArray) => new Uint8Array(array.buffer, array.byteOffset, array.byteLength);

/** Запись в буфер идёт кусками по четыре байта. */
const padded = (bytes: Uint8Array) => {
  if (!(bytes.byteLength % 4)) return bytes;
  const whole = new Uint8Array(Math.ceil(bytes.byteLength / 4) * 4);
  whole.set(bytes);
  return whole;
};

const sourceOf = (attribute: BufferAttribute | InterleavedBufferAttribute) =>
  (attribute as InterleavedBufferAttribute).isInterleavedBufferAttribute ? (attribute as InterleavedBufferAttribute).data : (attribute as BufferAttribute);

interface Parts {
  engine: Engine;
  /** отправить накопленное: там читают буфер, который сейчас перепишут */
  flush(): void;
  /** номер текущей отправки */
  turn(): number;
  /** удалить после отправки */
  discard(id: number): void;
}

/** Вершины и индексы игры: загружает новое, обновляет изменённое. */
export const createBuffers = ({ engine, flush, turn, discard }: Parts) => {
  const stored = new WeakMap<Source, StoredBuffer>();
  const layouts = new WeakMap<BufferGeometry, Layout>();
  const ids = new Map<string, number>();

  const upload = (source: Source, buffer: StoredBuffer) => {
    const array = source.array as TypedArray;
    const isWidened = buffer.places !== buffer.size;
    const { updateRanges } = source;
    if (isWidened) {
      engine.write_buffer(buffer.id, 0, padded(bytesOf(widen(array, buffer.size, buffer.places, buffer.isNormalized))));
    } else if (!updateRanges.length || buffer.version < 0) {
      engine.write_buffer(buffer.id, 0, padded(bytesOf(array)));
    } else {
      const bytes = bytesOf(array);
      for (const { start, count } of updateRanges) {
        const from = (start * array.BYTES_PER_ELEMENT) & ~3;
        const to = Math.min(bytes.byteLength, Math.ceil(((start + count) * array.BYTES_PER_ELEMENT) / 4) * 4);
        if (to > from) engine.write_buffer(buffer.id, from, padded(bytes.subarray(from, to)));
      }
    }
    source.clearUpdateRanges();
    buffer.version = source.version;
    (source as BufferAttribute).onUploadCallback();
  };

  /** Буфер массива, свежий. */
  const store = (source: Source, isIndex: boolean, size: number, isNormalized: boolean) => {
    let buffer = stored.get(source);
    if (buffer && buffer.version === source.version) return buffer;
    const array = source.array as TypedArray;
    if (buffer && array.length && buffer.bytes !== array.byteLength) {
      buffer.isGone = true;
      discard(buffer.id);
      buffer = undefined;
    }
    if (buffer) {
      if (buffer.usedIn === turn()) flush();
    } else {
      const isSingle = !isIndex && !(source as InterleavedBuffer).isInterleavedBuffer;
      const places = isSingle ? vertexFormat(array, size, isNormalized).size : size;
      const bytes = (array.byteLength / size) * places;
      const id = engine.buffer(Math.max(4, bytes), isIndex);
      buffer = { id, version: -1, bytes: array.byteLength, usedIn: -1, rows: source.count, size, places, isNormalized, isGone: false };
      stored.set(source, buffer);
    }
    upload(source, buffer);
    return buffer;
  };

  const forget = (source: Source) => {
    const buffer = stored.get(source);
    if (!buffer) return;
    stored.delete(source);
    buffer.isGone = true;
    discard(buffer.id);
  };

  const forgetGeometry = ({ target }: { target: BufferGeometry }) => {
    target.removeEventListener('dispose', forgetGeometry);
    if (target.index) forget(target.index);
    for (const name in target.attributes) forget(sourceOf(target.attributes[name] as BufferAttribute));
    const layout = layouts.get(target);
    if (layout) layout.isGone = true;
    layouts.delete(target);
  };

  const readLayout = (geometry: BufferGeometry): Layout => {
    const columns: Layout['columns'] = {};
    const attributes: Layout['attributes'] = [];
    const shared: Source[] = [];
    let key = '';
    for (const name in geometry.attributes) {
      const attribute = geometry.attributes[name] as BufferAttribute | InterleavedBufferAttribute;
      const source = sourceOf(attribute);
      const array = source.array as TypedArray;
      const isInterleaved = source !== attribute;
      const { format, size } = vertexFormat(array, attribute.itemSize, attribute.normalized);
      const stride = (isInterleaved ? (source as InterleavedBuffer).stride : size) * array.BYTES_PER_ELEMENT;
      const offset = isInterleaved ? (attribute as InterleavedBufferAttribute).offset * array.BYTES_PER_ELEMENT : 0;
      const marks = source as { isInstancedBufferAttribute?: boolean; isInstancedInterleavedBuffer?: boolean };
      const isInstanced = !!(marks.isInstancedBufferAttribute || marks.isInstancedInterleavedBuffer);
      const integer = format.startsWith('uint') ? 'u' : format.startsWith('sint') ? 'i' : '';
      columns[name] = { format, offset, source, isInstanced, stride, integer };
      attributes.push(attribute);
      if (!shared.includes(source)) shared.push(source);
      key += `${name}:${format}@${offset}/${stride}${isInstanced ? 'i' : ''}#${shared.indexOf(source)};`;
    }
    let id = ids.get(key);
    if (!id) ids.set(key, (id = ids.size + 1));
    return { id, key, columns, attributes, isGone: false };
  };

  const isSame = (layout: Layout, geometry: BufferGeometry) => {
    let i = 0;
    for (const name in geometry.attributes) if (layout.attributes[i++] !== geometry.attributes[name]) return false;
    return i === layout.attributes.length;
  };

  return {
    store,
    /** Загрузить сетку целиком. */
    storeAll: ({ attributes, index }: BufferGeometry) => {
      for (const name in attributes) {
        const attribute = attributes[name];
        store(sourceOf(attribute as BufferAttribute), false, attribute.itemSize, attribute.normalized);
      }
      if (index) store(index, true, 1, false);
    },
    /** Раскладка вершин сетки. last: какой она была в прошлый раз. */
    layoutOf: (geometry: BufferGeometry, last?: Layout) => {
      if (last && !last.isGone && isSame(last, geometry)) return last;
      if (!last || last.isGone) geometry.addEventListener('dispose', forgetGeometry as () => void);
      const layout = readLayout(geometry);
      layouts.set(geometry, layout);
      return layout;
    },
  };
};

export type Buffers = ReturnType<typeof createBuffers>;
