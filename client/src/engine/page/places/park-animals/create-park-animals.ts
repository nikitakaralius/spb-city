import animalVertex from './shaders/animal.vert.wgsl';
import animalFragment from './shaders/animal.frag.wgsl';
import {
  ANIMAL_PI,
  PARK_PI,
  animalAbs,
  animalMax,
  animalMin,
  parkAbs,
  parkCos,
  parkHypot,
  parkMax,
  parkMin,
  parkRandom,
  parkSin,
} from './kit.ts';
import { BufferAttribute, DynamicDrawUsage, InstancedBufferAttribute, InstancedBufferGeometry, Vector3 } from 'three';
import { animalBehaviors } from './animal-behaviors.ts';
import type { PropShape } from '../../../shared/geometry/prop-shape.ts';
import type { WorldContext } from '../../player/on-foot.ts';

import type { Vec3 } from '../../../shared/math/vec3.ts';
import type { AnimalWorld, Habitat, HomeTree, ParkAnimal } from './animal-behaviors.ts';
import type { EngineMesh } from '../../render/draw-batching.ts';
import type { EngineMaterial } from '../../render/materials.ts';
import type { DrawProp } from '../../../shared/geometry/prop-shape.ts';

type ToGeometry = WorldContext['proto'];

/** часть тела: рисунок, номер сустава или сустав и вес по точке, опора сустава, цвет по точке */
type AnimalPart = [
  draw: DrawProp,
  group: number | ((point: number[]) => number[]),
  pivot: number[],
  colorOf?: ((point: number[]) => number[]) | 0,
];

/** номер зверя для размытия движения в кадре */
export type TrackMotion = (who: object, x: number, y: number, z: number) => number;

/** общие заготовки моделей, которыми рисуется енот */
interface AnimalKit {
  join: typeof mergeAnimalParts;
  ring: typeof animalRingXY;
  flat: typeof animalRingXZ;
  eye: typeof animalEyes;
}

interface AnimalKindSpec {
  createModel: (toGeometry: ToGeometry) => { g: InstancedBufferGeometry; headPivot: number[] };
  /** сколько зверей рисовать на каждом качестве */
  maxCounts: number[];
  top: number;
}

type ParkAnimalsWorld = Pick<
  WorldContext,
  'add' | 'proto' | 'player' | 'tiles' | 'tileOf' | 'ground' | 'water' | 'isInsideBuilding' | 'waterLevel' | 'mode' | 'toast'
>;

interface ParkAnimalsOptions extends ParkAnimalsWorld {
  sharedUniforms: object;
  /** растёт ли здесь трава; ready: плитка уже подробная */
  lawn: ((x: number, y: number) => unknown) & { ready: (x: number, y: number) => boolean };
  inSol: (x: number, y: number) => unknown;
  /** сила зимы от 0 до 1 */
  win?: () => number;
  qual: WorldContext['qualityLevel'];
  trackMotion?: TrackMotion;
  at?: Habitat[];
}

const smoothBlend = (from: number, to: number, value: number) => {
  const t = animalMin(1, animalMax(0, (value - from) / (to - from)));
  return t * t * (3 - 2 * t);
};

const mixColor = (from: number[], to: number[], t: number) => from.map((channel: number, i: number) => channel + (to[i] - channel) * t);

const raccoonSpawn = {
  kind: 'enot',
  x: 1407.5,
  y: -9718.3,
  z: 0.33,
  a: ANIMAL_PI + 0.12,
  r: 0,
  animalCount: 1,
  isFixed: 1,
};

const raccoonZeroPivot = [0, 0, 0];

const RACCOON_FUR_ALPHA = 0.32;

const raccoonWhite = [1, 1, 1, 0];

const raccoonDarkFur = [0.3, 0.275, 0.245, RACCOON_FUR_ALPHA];

const raccoonLightFur = [0.5, 0.46, 0.41, RACCOON_FUR_ALPHA];

const raccoonBlack = [0.032, 0.028, 0.026, RACCOON_FUR_ALPHA];

const raccoonWhiteFur = [0.92, 0.89, 0.84, RACCOON_FUR_ALPHA];

const raccoonNoseBlack = [0.012, 0.011, 0.011, RACCOON_FUR_ALPHA];

/** сглаживает профиль сплайном в нужное число сечений */
const resampleProfile = (rows: number[][], count: number) =>
  Array.from(
    {
      length: count,
    },
    (unused, i) => {
      const position = (i / (count - 1)) * (rows.length - 1);
      const segment = animalMin(rows.length - 2, Math.floor(position));
      const t = position - segment;
      const rowAt = (index: number) => rows[animalMax(0, animalMin(rows.length - 1, index))];
      const before = rowAt(segment - 1);
      const start = rowAt(segment);
      const end = rowAt(segment + 1);
      const after = rowAt(segment + 2);
      return start.map((unusedValue, k) => {
        const value =
          0.5 *
          (2 * start[k] +
            (end[k] - before[k]) * t +
            (2 * before[k] - 5 * start[k] + 4 * end[k] - after[k]) * t * t +
            (3 * start[k] - before[k] - 3 * end[k] + after[k]) * t * t * t);
        return k > 1 ? animalMax(0.003, value) : value;
      });
    },
  );

