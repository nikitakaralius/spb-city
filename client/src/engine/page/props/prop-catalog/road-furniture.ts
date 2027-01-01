import type { PropShape } from '../../../shared/geometry/prop-shape.ts';

/** светофор */
export const drawTrafficLight = (shape: PropShape) => {
  const housingColor = [0.03, 0.035, 0.035, 0];
  shape.cylinder(
    0,
    0,
    0,
    [
      [0.11, 0],
      [0.075, 0.3],
      [0.06, 3.4],
    ],
    [0.16, 0.17, 0.17, 0],
    7,
  );
  shape.box(0, 2.45, 0.12, 0.34, 0.98, 0.2, housingColor);
  for (const [height, lampColor] of [
    [3.12, [1, 0.06, 0.03, 0.95]],
    [2.8, [1, 0.62, 0.05, 0.95]],
    [2.48, [0.06, 1, 0.4, 0.95]],
  ] as [number, number[]][]) {
    shape.cylinder(
      0,
      height + 0.12,
      0.235,
      [
        [0.105, -0.105],
        [0.105, 0.105],
      ],
      lampColor,
      10,
      1,
      0.12,
    );
    shape.box(0, height + 0.25, 0.3, 0.28, 0.03, 0.2, housingColor);
  }
  for (const side of [-1, 1]) {
    shape.box(side * 0.23, 2.4, 0.1, 0.06, 1.1, 0.02, [0.75, 0.75, 0.72, 0]);
  }
};

/** знак пешеходного перехода */
export const drawCrossingSign = (shape: PropShape) => {
  const signBlue = [0.03, 0.14, 0.5, 0];
  const signWhite = [0.85, 0.86, 0.86, 0];
  const signBlack = [0.02, 0.02, 0.025, 0];
  shape.cylinder(
    0,
    0,
    -0.05,
    [
      [0.035, 0],
      [0.035, 2.36],
    ],
    [0.4, 0.41, 0.42, 0],
    6,
  );
  shape.box(0, 2.3, 0, 0.68, 0.68, 0.025, signBlue);
  shape.box(0, 2.3, -0.016, 0.68, 0.68, 0.004, [0.31, 0.33, 0.34, 0]);
  const addSignPolygon = (outline: number[][], color: number[], offsetZ: number) => {
    const vertices = outline.map(([x, y]) => shape.addVertex([x, y, offsetZ], [0, 0, 1], color));
    for (let i = 1; i < vertices.length - 1; i++) {
      shape.indices.push(vertices[0], vertices[i], vertices[i + 1]);
    }
  };
  addSignPolygon(
    [
      [-0.29, 2.35],
      [0.29, 2.35],
      [0, 2.92],
    ],
    signWhite,
    0.018,
  );
  addSignPolygon(
    [
      [-0.035, 2.72],
      [0.035, 2.72],
      [0.035, 2.66],
      [-0.035, 2.66],
    ],
    signBlack,
    0.024,
  );
  addSignPolygon(
    [
      [-0.05, 2.65],
      [0.03, 2.65],
      [0.045, 2.52],
      [-0.03, 2.52],
    ],
    signBlack,
    0.024,
  );
  addSignPolygon(
    [
      [-0.03, 2.53],
      [0.02, 2.53],
      [-0.08, 2.38],
      [-0.12, 2.38],
    ],
    signBlack,
    0.024,
  );
  addSignPolygon(
    [
      [-0.01, 2.53],
      [0.045, 2.53],
      [0.1, 2.38],
      [0.06, 2.38],
    ],
    signBlack,
    0.024,
  );
};

/** остановка с рекламным щитом */
export const drawBusStop = (shape: PropShape) => {
  const frameColor = [0.13, 0.15, 0.16, 0];
  const glassColor = [0.02, 0.03, 0.035, 0.3];
  for (const x of [-1.9, 0, 1.9]) {
    for (const z of [-0.6, 0.55]) {
      if (z < 0 || x) {
        shape.box(x, 0, z, 0.07, 2.35, 0.07, frameColor);
      }
    }
  }
  shape.box(0, 2.35, 0, 4.1, 0.1, 1.5, frameColor);
  for (const height of [0.35, 1.2, 2.05]) {
    shape.box(0, height, -0.6, 3.8, 0.05, 0.03, frameColor);
    shape.box(-1.9, height, -0.1, 0.03, 0.05, 0.8, frameColor);
  }
  shape.box(0, 1.45, -0.6, 3.8, 0.14, 0.012, [0.8, 0.82, 0.82, 0]);
  shape.box(0, 0.42, -0.3, 2.4, 0.06, 0.36, [0.3, 0.2, 0.11, 0]);
  for (const x of [-1, 1]) {
    shape.box(x, 0, -0.3, 0.06, 0.42, 0.3, frameColor);
  }
  shape.box(1.9, 0.25, -0.05, 0.14, 2.05, 1.25, frameColor);
  for (const side of [1, -1]) {
    const posterCorners = [
      [1, 0],
      [-1, 0],
      [-1, 1],
      [1, 1],
    ].map(([z, y]) =>
      shape.addVertex(
        [1.9 + side * 0.075, 0.35 + y * 1.85, -0.05 + z * side * 0.55],
        [side, 0, 0],
        [z > 0 ? 0 : 1, y, side > 0 ? 0 : 1, 0.66],
      ),
    );
    shape.indices.push(posterCorners[0], posterCorners[1], posterCorners[2], posterCorners[0], posterCorners[2], posterCorners[3]);
  }
  shape.cylinder(
    2.9,
    0,
    0.6,
    [
      [0.04, 0],
      [0.035, 2.8],
    ],
    frameColor,
    6,
  );
  shape.box(2.9, 2.25, 0.6, 0.5, 0.62, 0.04, [0.93, 0.75, 0.08, 0]);
};
