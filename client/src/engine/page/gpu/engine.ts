import { fixVisibilityQueries } from './visibility-fix.ts';

/** Движок на Rust из папки webgpu. На страницу он попадает отдельными файлами, их кладёт scripts/build.ts. */
export interface Engine {
  /** JSON: имя видеокарты, её возможности и шаг чисел в буфере */
  readonly about: string;
  /** размер общих значений в числах */
  share(size: number): void;
  /** Shaders в JSON */
  program(shaders: string): number;
  pipeline(state: string): number;
  free_pipeline(id: number): void;
  buffer(size: number, isIndex: boolean): number;
  write_buffer(id: number, offset: number, data: Uint8Array): void;
  free_buffer(id: number): void;
  image(shape: string): number;
  write_image(id: number, layer: number, mip: number, data: Uint8Array): void;
  free_image(id: number): void;
  sampler(sampling: string): number;
  bindings(program: number, classes: string, textures: Uint32Array, samplers: Uint32Array): number;
  /** прозрачный холст поверх игры: отдаёт его номер, у холста игры ноль */
  overlay(canvas: HTMLCanvasElement): number;
  resize(screen: number, width: number, height: number): void;
  run(commands: Uint32Array, numbers: Uint8Array, turn: number, isTimed: boolean): void;
  /** тройки: номер отправки, миллисекунды, видно ли; -1 там, о чём не спрашивали */
  answers(): Float64Array;
  finished(): Promise<void>;
  /** выполняется, когда видеокарта отвалилась сама */
  lost(): Promise<string>;
}

export interface EngineAbout {
  name: string;
  features: string[];
  alignment: number;
}

/** engine.js, который собирает wasm-bindgen. */
export interface EngineModule {
  default(): Promise<unknown>;
  Engine: { create(canvas: HTMLCanvasElement): Promise<Engine> };
}

/** Место числа, вектора или матрицы в буфере. */
export interface Field {
  name: string;
  kind: string;
  /** длина массива, 0 у одиночного значения */
  count: number;
  /** в числах по 4 байта */
  offset: number;
}

export interface ProgramAbout {
  own: Field[];
  own_size: number;
  textures: { name: string; kind: string; binding: number; in_vertex: boolean; in_fragment: boolean }[];
  attributes: { name: string; kind: string; location: number }[];
  is_points: boolean;
  uses_shared: boolean;
}

/** Собранная пара шейдеров на WGSL. */
export interface Shaders extends ProgramAbout {
  vertex: string;
  fragment: string;
}

/** Папка движка: отпечаток в имени, чтобы браузер не взял файлы от другой сборки. */
export const engineFile = (name: string) => new URL(`${document.documentElement.dataset.engine}/${name}`, document.baseURI).href;

export const loadEngine = async (canvas: HTMLCanvasElement) => {
  fixVisibilityQueries(GPUDevice.prototype, GPUCommandEncoder.prototype);
  const module = (await import(engineFile('engine.js'))) as EngineModule;
  await module.default();
  return module.Engine.create(canvas);
};