/** подробная модель енота с маской и хвостом */
function createRaccoonModel(toGeometry: ToGeometry, { join, ring, flat: flatRing, eye: eyes }: AnimalKit) {
  const parts: AnimalPart[] = [];
  const loftPart = (rows: number[][], sides: number) => (painter: PropShape) =>
    painter.loft(
      rows.map((row) => ring(0, row[1], row[0], row[2], row[3], sides)),
      raccoonWhite,
      1,
    );
  parts.push([
    loftPart(
      resampleProfile(
        [
          [-0.1, 0.16, 0.02, 0.022],
          [-0.078, 0.165, 0.07, 0.075],
          [-0.02, 0.178, 0.105, 0.11],
          [0.06, 0.19, 0.116, 0.12],
          [0.15, 0.192, 0.104, 0.108],
          [0.23, 0.2, 0.084, 0.086],
          [0.29, 0.214, 0.066, 0.068],
          [0.335, 0.228, 0.05, 0.052],
        ],
        15,
      ),
      14,
    ),
    0,
    raccoonZeroPivot,
    (point: number[]) =>
      mixColor(
        raccoonLightFur,
        mixColor(raccoonDarkFur, [0.2, 0.18, 0.16, RACCOON_FUR_ALPHA], smoothBlend(0.27, 0.31, point[1])),
        smoothBlend(0.08, 0.17, point[1]),
      ),
  ]);
  const eyeY = 0.262;
  parts.push([
    loftPart(
      resampleProfile(
        [
          [0.3, 0.24, 0.045, 0.05],
          [0.325, 0.252, 0.072, 0.066],
          [0.355, 0.257, 0.087, 0.072],
          [0.385, 0.254, 0.08, 0.064],
          [0.41, 0.246, 0.057, 0.05],
          [0.432, 0.238, 0.036, 0.035],
          [0.455, 0.233, 0.026, 0.027],
          [0.476, 0.232, 0.02, 0.021],
          [0.49, 0.232, 0.011, 0.012],
        ],
        26,
      ),
      28,
    ),
    1,
    raccoonZeroPivot,
    (point) => {
      const absX = animalAbs(point[0]);
      const y = point[1];
      const z = point[2];
      const isFace = smoothBlend(0.355, 0.368, z);
      let color = mixColor(raccoonLightFur, raccoonDarkFur, smoothBlend(0.23, 0.26, y));
      color = mixColor(
        color,
        raccoonWhiteFur,
        isFace *
          smoothBlend(0.03, 0.045, absX) *
          smoothBlend(eyeY + 0.004, eyeY + 0.01, y + (absX - 0.04) * 0.55) *
          (1 - smoothBlend(eyeY + 0.025, eyeY + 0.033, y)),
      );
      color = mixColor(color, raccoonWhiteFur, smoothBlend(0.418, 0.43, z));
      color = mixColor(color, raccoonWhiteFur, isFace * (1 - smoothBlend(eyeY - 0.032, eyeY - 0.024, y)));
      color = mixColor(
        color,
        raccoonBlack,
        isFace *
          (1 - smoothBlend(0.43, 0.44, z)) *
          smoothBlend(eyeY - 0.034, eyeY - 0.026, y + (absX - 0.03) * 0) *
          (1 - smoothBlend(eyeY + 0.004, eyeY + 0.012, y + (absX - 0.04) * 0.55)) *
          smoothBlend(0.008, 0.016, absX),
      );
      color = mixColor(
        color,
        raccoonBlack,
        isFace * (1 - smoothBlend(0.009, 0.015, absX)) * smoothBlend(0.24, 0.25, y) * (1 - smoothBlend(0.46, 0.47, z)),
      );
      return z > 0.479 ? [...raccoonNoseBlack.slice(0, 3), 0] : color;
    },
  ]);
  parts.push(eyes(0.043, 0.261, 0.42, 0.012));
  parts.push([
    (painter: PropShape) => {
      for (const side of [1, -1]) {
        painter.loft(
          [
            [-0.003, 0.0014],
            [0, 0.0032],
            [0.003, 0.0014],
          ].map(([dy, radius]) => flatRing(side * 0.0475, 0.2655 + dy, 0.4285, radius, radius, 5)),
          [0.8, 0.8, 0.8, 0.95],
          1,
        );
      }
    },
    1,
    raccoonZeroPivot,
  ]);
  parts.push([
    (painter: PropShape) => {
      for (const side of [1, -1]) {
        painter.loft(
          [
            [0, 0.026, 0.013],
            [0.018, 0.027, 0.011],
            [0.034, 0.02, 0.008],
            [0.045, 0.008, 0.004],
          ].map(([dy, halfWidth, halfDepth]) => flatRing(side * (0.056 + dy * 0.35), 0.3 + dy, 0.342 - dy * 0.1, halfWidth, halfDepth, 10)),
          raccoonWhite,
          1,
        );
      }
    },
    1,
    raccoonZeroPivot,
    (point: number[]) => (point[1] > 0.33 ? raccoonWhiteFur : point[2] > 0.345 ? raccoonBlack : raccoonDarkFur),
  ]);
  const tailLength = 0.3;
  const tailRows = resampleProfile(
    [
      [0, 0.03, 0.03],
      [0.05, 0.046, 0.044],
      [0.13, 0.054, 0.05],
      [0.21, 0.05, 0.047],
      [0.27, 0.036, 0.034],
      [tailLength, 0.008, 0.008],
    ],
    27,
  );
  parts.push([
    (painter: PropShape) =>
      painter.loft(
        tailRows.map(([along, halfWidth, halfHeight]) => ring(0, 0.15, -along, halfWidth, halfHeight, 11)),
        raccoonWhite,
        1,
      ),
    (point: number[]) => [2, -point[2]],
    [0, 0.15, -0.075],
    (point: number[]) => {
      const along = -point[2];
      return along > 0.252 || (along > 0.035 && (along - 0.035) % 0.055 < 0.024) ? raccoonBlack : raccoonLightFur;
    },
  ]);
  for (const side of [1, -1]) {
    const legPart = (x: number, z: number, rows: number[][]) => (painter: PropShape) =>
      painter.loft(
        rows.map(([y, halfWidth, halfDepth, offsetZ]) =>
          flatRing(x * (z > 0.1 ? 0.5 + animalMin(0.5, y * 2.6) : 1), y, z + offsetZ, halfWidth, halfDepth, 9),
        ),
        raccoonWhite,
        1,
      );
    parts.push([
      legPart(side * 0.058, 0.25, [
        [0.21, 0.03, 0.036, 0],
        [0.16, 0.029, 0.032, 0],
        [0.1, 0.021, 0.022, 0],
        [0.045, 0.016, 0.016, 0.002],
        [0.022, 0.018, 0.019, 0.008],
        [0.004, 0.017, 0.022, 0.016],
        [-0.004, 0.008, 0.012, 0.016],
      ]),
      () => [side > 0 ? 3 : 4, side > 0 ? 0 : 1],
      [0, 0.19, 0.25],
      (point: number[]) => (point[1] < 0.075 ? raccoonBlack : raccoonDarkFur),
    ]);
    for (let toe = 0; toe < 4; toe++) {
      parts.push([
        (painter: PropShape) =>
          painter.loft(
            [
              [-0.02, 0.0045],
              [-0.004, 0.0055],
              [0.012, 0.005],
            ].map(([z, radius]) => flatRing(side * 0.03 + (toe - 1.5) * 0.0095, -z, 0.268, radius, radius, 5)),
            raccoonWhite,
            1,
          ),
        () => [side > 0 ? 3 : 4, side > 0 ? 0 : 1],
        [0, 0.19, 0.25],
        () => raccoonBlack,
      ]);
    }
    parts.push([
      legPart(side * 0.075, 0, [
        [0.21, 0.02, 0.05, 0.02],
        [0.17, 0.038, 0.075, 0.02],
        [0.11, 0.04, 0.072, 0.02],
        [0.06, 0.028, 0.045, 0.008],
        [0.028, 0.022, 0.036, 0.012],
        [0.012, 0.024, 0.056, 0.032],
        [0, 0.022, 0.055, 0.034],
      ]),
      () => [side > 0 ? 5 : 6, 1],
      [0, 0.15, 0],
      (point: number[]) => (point[1] < 0.045 ? raccoonBlack : raccoonDarkFur),
    ]);
  }
  parts.push([
    (painter: PropShape) =>
      painter.loft(
        [
          [-0.024, 0.008],
          [-0.018, 0.02],
          [0, 0.027],
          [0.016, 0.021],
          [0.022, 0.006],
        ].map(([dy, radius]) => flatRing(0, 0 + dy, 0.282, radius, radius, 10)),
        raccoonWhite,
        1,
      ),
    () => [3, 0.5],
    [0, 0.19, 0.25],
    () => [0.5, 0.03, 0.02, 0],
  ]);
  const geometry = join(toGeometry, parts);
  const sizeScale = 1.2;
  for (const attributeName of ['position', 'aV']) {
    (geometry.attributes[attributeName].array as Float32Array).forEach((value, i, array) => {
      array[i] = value * sizeScale;
    });
  }
  (geometry.attributes.aG.array as Float32Array).forEach((value, i, array) => {
    if (i & 1 && array[i - 1] == 2) {
      array[i] = value * sizeScale;
    }
  });
  return {
    g: geometry,
    headPivot: [0, 0.235 * sizeScale, 0.32 * sizeScale],
  };
}

