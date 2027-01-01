import seaWaves from './shaders/sea-waves.wgsl';
import { fillSlots, withDefines } from '../../shared/shader-text.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE } from '../../shared/city/grid.ts';
import { clamp01 } from '../../shared/math/scalar.ts';

const waveSpectrum = [
  [14, 19, 0.085, 0],
  [47, 11.3, 0.07, 2.1],
  [-25, 7.1, 0.05, 4.2],
  [78, 4.4, 0.032, 1.3],
  [-52, 2.7, 0.02, 5.1],
];

const waveComponents = waveSpectrum.map(([directionDegrees, wavelength, amplitude, phase]) => {
  const waveNumber = 6.2831853 / wavelength;
  const angle = (directionDegrees * Math.PI) / 180;
  return [Math.cos(angle) * waveNumber, Math.sin(angle) * waveNumber, Math.sqrt(9.81 * waveNumber), amplitude, phase, wavelength];
});

/** карты воды: клетка 50 м, `map` открытость, `flowMap` и `dir` ещё и течение */
export interface Sea {
  time: number;
  waveStrength: number;
  floodAmount: number;
  map: Uint8Array | null;
  flowMap: Uint8Array | null;
  dir?: Uint8Array;
}

export const sea: Sea = {
  time: 0,
  waveStrength: 1,
  floodAmount: 0,
  map: null,
  flowMap: null,
};

export const SEA_MAP_WIDTH = (TILE_COLUMNS * TILE_SIZE) / 50;

export const SEA_MAP_HEIGHT = (TILE_ROWS * TILE_SIZE) / 50;

export function seaOpenness(x: number, y: number) {
  const openMap = sea.map;
  if (!openMap) {
    return 1;
  }
  const u = Math.min(SEA_MAP_WIDTH - 1.001, Math.max(0, (x - CITY_MIN_X) / 50 - 0.5));
  const v = Math.min(SEA_MAP_HEIGHT - 1.001, Math.max(0, (CITY_MIN_Y + TILE_ROWS * TILE_SIZE - y) / 50 - 0.5));
  const column = u | 0;
  const row = v | 0;
  const fracX = u - column;
  const fracY = v - row;
  const index = row * SEA_MAP_WIDTH + column;
  return (
    ((openMap[index] * (1 - fracX) + openMap[index + 1] * fracX) * (1 - fracY) +
      (openMap[index + SEA_MAP_WIDTH] * (1 - fracX) + openMap[index + SEA_MAP_WIDTH + 1] * fracX) * fracY) /
    255
  );
}

const waveAmplitude = (x: number, y: number) => (0.22 + 0.78 * Math.max(seaOpenness(x, y), sea.floodAmount * 0.45)) * sea.waveStrength;

const bigWaves: [x: number, y: number, startTime: number, strength: number][] = [];

export function addBigWave(x: number, y: number, strength: number) {
  if (!(sea.waveStrength < 0.05)) {
    if (bigWaves.length > 7) {
      bigWaves.shift();
    }
    bigWaves.push([x, y, sea.time, strength]);
  }
}

const bigWaveHeight = (x: number, y: number) => {
  let height = 0;
  for (let i = bigWaves.length; i--;) {
    const wave = bigWaves[i];
    const age = sea.time - wave[2];
    if (age > 16 || age < 0) {
      bigWaves.splice(i, 1);
      continue;
    }
    const distance = vectorLength(x - wave[0], y - wave[1]);
    const phase = (distance - 3 - 8 * age) / 8;
    if (phase > -3 && phase < 3) {
      height += wave[3] * Math.exp(-phase * phase) * Math.cos(phase * 1.7) * Math.sqrt(12 / (12 + distance)) * (1 - age / 16);
    }
  }
  return height;
};

const waveGustFactor = (x: number, y: number, time: number) =>
  0.75 + 0.25 * Math.sin(x * 0.021 + y * 0.034 + time * 0.11) * Math.sin(y * 0.017 - x * 0.029 - time * 0.07);

