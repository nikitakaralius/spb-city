import skidVertex from './shaders/skid.vert.wgsl';
import skidFragment from './shaders/skid.frag.wgsl';
import type { BufferAttribute } from 'three';
import type { DrawKit } from '../world/instances.ts';

export type SkidKit = Pick<DrawKit, 'add' | 'Geometry' | 'Attribute' | 'isInSight'>;

/** где след колеса закончился: точка, два края и чернота */
interface Tail {
  point: number[];
  edges: number[][];
  strength: number;
}

export type SkidMarks = ReturnType<typeof createSkidMarks>;

const LIMIT = 900;
const HALF_WIDTH = 0.12;
const SHORTEST = 0.22;
const LONGEST = 4;

const between = (from: number[], to: number[]) => Math.hypot(...from.map((value: number, i: number) => value - to[i]));

const createGeometry = ({ Geometry, Attribute }: SkidKit) => {
  const marks = new Geometry();
  marks.instanceCount = 1;
  marks.setAttribute('position', new Attribute(new Float32Array(LIMIT * 12), 3));
  marks.setAttribute('aT', new Attribute(new Float32Array(LIMIT * 8), 2));
  marks.setIndex(Array.from({ length: LIMIT }, (_, i) => [0, 1, 2, 0, 2, 3].map((corner) => i * 4 + corner)).flat());
  return marks;
};

export const createSkidMarks = (kit: SkidKit) => {
  const marks = createGeometry(kit);
  kit.add(marks, skidVertex, skidFragment, {}, '', { transparent: true, depthWrite: false, noShadow: true, refl: false, renderOrder: 3 });

  let next = 0;
  const tails: (Tail | null)[] = [null, null, null, null];

  const draw = (from: Tail, to: Tail, time: number) => {
    const { position, aT } = marks.attributes as Record<string, BufferAttribute>;
    position.array.set([...from.edges[0], ...from.edges[1], ...to.edges[1], ...to.edges[0]], next * 12);
    aT.array.set([from.strength, time, from.strength, time, to.strength, time, to.strength, time], next * 8);
    position.needsUpdate = aT.needsUpdate = true;
    next = (next + 1) % LIMIT;
  };

  return {
    marks,
    skid(wheel: number, point: number[], side: number[], strength: number, time: number) {
      if (!strength) {
        tails[wheel] = null;
        return;
      }
      const tail = tails[wheel];
      const length = tail ? between(point, tail.point) : Infinity;
      if (length < SHORTEST) return;
      const edges = [1, -1].map((sign) => point.map((value: number, i: number) => value + sign * side[i] * HALF_WIDTH));
      tails[wheel] = { point, edges, strength };
      if (length < LONGEST) draw(tail!, tails[wheel]!, time);
    },
  };
};