const animalRingXY = (x: number, y: number, z: number, halfWidth: number, halfHeight: number, sides: number) =>
  Array.from(
    {
      length: sides,
    },
    (unused, i) => {
      const angle = ((i + 0.5) / sides) * 2 * PARK_PI;
      return [x + parkCos(angle) * halfWidth, y + parkSin(angle) * halfHeight, z];
    },
  );

const animalRingXZ = (x: number, y: number, z: number, halfWidth: number, halfDepth: number, sides: number) =>
  Array.from(
    {
      length: sides,
    },
    (unused, i) => {
      const angle = ((i + 0.5) / sides) * 2 * PARK_PI;
      return [x + parkCos(angle) * halfWidth, y, z + parkSin(angle) * halfDepth];
    },
  );

/** склеивает части зверя с группами и опорами */
function mergeAnimalParts(toGeometry: ToGeometry, parts: AnimalPart[]) {
  const positions = [];
  const normals = [];
  const colors = [];
  const groups = [];
  const pivots = [];
  const indices = [];
  for (const [draw, group, pivot, colorOf] of parts) {
    const part = toGeometry(draw);
    const partPositions = part.attributes.position.array;
    const partNormals = part.attributes.normal.array;
    const partColors = part.attributes.color.array;
    const firstVertex = positions.length / 3;
    for (let i = 0; i < partPositions.length; i += 3) {
      const point = [partPositions[i], partPositions[i + 1], partPositions[i + 2]];
      const colorOffset = (i / 3) * 4;
      positions.push(...point);
      normals.push(partNormals[i], partNormals[i + 1], partNormals[i + 2]);
      colors.push(
        ...(colorOf
          ? colorOf(point)
          : [partColors[colorOffset], partColors[colorOffset + 1], partColors[colorOffset + 2], partColors[colorOffset + 3]]),
      );
      const groupWeight = typeof group == 'function' ? group(point) : [group, 0];
      groups.push(...groupWeight);
      pivots.push(...pivot);
    }
    for (const index of part.index!.array) {
      indices.push(index + firstVertex);
    }
  }
  const geometry = new InstancedBufferGeometry();
  const setFloatAttribute = (attributeName: string, values: number[], itemSize: number) =>
    geometry.setAttribute(attributeName, new BufferAttribute(new Float32Array(values), itemSize));
  setFloatAttribute('position', positions, 3);
  setFloatAttribute('normal', normals, 3);
  setFloatAttribute('color', colors, 4);
  setFloatAttribute('aG', groups, 2);
  setFloatAttribute('aV', pivots, 3);
  geometry.setIndex(indices);
  geometry.instanceCount = 0;
  return geometry;
}

