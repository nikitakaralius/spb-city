import { vectorLength } from '../math/vector-length.ts';
import { packedFountainsPacked } from './fountains.data.ts';

/** чаша фонтана, у прямоугольной есть размеры, поворот и ряды струй */
export interface Fountain {
  x: number;
  y: number;
  r: number;
  outline?: number[][];
  w?: number;
  basinLength?: number;
  basinWidth?: number;
  cosYaw?: number;
  sinYaw?: number;
  g?: unknown;
}

const packedFountains = packedFountainsPacked;

const VLQ_ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';

export const createVlqReader = (packed: string) => {
  let position = 0;
  const readNumber = () => {
    let accumulated = 0;
    let shift = 0;
    let digit;
    do {
      digit = VLQ_ALPHABET.indexOf(packed[position++]);
      accumulated |= (digit & 31) << shift;
      shift += 5;
    } while (digit > 31);
    return accumulated & 1 ? -(accumulated + 1) / 2 : accumulated / 2;
  };
  readNumber.end = () => position >= packed.length;
  return readNumber;
};

let fountainCache: Fountain[] | undefined;

/** список чаш фонтанов с контурами, считается один раз */
export const getFountains = () => {
  if (fountainCache) {
    return fountainCache;
  }
  fountainCache = [];
  const readNumber = createVlqReader(packedFountains);
  let xTicks = 0;
  let yTicks = 0;
  for (; !readNumber.end();) {
    const cornerCount = readNumber();
    xTicks += readNumber();
    yTicks += readNumber();
    const fountain = {
      x: xTicks / 5,
      y: yTicks / 5,
    } as Fountain;
    if (!cornerCount) {
      fountain.r = readNumber() / 5;
    } else {
      let cornerXTicks = xTicks;
      let cornerYTicks = yTicks;
      fountain.outline = [];
      fountain.r = 0;
      for (let i = 0; i < cornerCount; i++) {
        cornerXTicks += readNumber();
        cornerYTicks += readNumber();
        const dx = (cornerXTicks - xTicks) / 5;
        const dy = (cornerYTicks - yTicks) / 5;
        fountain.outline.push([dx, dy]);
        fountain.r = Math.max(fountain.r, vectorLength(dx, dy));
      }
    }
    fountainCache.push(fountain);
  }
  for (const [x, y, basinLength, basinWidth, yawDegrees, jetRows] of rectangularFountains) {
    const cosYaw = Math.cos((yawDegrees * Math.PI) / 180);
    const sinYaw = Math.sin((yawDegrees * Math.PI) / 180);
    fountainCache.push({
      x,
      y,
      w: jetRows,
      basinLength,
      r: basinLength / 2,
      outline: [
        [-1, -1],
        [1, -1],
        [1, 1],
        [-1, 1],
      ].map(([sideX, sideY]) => [
        ((sideX * basinLength) / 2) * cosYaw - ((sideY * basinWidth) / 2) * sinYaw,
        ((sideX * basinLength) / 2) * sinYaw + ((sideY * basinWidth) / 2) * cosYaw,
      ]),
      cosYaw,
      sinYaw,
      basinWidth,
    });
  }
  return fountainCache;
};

const rectangularFountains = [
  [407, -9744.4, 56, 27.6, -91.5, 2],
  [404.4, -9617.5, 56, 27.6, 91.5, 2],
  [450.2, -9718, 40, 8.6, 90, 1],
  [448.6, -9641, 42, 8.6, 90, 1],
  [465.2, -9679.4, 16, 15, 90, 0],
  [2222.6, 1712.5, 52, 13.6, 75, 1],
];

export const extraJets = [[219.5, -8193.2, 16, 2], ...[-4, -3, -2, -1, 1, 2, 3, 4].map((i) => [219.5, -8193.2 + i * 1.15, 5, 2])];
