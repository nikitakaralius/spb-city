/** Движок на Rust: его делает webgpu/build.sh и кладёт рядом со страницей. */
export interface Probe {
  readonly about: string;
  resize(width: number, height: number): void;
  survivors(): Promise<number>;
  mood(name: string): void;
  advance(seconds: number): void;
  cull(isOn: boolean): void;
  draw(x: number, y: number, height: number, yaw: number, pitch: number): Uint32Array;
  repeat(x: number, y: number, height: number, yaw: number, pitch: number, part: string, times: number): Uint32Array;
  tiles(): string[];
  finish(): Promise<void>;
}

interface Renderer {
  default(): Promise<unknown>;
  Probe: { create(canvas: HTMLCanvasElement, city: Uint8Array, materials: string): Promise<Probe> };
}

/** Адрес неизвестен сборщику: файл появляется после неё. */
const ADDRESS = './renderer.js';

export const loadRenderer = async () => {
  const renderer = (await import(ADDRESS)) as Renderer;
  await renderer.default();
  return renderer.Probe;
};