const zeroPivot = [0, 0, 0];

const animalWhite = [1, 1, 1, 0];

const loftAlongBody =
  (rows: number[][], sides: number, cap = 1) =>
  (painter: PropShape) =>
    painter.loft(
      rows.map((row) => animalRingXY(0, row[1], row[0], row[2], row[3], sides)),
      animalWhite,
      cap,
    );

const animalEyes = (x: number, y: number, z: number, radius: number): AnimalPart => [
  (painter: PropShape) => {
    for (const side of [1, -1]) {
      painter.loft(
        [
          [-1, 0.3],
          [-0.4, 0.9],
          [0.35, 0.95],
          [1, 0.3],
        ].map(([along, widthScale]) =>
          Array.from(
            {
              length: 6,
            },
            (unused, i) => {
              const angle = (i / 6) * 2 * PARK_PI;
              return [
                side * (x + along * radius * 0.55),
                y + parkCos(angle) * radius * widthScale,
                z + parkSin(angle) * radius * widthScale,
              ];
            },
          ),
        ),
        [0.008, 0.006, 0.005, 0.95],
        1,
      );
    }
  },
  1,
  zeroPivot,
];

const animalLeg =
  (x: number, z: number, rows: number[][], sides = 5) =>
  (painter: PropShape) =>
    painter.loft(
      rows.map(([y, halfWidth, halfDepth, offsetZ]) => animalRingXZ(x, y, z + offsetZ, halfWidth, halfDepth, sides)),
      animalWhite,
      1,
    );

/** модель зайца */
function createHareModel(toGeometry: ToGeometry) {
  const brown = [0.17, 0.118, 0.074, 0.2];
  const cream = [0.62, 0.58, 0.52, 0.2];
  const darkTip = [0.03, 0.026, 0.024, 0];
  const bodyColor = (point: number[]) => (point[1] < 0.085 ? cream : point[1] > 0.19 ? [0.135, 0.092, 0.058, 0.2] : brown);
  const parts: AnimalPart[] = [];
  parts.push([
    loftAlongBody(
      [
        [-0.05, 0.1, 0.025, 0.03],
        [-0.025, 0.115, 0.062, 0.07],
        [0.03, 0.13, 0.08, 0.092],
        [0.1, 0.135, 0.076, 0.088],
        [0.17, 0.135, 0.062, 0.074],
        [0.225, 0.15, 0.046, 0.058],
        [0.26, 0.17, 0.032, 0.042],
      ],
      9,
    ),
    0,
    zeroPivot,
    bodyColor,
  ]);
  parts.push([
    loftAlongBody(
      [
        [0.235, 0.195, 0.03, 0.036],
        [0.262, 0.222, 0.045, 0.048],
        [0.3, 0.224, 0.044, 0.044],
        [0.333, 0.21, 0.033, 0.034],
        [0.355, 0.2, 0.022, 0.022],
        [0.363, 0.197, 0.008, 0.008],
      ],
      8,
    ),
    1,
    zeroPivot,
    (point: number[]) => (point[2] > 0.355 ? [0.12, 0.07, 0.05, 0] : point[1] < 0.19 ? cream : brown),
  ]);
  parts.push(animalEyes(0.0405, 0.228, 0.302, 0.0115));
  parts.push([
    (painter: PropShape) => {
      for (const side of [1, -1]) {
        painter.loft(
          [
            [0, 0.011, 0.008],
            [0.03, 0.019, 0.009],
            [0.07, 0.02, 0.008],
            [0.1, 0.013, 0.006],
            [0.122, 0.003, 0.003],
          ].map(([along, halfWidth, halfDepth]) =>
            animalRingXZ(side * (0.018 + along * 0.16), 0.258 + along, 0.262 - along * 0.22, halfWidth, halfDepth, 5),
          ),
          animalWhite,
          1,
        );
      }
    },
    7,
    [0, 0.258, 0.262],
    (point: number[]) => (point[1] > 0.352 ? darkTip : [0.27, 0.19, 0.13, 0.2]),
  ]);
  parts.push([
    (painter: PropShape) =>
      painter.loft(
        [
          [-0.03, 0.012, 0.012],
          [-0.047, 0.024, 0.027],
          [-0.066, 0.02, 0.023],
          [-0.08, 0.006, 0.006],
        ].map(([z, halfWidth, halfHeight]) => animalRingXY(0, 0.12, z, halfWidth, halfHeight, 6)),
        animalWhite,
        1,
      ),
    0,
    zeroPivot,
    (point: number[]) => (point[1] > 0.135 ? darkTip : cream),
  ]);
  for (const side of [1, -1]) {
    parts.push([
      animalLeg(side * 0.036, 0.205, [
        [0.13, 0.02, 0.028, 0],
        [0.07, 0.015, 0.017, -0.004],
        [0.012, 0.013, 0.016, 0],
        [-0.004, 0.015, 0.024, 0.008],
      ]),
      side > 0 ? 3 : 4,
      [0, 0.13, 0.205],
      (point: number[]) => (point[1] < 0.03 ? cream : brown),
    ]);
    parts.push([
      animalLeg(
        side * 0.066,
        0,
        [
          [0.182, 0.004, 0.012, 0.03],
          [0.165, 0.02, 0.042, 0.034],
          [0.13, 0.034, 0.07, 0.035],
          [0.075, 0.032, 0.066, 0.03],
          [0.035, 0.02, 0.045, 0.01],
          [0.018, 0.019, 0.075, 0.045],
          [-0.002, 0.018, 0.078, 0.047],
        ],
        7,
      ),
      side > 0 ? 5 : 6,
      [0, 0.1, 0.01],
      (point: number[]) => (point[1] < 0.028 ? cream : brown),
    ]);
  }
  return {
    g: mergeAnimalParts(toGeometry, parts),
    headPivot: [0, 0.18, 0.24],
  };
}