export function waveHeight(x: number, y: number, time = sea.time) {
  const amplitude = waveAmplitude(x, y) * waveGustFactor(x, y, time);
  let sum = 0;
  for (const wave of waveComponents) {
    const cosine = Math.cos(wave[0] * x + wave[1] * y - wave[2] * time + wave[4]);
    sum += wave[3] * (cosine + 0.3 * (2 * cosine * cosine - 1));
  }
  return sum * amplitude + (bigWaves.length ? bigWaveHeight(x, y) : 0);
}

function waveHeightAndSlope(x: number, y: number, result = [0, 0, 0], time = sea.time) {
  const amplitude = waveAmplitude(x, y) * waveGustFactor(x, y, time);
  let height = 0;
  let slopeX = 0;
  let slopeY = 0;
  for (const wave of waveComponents) {
    const angle = wave[0] * x + wave[1] * y - wave[2] * time + wave[4];
    const cosine = Math.cos(angle);
    const derivative = -Math.sin(angle) * (1 + 1.2 * cosine) * wave[3];
    height += wave[3] * (cosine + 0.3 * (2 * cosine * cosine - 1));
    slopeX += derivative * wave[0];
    slopeY += derivative * wave[1];
  }
  result[0] = height * amplitude;
  result[1] = slopeX * amplitude;
  result[2] = slopeY * amplitude;
  return result;
}

export function flowAt(x: number, y: number, result: number[]) {
  const flowMap = sea.dir;
  result[0] = result[1] = 0;
  if (!flowMap) {
    return result;
  }
  const column = Math.min(SEA_MAP_WIDTH - 1, Math.max(0, Math.floor((x - CITY_MIN_X) / 50)));
  const row = Math.min(SEA_MAP_HEIGHT - 1, Math.max(0, Math.floor((CITY_MIN_Y + TILE_ROWS * TILE_SIZE - y) / 50)));
  const index = (row * SEA_MAP_WIDTH + column) * 4;
  result[0] = flowMap[index + 1] / 127.5 - 1;
  result[1] = flowMap[index + 2] / 127.5 - 1;
  return result;
}

export function iceCoverAt(x: number, y: number) {
  const openness = seaOpenness(x, y);
  const noise =
    0.5 +
    0.3 * Math.sin(x * 0.0061 + 1.7 * Math.sin(y * 0.0043)) * Math.sin(y * 0.0078 + 1.3 * Math.sin(x * 0.0052 + 2)) +
    0.12 * Math.sin(x * 0.031 + y * 0.017) * Math.sin(y * 0.029 - x * 0.011);
  const t = clamp01((noise + (1 - openness) * 0.3 - 0.36) / 0.14);
  return t * t * (3 - 2 * t);
}

const numeral = (number: number) => number.toFixed(6);

/** Одна волна: высота и уклон. Издалека мелкие волны гаснут. */
const addWave = ([x, y, speed, amplitude, phase, wavelength]: number[]) =>
  `  q = (${numeral(x)}) * p.x + (${numeral(y)}) * p.y - ${numeral(speed)} * t + ${numeral(phase)};
  k = cos(q);
  m = ${numeral(amplitude)} * (1.0 - smoothstep(${numeral(wavelength * 0.2)}, ${numeral(wavelength * 0.5)}, c));
  r += m * vec3f(k + 0.3 * (2.0 * k * k - 1.0), -sin(q) * (1.0 + 1.2 * k) * vec2f(${numeral(x)}, ${numeral(y)}));
`;

export const waveShader = withDefines(fillSlots(seaWaves, { waveSum: waveComponents.map(addWave).join('') }), {
  CITY_LEFT: `(${numeral(CITY_MIN_X)})`,
  CITY_WIDTH: numeral(TILE_COLUMNS * TILE_SIZE),
  CITY_TOP: `(${numeral(CITY_MIN_Y + TILE_ROWS * TILE_SIZE)})`,
  CITY_HEIGHT: numeral(TILE_ROWS * TILE_SIZE),
});

