/** упакованная модель оружия */
export interface GunModel {
  scale: number;
  palette: number[][];
  parts: Record<string, string>;
  modules?: Record<string, string>;
}

/** детали модели: по девять чисел на вершину */
export type MeshParts = Record<string, number[]>;

const TRIANGLE = 10;
const VERTEX = 9;

const decode = (packed: string) => {
  const text = atob(packed);
  const bytes = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
  return new Int16Array(bytes.buffer);
};

/** Треугольников в модели десятки тысяч, а распаковка идёт посреди игры: временных массивов здесь нет. */
const unpackPart = (packed: string, scale: number, palette: number[][]) => {
  const values = decode(packed);
  const data = new Array<number>((values.length / TRIANGLE) * 3 * VERTEX);
  let to = 0;
  for (let i = 0; i < values.length; i += TRIANGLE) {
    const x = values[i + 1] / scale;
    const y = values[i + 2] / scale;
    const z = values[i + 3] / scale;
    const ux = values[i + 4] / scale - x;
    const uy = values[i + 5] / scale - y;
    const uz = values[i + 6] / scale - z;
    const vx = values[i + 7] / scale - x;
    const vy = values[i + 8] / scale - y;
    const vz = values[i + 9] / scale - z;
    const nx = uy * vz - uz * vy;
    const ny = uz * vx - ux * vz;
    const nz = ux * vy - uy * vx;
    const length = Math.hypot(nx, ny, nz) || 1;
    const [red, green, blue] = palette[values[i]];
    for (let corner = i + 1; corner < i + TRIANGLE; corner += 3) {
      data[to++] = values[corner] / scale;
      data[to++] = values[corner + 1] / scale;
      data[to++] = values[corner + 2] / scale;
      data[to++] = nx / length;
      data[to++] = ny / length;
      data[to++] = nz / length;
      data[to++] = red;
      data[to++] = green;
      data[to++] = blue;
    }
  }
  return data;
};

/** Треугольник упакован десятью числами Int16: номер цвета и три точки. */
export const unpack = ({ scale, palette, parts }: GunModel): MeshParts =>
  Object.fromEntries(Object.entries(parts).map(([name, packed]) => [name, unpackPart(packed, scale, palette)]));

export const unpackModules = ({ modules = {}, ...model }: GunModel) => unpack({ ...model, parts: modules });