/** модель белки с орехом */
function createSquirrelModel(toGeometry: ToGeometry) {
  const red = [0.4, 0.125, 0.028, 0.4];
  const orange = [0.42, 0.15, 0.035, 0];
  const cream = [0.68, 0.62, 0.54, 0];
  const darkRed = [0.16, 0.05, 0.018, 0.4];
  const parts: AnimalPart[] = [];
  parts.push([
    loftAlongBody(
      [
        [-0.012, 0.03, 0.012, 0.014],
        [0, 0.036, 0.03, 0.033],
        [0.035, 0.046, 0.036, 0.042],
        [0.075, 0.054, 0.032, 0.037],
        [0.11, 0.064, 0.024, 0.028],
        [0.135, 0.076, 0.018, 0.021],
      ],
      8,
    ),
    0,
    zeroPivot,
    (point: number[]) => (point[1] < 0.03 + point[2] * 0.22 ? cream : red),
  ]);
  parts.push([
    loftAlongBody(
      [
        [0.12, 0.084, 0.016, 0.018],
        [0.137, 0.096, 0.025, 0.025],
        [0.158, 0.096, 0.0245, 0.024],
        [0.178, 0.089, 0.017, 0.017],
        [0.19, 0.085, 0.009, 0.009],
        [0.195, 0.084, 0.003, 0.003],
      ],
      7,
    ),
    1,
    zeroPivot,
    (point: number[]) => (point[2] > 0.19 ? [0.05, 0.02, 0.015, 0] : point[1] < 0.08 ? cream : orange),
  ]);
  parts.push(animalEyes(0.0215, 0.1, 0.161, 0.0072));
  parts.push([
    (painter: PropShape) => {
      for (const side of [1, -1]) {
        painter.loft(
          [
            [0, 0.01, 0.006],
            [0.014, 0.009, 0.005],
            [0.03, 0.004, 0.003],
            [0.052, 0.0008, 0.0008],
          ].map(([along, halfWidth, halfDepth]) =>
            animalRingXZ(side * (0.014 + along * 0.12), 0.115 + along, 0.14 - along * 0.2, halfWidth, halfDepth, 4),
          ),
          animalWhite,
          1,
        );
      }
    },
    1,
    zeroPivot,
    (point: number[]) => (point[1] > 0.14 ? darkRed : orange),
  ]);
  parts.push([
    (painter: PropShape) =>
      painter.loft(
        [
          [0, 0.012, 0.012],
          [0.025, 0.021, 0.02],
          [0.06, 0.032, 0.027],
          [0.1, 0.036, 0.03],
          [0.14, 0.034, 0.028],
          [0.17, 0.024, 0.02],
          [0.19, 0.006, 0.006],
        ].map(([z, halfWidth, halfHeight]) => animalRingXY(0, 0.036, -z, halfWidth, halfHeight, 7)),
        animalWhite,
        1,
      ),
    (point: number[]) => [2, -point[2]],
    [0, 0.036, 0],
    (point: number[]) => (point[1] > 0.05 ? darkRed : red),
  ]);
  for (const side of [1, -1]) {
    parts.push([
      animalLeg(
        side * 0.018,
        0.112,
        [
          [0.055, 0.01, 0.013, 0],
          [0.03, 0.007, 0.008, 0],
          [0.006, 0.006, 0.008, 0.004],
          [-0.002, 0.007, 0.013, 0.008],
        ],
        5,
      ),
      side > 0 ? 3 : 4,
      [0, 0.055, 0.112],
      () => orange,
    ]);
    parts.push([
      animalLeg(
        side * 0.03,
        0.012,
        [
          [0.055, 0.01, 0.02, 0.008],
          [0.035, 0.016, 0.03, 0.008],
          [0.014, 0.011, 0.024, 0.004],
          [0.005, 0.009, 0.028, 0.016],
          [-0.002, 0.009, 0.03, 0.018],
        ],
        6,
      ),
      side > 0 ? 5 : 6,
      [0, 0.035, 0.02],
      (point: number[]) => (point[1] < 0.02 ? orange : red),
    ]);
  }
  parts.push([
    (painter: PropShape) =>
      painter.loft(
        [
          [-0.009, 0.003],
          [-0.004, 0.0085],
          [0.004, 0.0085],
          [0.009, 0.003],
        ].map(([dy, radius]) => animalRingXZ(0, 0.07 + dy, 0.191, radius, radius, 6)),
        animalWhite,
        1,
      ),
    8,
    zeroPivot,
    () => [0.26, 0.12, 0.045, 0],
  ]);
  return {
    g: mergeAnimalParts(toGeometry, parts),
    headPivot: [0, 0.076, 0.125],
  };
}

