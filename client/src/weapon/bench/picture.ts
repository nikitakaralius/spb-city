import type { Vec2 } from '../../engine/shared/math/vec3.ts';
import type { Size } from '../projection.ts';

/** деталь для значка: tip, взять только то, что впереди этой точки, above: что выше, behind: вид сзади */
export interface Pictured {
  mesh?: number[];
  tip?: number;
  above?: number;
  behind?: boolean;
}

interface Triangle {
  points: number[][];
  depth: number;
  light: number;
}

type Bounds = ReturnType<typeof boundsOf>;

const VERTEX = 9;
const TRIANGLE = VERTEX * 3;
const SCALE = 2;
const FILL = 0.88;
const SMALLER = 0.75;
const [DARKEST, LIGHTEST] = [120, 255];

/** Оси детали для зрителя: вправо, к нему и знак последней. Сбоку ствол смотрит влево. */
const SIDE = { across: 2, near: 0, sign: -1 };
const BEHIND = { across: 0, near: 2, sign: 1 };

/** Треугольники детали: точки, глубина и насколько грань повёрнута к зрителю. */
const see = ({ mesh = [], tip = Infinity, above = -Infinity, behind = false }: Pictured) => {
  const { across, near, sign } = behind ? BEHIND : SIDE;
  const seen: Triangle[] = [];
  for (let i = 0; i < mesh.length; i += TRIANGLE) {
    const corners = [i, i + VERTEX, i + VERTEX * 2];
    const points = corners.map((at) => [behind ? mesh[at + across] : Math.min(mesh[at + across], tip), -mesh[at + 1]]);
    if (corners.every((at) => mesh[at + 2] >= tip) || corners.some((at) => mesh[at + 1] < above)) continue;
    const [facing, up] = [mesh[i + 3 + near] * sign, mesh[i + 4]];
    seen.push({ points, depth: Math.max(...corners.map((at) => -sign * mesh[at + near])), light: Math.min(1, Math.max(0, facing) * 0.75 + Math.max(0, up) * 0.6) });
  }
  return seen.sort((a, b) => b.depth - a.depth);
};

const boundsOf = (triangles: Triangle[]) => {
  const points = triangles.flatMap((triangle) => triangle.points);
  const reach = (pick: (...values: number[]) => number, start: number) => [0, 1].map((axis) => points.reduce((best, point) => pick(best, point[axis]), start));
  const [low, high] = [reach(Math.min, Infinity), reach(Math.max, -Infinity)];
  return { middle: low.map((value, axis) => (value + high[axis]) / 2), size: low.map((value, axis) => high[axis] - value) };
};

const paint = (triangles: Triangle[], { middle }: Pick<Bounds, 'middle'>, zoom: number, { width, height }: Size) => {
  const canvas = Object.assign(document.createElement('canvas'), { width: width * SCALE, height: height * SCALE });
  const context = canvas.getContext('2d');
  if (!context) return null;
  const place = (point: number[]) => point.map((value: number, axis: number) => [canvas.width, canvas.height][axis] / 2 + (value - middle[axis]) * zoom);
  for (const { points, light } of triangles) {
    const tone = Math.round(DARKEST + (LIGHTEST - DARKEST) * light);
    context.fillStyle = context.strokeStyle = `rgb(${tone},${tone},${tone})`;
    context.beginPath();
    points.map(place).forEach((point, i) => (i ? context.lineTo(...(point as Vec2)) : context.moveTo(...(point as Vec2))));
    context.closePath();
    context.fill();
    context.stroke();
  }
  return canvas;
};

/**
 * Рисует детали одного ряда в одном масштабе: видно, какая длиннее. Вид сзади крупнее, он мелкий. tip: взять только ствол впереди этой точки.
 * Вместо детали, которой нет, отдаёт null.
 */
export const drawParts = (parts: Pictured[], size: Size) => {
  const seen = parts.map(see);
  const bounds = seen.map((triangles) => (triangles.length ? boundsOf(triangles) : null));
  const room = [size.width, size.height].map((value) => value * SCALE * FILL);
  const zoomFor = (own: (Bounds | null)[]) => Math.min(...(own.filter(Boolean) as Bounds[]).flatMap((bound) => bound.size.map((value: number, axis: number) => room[axis] / value)));
  const zoom = zoomFor(bounds.filter((_, i: number) => !parts[i].behind));
  return seen.map((triangles, i: number) => bounds[i] && paint(triangles, bounds[i]!, parts[i].behind ? zoomFor([bounds[i]]) * SMALLER : zoom, size));
};