/** карта открытости воды и течений */
export function buildSeaMap(waterMask: ArrayLike<number>, maskWidth: number, maskHeight: number, flowLines: { points: ArrayLike<number> }[]) {
  const cellCount = SEA_MAP_WIDTH * SEA_MAP_HEIGHT;
  const openness = new Float32Array(cellCount);
  const scratch = new Float32Array(cellCount);
  const rgba = new Uint8Array(cellCount * 4);
  const openBytes = new Uint8Array(cellCount);
  for (let row = 0; row < SEA_MAP_HEIGHT; row++) {
    for (let column = 0; column < SEA_MAP_WIDTH; column++) {
      const source = row * 2 * maskWidth + column * 2;
      openness[row * SEA_MAP_WIDTH + column] =
        (waterMask[source] + waterMask[source + 1] + waterMask[source + maskWidth] + waterMask[source + maskWidth + 1]) / 1020;
    }
  }
  const boxBlur = (input: Float32Array, output: Float32Array, step: number, lineStep: number, lineLength: number, lineCount: number) => {
    for (let line = 0; line < lineCount; line++) {
      let sum = 0;
      for (let i = -3; i < lineLength; i++) {
        if (i + 3 < lineLength) {
          sum += input[line * lineStep + (i + 3) * step];
        }
        if (i - 4 >= 0) {
          sum -= input[line * lineStep + (i - 4) * step];
        }
        if (i >= 0) {
          output[line * lineStep + i * step] = sum / 7;
        }
      }
    }
  };
  boxBlur(openness, scratch, 1, SEA_MAP_WIDTH, SEA_MAP_WIDTH, SEA_MAP_HEIGHT);
  boxBlur(scratch, openness, SEA_MAP_WIDTH, 1, SEA_MAP_HEIGHT, SEA_MAP_WIDTH);
  const flowX = new Float32Array(cellCount);
  const flowY = new Float32Array(cellCount);
  for (const { points } of flowLines) {
    for (let i = 0; i < points.length - 2; i += 2) {
      const dx = points[i + 2] - points[i];
      const dy = points[i + 3] - points[i + 1];
      const segmentLength = Math.sqrt(dx * dx + dy * dy);
      if (!segmentLength) {
        continue;
      }
      const steps = Math.ceil(segmentLength / 60);
      for (let k = 0; k < steps; k++) {
        const t = (k + 0.5) / steps;
        const column = Math.floor((points[i] + dx * t - CITY_MIN_X) / 50);
        const row = Math.floor((CITY_MIN_Y + TILE_ROWS * TILE_SIZE - points[i + 1] - dy * t) / 50);
        for (let rowStep = -7; rowStep < 8; rowStep++) {
          for (let columnStep = -7; columnStep < 8; columnStep++) {
            const x = column + columnStep;
            const y = row + rowStep;
            if (x < 0 || y < 0 || x >= SEA_MAP_WIDTH || y >= SEA_MAP_HEIGHT) {
              continue;
            }
            const weight =
              segmentLength /
              steps /
              (1 + (columnStep * columnStep + rowStep * rowStep) * (columnStep * columnStep + rowStep * rowStep) * 0.3);
            flowX[y * SEA_MAP_WIDTH + x] += (dx / segmentLength) * weight;
            flowY[y * SEA_MAP_WIDTH + x] += (dy / segmentLength) * weight;
          }
        }
      }
    }
  }
  for (let i = 0; i < cellCount; i++) {
    const open = Math.min(1, Math.max(0, (openness[i] - 0.13) / 0.5));
    const flowLength = vectorLength(flowX[i], flowY[i]);
    const inverse = flowLength > 0.5 ? 1 / flowLength : 0;
    openBytes[i] = rgba[i * 4] = open * 255;
    rgba[i * 4 + 1] = 127.5 + flowX[i] * inverse * 127;
    rgba[i * 4 + 2] = 127.5 + flowY[i] * inverse * 127;
    rgba[i * 4 + 3] = 255;
  }
  sea.map = openBytes;
  sea.flowMap = sea.dir = rgba;
  return rgba;
}

export const sinHash = (x: number, y: number) => {
  const wave = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
  return wave - Math.floor(wave);
};

export const waves = {
  seaMapHeight: SEA_MAP_HEIGHT,
  seaMapWidth: SEA_MAP_WIDTH,
  sea,
  waveShader,
  waveComponents,
  bigWave: addBigWave,
  flowAt,
  iceAt: iceCoverAt,
  openAt: seaOpenness,
  seaAmp: waveAmplitude,
  seaMap: buildSeaMap,
  waveH: waveHeight,
  waveN: waveHeightAndSlope,
};