/** модель утки кряквы */
function createDuckModel(toGeometry: ToGeometry) {
  const bodyBrown = [0.27, 0.26, 0.24, 0.6];
  const chestBrown = [0.13, 0.06, 0.035, 0.6];
  const headGreen = [0.008, 0.085, 0.045, 0.6];
  const white = [0.7, 0.7, 0.68, 0.6];
  const black = [0.025, 0.025, 0.03, 0.6];
  const parts: AnimalPart[] = [];
  parts.push([
    loftAlongBody(
      [
        [-0.03, 0.06, 0.012, 0.008],
        [0.02, 0.05, 0.05, 0.035],
        [0.09, 0.035, 0.078, 0.062],
        [0.18, 0.028, 0.085, 0.068],
        [0.26, 0.03, 0.07, 0.062],
        [0.31, 0.045, 0.042, 0.045],
        [0.33, 0.055, 0.015, 0.018],
      ],
      9,
    ),
    0,
    zeroPivot,
    (point: number[]) => (point[2] < 0.035 ? black : point[2] > 0.25 ? chestBrown : point[1] > 0.075 ? [0.13, 0.11, 0.09, 0.6] : bodyBrown),
  ]);
  parts.push([
    (painter: PropShape) => {
      painter.loft(
        [
          [0.045, 0.04, 0.27],
          [0.09, 0.026, 0.292],
          [0.135, 0.022, 0.302],
        ].map(([y, radius, z]) => animalRingXZ(0, y, z, radius, radius, 7)),
        animalWhite,
        0,
      );
    },
    0,
    zeroPivot,
    (point: number[]) => (point[1] > 0.06 && point[1] < 0.11 ? white : chestBrown),
  ]);
  parts.push([
    loftAlongBody(
      [
        [0.268, 0.16, 0.018, 0.02],
        [0.285, 0.17, 0.03, 0.03],
        [0.315, 0.172, 0.031, 0.03],
        [0.342, 0.162, 0.02, 0.02],
      ],
      7,
    ),
    1,
    zeroPivot,
    () => headGreen,
  ]);
  parts.push([
    loftAlongBody(
      [
        [0.338, 0.158, 0.013, 0.01],
        [0.365, 0.151, 0.013, 0.006],
        [0.395, 0.148, 0.013, 0.004],
      ],
      5,
    ),
    1,
    zeroPivot,
    () => [0.55, 0.45, 0.05, 0],
  ]);
  parts.push(animalEyes(0.029, 0.178, 0.318, 0.0058));
  return {
    g: mergeAnimalParts(toGeometry, parts),
    headPivot: [0, 0.13, 0.302],
  };
}

const animalKinds: Record<string, AnimalKindSpec> = {
  hare: {
    createModel: createHareModel,
    maxCounts: [5, 7, 9],
    top: 6,
  },
  squirrel: {
    createModel: createSquirrelModel,
    maxCounts: [5, 7, 9],
    top: 6,
  },
  duck: {
    createModel: createDuckModel,
    maxCounts: [8, 14, 20],
    top: 6,
  },
  enot: {
    createModel: (toGeometry) =>
      createRaccoonModel(toGeometry, {
        join: mergeAnimalParts,
        ring: animalRingXY,
        flat: animalRingXZ,
        eye: animalEyes,
      }),
    maxCounts: [1, 1, 1],
    top: 1,
  },
};

const animalSpawns: Habitat[] = [
  {
    kind: 'hare',
    x: 350,
    y: 1412,
    r: 26,
    animalCount: 3,
  },
  {
    kind: 'hare',
    x: 262,
    y: 1392,
    r: 26,
    animalCount: 3,
  },
  {
    kind: 'hare',
    x: 96,
    y: 1400,
    r: 34,
    animalCount: 3,
  },
  {
    kind: 'hare',
    x: -150,
    y: 1330,
    r: 30,
    animalCount: 3,
  },
  {
    kind: 'hare',
    x: 310,
    y: 1262,
    r: 18,
    animalCount: 2,
  },
  ...[
    [-2640, 4420, 45],
    [-2480, 4310, 40],
    [-2830, 4540, 45],
    [-3433, 4745, 45],
    [-3480, 4450, 45],
    [-4370, 4560, 40],
    [-880, 8350, 60],
    [1744, 8094, 60],
    [2592, 8685, 60],
  ].map(([x, y, radius]) => ({
    kind: 'squirrel',
    x,
    y,
    r: radius,
    animalCount: 3,
  })),
  {
    kind: 'duck',
    x: 398,
    y: 1500,
    r: 13,
    animalCount: 6,
  },
  {
    kind: 'duck',
    x: 10,
    y: 1503,
    r: 10,
    animalCount: 5,
  },
  {
    kind: 'duck',
    x: -2530,
    y: 4652,
    r: 13,
    animalCount: 6,
  },
  {
    kind: 'duck',
    x: -2412,
    y: 4490,
    r: 14,
    animalCount: 5,
  },
  ...[
    [528, -7898, 13],
    [700, -8010, 13],
    [468, -7682, 12],
    [3542, -1946, 14],
    [3620, -1862, 12],
    [3290, 866, 13],
    [3380, 818, 13],
  ].map(([x, y, radius]) => ({
    kind: 'duck',
    x,
    y,
    r: radius,
    animalCount: 5,
  })),
  {
    kind: 'squirrel',
    x: 600,
    y: -7770,
    r: 55,
    animalCount: 3,
  },
  {
    kind: 'squirrel',
    x: 760,
    y: -7880,
    r: 55,
    animalCount: 3,
  },
  raccoonSpawn,
];

