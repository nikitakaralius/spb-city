import { readFileSync } from 'node:fs';
import { decodeCity } from '../src/engine/shared/city/decode.ts';
import { compileRoads, openRoads } from './road-index.ts';
import { roadNet } from '../src/engine/shared/driving/roads.ts';
import type { City } from '../src/engine/shared/city/decode.ts';
import type { Road } from '../src/engine/shared/city/decode/roads-and-water.ts';
import type { RoadRules } from '../src/engine/shared/driving/road-traffic.ts';
import type { GridSlot } from '../src/engine/page/race/mode.ts';
import type { Point } from '../src/race/messages.ts';
import type { RoadIndex } from './road-index.ts';

import { CAPACITY, radius } from './round.ts';
export { CAPACITY, drawCourse, radius } from './round.ts';

export interface Goal extends Point { label: string; grid?: GridSlot[] }
export interface Start extends Goal { grid: GridSlot[] }
export interface Catalog { goals: Goal[]; starts: Start[]; roads: RoadIndex }

type RuledRoad = Road & { rules: RoadRules };
interface Junction extends Point { z: number; in: Edge[]; out: Edge[]; streets: Map<string, [number, number]> }
interface Edge { from: Junction; to: Junction; road: RuledRoad; d: number }

const hasRules = (road: Road): road is RuledRoad => !!road.rules;

const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);

// A starting grid has two lanes for cars going the same way. Leave room for
// the crossing and for the last row, using only a single straight segment.
function gridFor({ road, d, from, to }: Edge): GridSlot[] | undefined {
  const length = distance(from, to);
  const lanes = d > 0 ? road.rules.forward : road.rules.backward;
  const bus = d > 0 ? road.rules.psvForward : road.rules.psvBackward;
  if (length < 48 || !lanes || lanes < 2 || road.w / road.laneCount < 3 || road.roadClass > 2 || road.z || road.isBridge || road.isOverWater) return;
  const offsets: number[] = [];
  for (let lane = 0; lane < lanes && offsets.length < 2; lane++) {
    if (!(bus & (1 << lane))) offsets.push(-d * roadNet.offset(road, d, lane));
  }
  if (offsets.length < 2 || Math.abs(offsets[0] - offsets[1]) < 2.9) return;
  const dx = (to.x - from.x) / length, dy = (to.y - from.y) / length;
  return Array.from({ length: CAPACITY }, (_, i) => {
    const back = 19 + 8 * Math.floor(i / 2);
    const side = offsets[i % 2];
    return { x: to.x - dx * back + dy * side, y: to.y - dy * back - dx * side, yaw: Math.atan2(dx, dy), height: .15 };
  });
}

// Intersect the forward and reverse traversals. Every point in this
// component has a directed way to and from the same central junction.
function reachable(root: Junction, key: 'in' | 'out') {
  const seen = new Set([root]);
  for (const n of seen) for (const edge of n[key]) seen.add(key === 'out' ? edge.to : edge.from);
  return seen;
}

export function buildCourses(city: Pick<City, 'roads' | 'names'>) {
  const nodes = new Map<string, Junction>();
  function node(road: Road, i: number) {
    const x = road.points[i * 2], y = road.points[i * 2 + 1], z = Math.round((road.z?.[i] ?? 0) * 5);
    const key = x + ',' + y + ',' + z;
    let found = nodes.get(key);
    if (!found) nodes.set(key, found = { x, y, z, in: [], out: [], streets: new Map() });
    return found;
  }
  for (const road of city.roads) {
    if (road.roadClass > 3 || !hasRules(road) || road.w < 4) continue;
    const name = city.names[road.nameIndex - 1];
    let a = node(road, 0);
    for (let i = 1; i < road.points.length / 2; i++) {
      const b = node(road, i);
      const len = distance(a, b);
      if (len < .2) { a = b; continue; }
      for (const d of roadNet.directions(road)) {
        const [from, to] = d === 1 ? [a, b] : [b, a];
        const edge = { from, to, road, d };
        from.out.push(edge);
        to.in.push(edge);
      }
      if (name && !road.z && !road.isBridge && !road.isOverWater && road.w >= 6 && road.roadClass > 0) {
        const vector: [number, number] = [(b.x - a.x) / len, (b.y - a.y) / len];
        a.streets.set(name, vector);
        b.streets.set(name, vector);
      }
      a = b;
    }
  }
  const crossings = [...nodes.values()].filter(n => n.z === 0 && n.streets.size === 2 && n.in.length && n.out.length)
    .filter(n => {
      const [[a,b],[c,d]] = n.streets.values();
      return Math.abs(a * d - b * c) >= .5 && new Set([...n.in.map(e => e.from), ...n.out.map(e => e.to)]).size >= 3;
    });
  const root = crossings.filter(n => n.in.length >= 2 && n.out.length >= 2)
    .sort((a,b) => Math.hypot(a.x,a.y) - Math.hypot(b.x,b.y))[0];
  if (!root) throw Error('Missing central junction');
  const forward = reachable(root, 'out'), reverse = reachable(root, 'in');
  const unique = new Map<string, Goal>(), ambiguous = new Set<string>();
  for (const n of crossings) {
    if (!forward.has(n) || !reverse.has(n)) continue;
    const label = [...n.streets.keys()].sort().join(' × ');
    const grid = n.in.filter(e => forward.has(e.from) && n.streets.has(city.names[e.road.nameIndex - 1])).map(gridFor).find(Boolean);
    const prior = unique.get(label);
    if (prior && distance(n, prior) > radius) ambiguous.add(label);
    if (!prior || (grid && !prior.grid)) unique.set(label, { x: n.x, y: n.y, label, grid });
  }
  const goals = [...unique.values()].filter(p => !ambiguous.has(p.label));
  const starts = goals.filter((p): p is Start => !!p.grid);
  if (starts.length < 2 || goals.length < 3) throw Error('Too few reachable streets');
  return { starts, goals, connected: [...forward].filter(n => reverse.has(n)).length };
}

export function loadCourses(): Catalog & { connected: number } {
  const read = (file: string) => readFileSync(new URL('../data/' + file, import.meta.url));
  const city = decodeCity(new Uint8Array(read('city.bin')), true);
  roadNet.attach(city.roads, read('roads/routes.json'));
  const courses = buildCourses(city);
  return { ...courses, roads: openRoads(compileRoads(city.roads)) };
}