/** зайцы, белки, утки, еноты в парках: появление, повадки, отрисовка */
export function createParkAnimals({
  add: addMesh,
  proto: protoGeometry,
  player,
  sharedUniforms: uniforms,
  tiles,
  tileOf: tileIndexOf,
  ground: groundHeight,
  lawn: isLawn,
  water: isWater,
  isInsideBuilding,
  inSol: isInsideSolid,
  waterLevel: getWaterLevel,
  win: getWinter = () => 0,
  qual: getQuality,
  mode: getMode,
  toast: showToast,
  trackMotion: getSpeechNumber,
  at: habitats = animalSpawns,
}: ParkAnimalsOptions) {
  const originUniform = {
    value: new Vector3(),
  };
  const meshByKind: Record<string, EngineMesh> = {};
  let activeAnimals: ParkAnimal[] = [];
  let habitatTimer = 0;
  let lastPlayerX = player.x;
  let lastPlayerY = player.y;
  let playerSpeed = 0;
  let lastNutToastAt = 0;
  const ensureKindMesh = (kind: string) => {
    if (meshByKind[kind]) {
      return meshByKind[kind];
    }
    const { g: kindGeometry, headPivot } = animalKinds[kind].createModel(protoGeometry);
    const maxInstances = animalKinds[kind].maxCounts[2];
    for (const attributeName of ['iA', 'iP', 'iQ']) {
      const instanceAttribute = new InstancedBufferAttribute(new Float32Array(maxInstances * 4), 4);
      instanceAttribute.setUsage(DynamicDrawUsage);
      kindGeometry.setAttribute(attributeName, instanceAttribute);
    }
    const mesh = addMesh(
      kindGeometry,
      animalVertex,
      animalFragment,
      {
        uO: originUniform,
        uHd: {
          value: new Vector3(...(headPivot as Vec3)),
        },
      },
      '',
      {
        refl: false,
      },
    );
    mesh.userData.lastShadowCascade = 1;
    mesh.userData.on = false;
    if (kind == 'enot') {
      (mesh.material as EngineMaterial).userData.ok?.want(3.1);
    }
    return (meshByKind[kind] = mesh);
  };
  const isFreeGround = (x: number, y: number) => {
    const groundZ = groundHeight(x, y, 0.2);
    return groundZ !== null && groundZ < 0.6 && !isInsideBuilding(x, y) && !isInsideSolid(x, y) && !isWater(x, y);
  };
  const surroundings: AnimalWorld = {
    x: 0,
    y: 0,
    playerSpeed: 0,
    playerHeight: 0,
    water: isWater,
    getWaterLevel,
    spot: (animal, x: number, y: number) => {
      for (let attempt = 0; attempt < 5; attempt++) {
        const tryX = x + (attempt ? parkRandom() - 0.5 : 0) * attempt * 1.2;
        const tryY = y + (attempt ? parkRandom() - 0.5 : 0) * attempt * 1.2;
        if (
          (animal.kind != 'hare' ||
            (parkHypot(tryX - animal.homeArea[0], tryY - animal.homeArea[1]) < animal.homeArea[2] && isLawn(tryX, tryY))) &&
          isFreeGround(tryX, tryY)
        ) {
          return [tryX, tryY];
        }
      }
      return null;
    },
    took: () => {
      if (performance.now() - lastNutToastAt > 25000) {
        lastNutToastAt = performance.now();
        showToast('Белка берёт орех');
      }
    },
  };
  const pickTree = (habitat: Habitat, animalIndex: number, takenTreeIds: Set<number>) => {
    let bestTree: HomeTree | null = null;
    let bestScore = -1;
    for (const tile of tiles.values()) {
      if (!(
        !tile.trees ||
        parkAbs(tile.originX + 250 - habitat.x) > 250 + habitat.r ||
        parkAbs(tile.originY + 250 - habitat.y) > 250 + habitat.r
      )) {
        for (let treeIndex = 0; treeIndex < tile.treeHeights.length; treeIndex++) {
          const treeHeight = tile.treeHeights[treeIndex];
          const treeX = tile.originX + tile.trees[treeIndex * 2];
          const treeY = tile.originY - tile.trees[treeIndex * 2 + 1];
          const distance = parkHypot(treeX - habitat.x, treeY - habitat.y);
          if (treeHeight < 7.5 || distance > habitat.r || takenTreeIds.has(treeIndex + tile.tileIndex * 4096)) {
            continue;
          }
          const jitter = (treeX * 7.13 + treeY * 3.77 + animalIndex * 0.37) % 1;
          const score = parkAbs(jitter) + 0.6 * (1 - distance / habitat.r);
          if (score > bestScore) {
            const treeSeed = tile.treeSizes[treeIndex];
            const seedFraction = (factor: number) => treeSeed * factor - Math.floor(treeSeed * factor);
            bestScore = score;
            bestTree = {
              x: treeX,
              y: treeY,
              r: 0.17 * treeHeight * 0.1 * (0.86 + 0.3 * seedFraction(5.13)) * 1.12,
              leanX: (seedFraction(71.3) - 0.5) * 0.09,
              leanY: -(seedFraction(37.9) - 0.5) * 0.09,
              z: groundHeight(treeX, treeY, 0.2) || 0,
              id: treeIndex + tile.tileIndex * 4096,
            };
          }
        }
      }
    }
    if (bestTree) {
      takenTreeIds.add(bestTree.id);
    }
    return bestTree;
  };
  const spawnAnimal = (habitat: Habitat, animalIndex: number, takenTreeIds: Set<number>) => {
    const newborn: ParkAnimal = {
      kind: habitat.kind,
      habitat,
      homeArea: [habitat.x, habitat.y, habitat.r],
      seed: (animalIndex * 0.618 + 0.13) % 1,
      elapsed: animalIndex * 3.7,
      stateTimer: parkRandom() * 4,
      state: 'sit',
      poseAngles: [0, 0, 0, 0, 0, 0],
      gaitPhase: 0,
      up: 0,
      x: habitat.x,
      y: habitat.y,
      z: 0,
      yaw: parkRandom() * 6.28,
      cool: 0,
      coat: animalIndex % 3 == 1 ? 1 : 0,
    };
    if (habitat.isFixed) {
      return Object.assign(newborn, {
        z: habitat.z,
        yaw: habitat.a,
      });
    }
    if (habitat.kind == 'squirrel') {
      const homeTree = pickTree(habitat, animalIndex, takenTreeIds);
      if (!homeTree) {
        return null;
      }
      Object.assign(newborn, {
        tree: homeTree,
        state: 'tree',
        b: parkRandom() * 6.28,
        z: homeTree.z + 1.2 + parkRandom() * 2,
        perchHeight: 1 + parkRandom() * 2,
      });
    } else {
      for (let attempt = 0; attempt < 14; attempt++) {
        const angle = parkRandom() * 6.28;
        const radius = habitat.r * Math.sqrt(parkRandom());
        const spawnX = habitat.x + parkSin(angle) * radius;
        const spawnY = habitat.y + parkCos(angle) * radius;
        if (
          habitat.kind == 'duck'
            ? isWater(spawnX, spawnY)
            : isLawn(spawnX, spawnY) && isFreeGround(spawnX, spawnY) && parkHypot(spawnX - player.x, spawnY - player.y) > 9
        ) {
          newborn.x = spawnX;
          newborn.y = spawnY;
          return newborn;
        }
      }
      return null;
    }
    return newborn;
  };
  return {
    at: habitats,
    get animals() {
      return activeAnimals;
    },
    w: surroundings,
    step(dt: number, onlyFixed?: unknown) {
      if ((habitatTimer -= dt) < 0) {
        habitatTimer = 0.5;
        const isHidden = getMode() == 'sub' || getMode() == 'intro' || player.eyeHeight > 45;
        for (const habitat of habitats) {
          const distance = parkMax(0, parkHypot(habitat.x - player.x, habitat.y - player.y) - habitat.r);
          const shouldLive =
            !isHidden &&
            distance < 62 &&
            (!onlyFixed || habitat.isFixed) &&
            (habitat.kind == 'duck' ? getWinter() < 0.5 : getWaterLevel() < 0.8) &&
            (!habitat.on || habitat.on());
          if (shouldLive && !habitat.animals) {
            if (!tiles.get(tileIndexOf(habitat.x, habitat.y)) || (habitat.kind == 'hare' && !isLawn.ready(habitat.x, habitat.y))) {
              continue;
            }
            const takenTreeIds = new Set<number>();
            const animalCount = Math.round(parkMin(habitat.animalCount, habitat.animalCount * [0.67, 1, 1][getQuality()]));
            habitat.animals = [];
            for (let animalIndex = 0; animalIndex < animalCount; animalIndex++) {
              const newborn = spawnAnimal(habitat, animalIndex, takenTreeIds);
              if (newborn) {
                habitat.animals.push(newborn);
              }
            }
            activeAnimals = activeAnimals.concat(habitat.animals);
          } else if (habitat.animals && (isHidden || distance > 85 || (!shouldLive && distance < 62))) {
            activeAnimals = activeAnimals.filter((animal) => animal.habitat != habitat);
            habitat.animals = null;
          }
        }
      }
      if (dt > 0) {
        playerSpeed += (parkHypot(player.x - lastPlayerX, player.y - lastPlayerY) / dt - playerSpeed) * parkMin(1, dt * 6);
        lastPlayerX = player.x;
        lastPlayerY = player.y;
      }
      if (!activeAnimals.length) {
        for (const kind in meshByKind) {
          meshByKind[kind].userData.on = false;
        }
        return;
      }
      surroundings.x = player.x;
      surroundings.y = player.y;
      surroundings.playerSpeed = playerSpeed > 30 ? 0 : playerSpeed;
      surroundings.playerHeight = parkMax(0, player.eyeHeight - 2 - (groundHeight(player.x, player.y, player.eyeHeight) || 0));
      originUniform.value.set(Math.round(player.x / 50) * 50, 0, -Math.round(player.y / 50) * 50);
      const originX = originUniform.value.x;
      const originZ = originUniform.value.z;
      const visibleByKind: Record<string, [number, ParkAnimal][]> = {};
      for (const animal of activeAnimals) {
        animal.elapsed += dt;
        const distance = parkHypot(animal.x - player.x, animal.y - player.y);
        if (!(distance > 85 && animal.kind != 'duck')) {
          if (!surroundings.hold) {
            animalBehaviors[animal.kind](animal, surroundings, dt);
          }
          if (animal.kind == 'hare') {
            animal.z = groundHeight(animal.x, animal.y, animal.z + 0.3) ?? animal.z;
          }
          (visibleByKind[animal.kind] || (visibleByKind[animal.kind] = [])).push([distance, animal]);
        }
      }
      const quality = getQuality();
      for (const kind in animalKinds) {
        const visible = visibleByKind[kind];
        if (!visible) {
          if (meshByKind[kind]) {
            meshByKind[kind].userData.on = false;
          }
          continue;
        }
        const mesh = ensureKindMesh(kind);
        const attributes = mesh.geometry.attributes;
        const instanceLimit = animalKinds[kind].maxCounts[quality];
        if (visible.length > instanceLimit) {
          visible.sort((a, b) => a[0] - b[0]);
          visible.length = instanceLimit;
        }
        let instanceIndex = 0;
        for (const [distance, animal] of visible) {
          if (!(distance > 60)) {
            attributes.iA.setXYZW(instanceIndex, animal.x - originX, animal.z + (animal.up || 0), -animal.y - originZ, animal.yaw);
            attributes.iP.setXYZW(
              instanceIndex,
              animal.poseAngles[0],
              animal.gaitPhase % (2 * PARK_PI),
              animal.poseAngles[1],
              animal.poseAngles[2],
            );
            attributes.iQ.setXYZW(
              instanceIndex,
              animal.poseAngles[3],
              animal.poseAngles[4],
              animal.poseAngles[5],
              animal.coat * 1 +
                (animal.hasNut ? 0.75 : 0) +
                (getSpeechNumber && distance < 14 ? getSpeechNumber(animal, animal.x, animal.y, animal.z) * 16 : 0),
            );
            instanceIndex++;
          }
        }
        mesh.userData.on = instanceIndex > 0;
        mesh.geometry.instanceCount = instanceIndex;
        attributes.iA.needsUpdate = attributes.iP.needsUpdate = attributes.iQ.needsUpdate = true;
      }
    },
  };
}
