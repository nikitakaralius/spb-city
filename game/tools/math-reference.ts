/** Снимает с three 0.188 и наших помощников математику на случайных входах. Отпечатки по строкам кладёт в crates/shared/tests/math.json. */
import { writeFileSync } from 'node:fs';
import { Box3 } from '../../client/node_modules/three/src/math/Box3.js';
import { Color } from '../../client/node_modules/three/src/math/Color.js';
import { Euler } from '../../client/node_modules/three/src/math/Euler.js';
import { Frustum } from '../../client/node_modules/three/src/math/Frustum.js';
import { Matrix3 } from '../../client/node_modules/three/src/math/Matrix3.js';
import { Matrix4 } from '../../client/node_modules/three/src/math/Matrix4.js';
import { Quaternion } from '../../client/node_modules/three/src/math/Quaternion.js';
import { Sphere } from '../../client/node_modules/three/src/math/Sphere.js';
import { Vector3 } from '../../client/node_modules/three/src/math/Vector3.js';
import { Vector4 } from '../../client/node_modules/three/src/math/Vector4.js';
import { createInertia } from '../../client/src/engine/shared/math/inertia.ts';
import * as scalar from '../../client/src/engine/shared/math/scalar.ts';
import { createDice, createDigest } from './lib/digest.ts';

const ROUNDS = 2000;
const ORDERS = ['XYZ', 'YXZ', 'ZXY', 'ZYX', 'YZX', 'XZY'] as const;
const prints: Record<string, string> = {};

type Dice = ReturnType<typeof createDice>;
type Digest = ReturnType<typeof createDigest>;

let seed = 0;
const record = (name: string, run: (dice: Dice, digest: Digest, round: number) => void) => {
  const dice = createDice(++seed);
  const digest = createDigest();
  for (let round = 0; round < ROUNDS; round++) run(dice, digest, round);
  prints[name] = digest.hex;
};

const vector = (dice: Dice, reach = 10) => {
  const [x, y, z] = [dice.between(-reach, reach), dice.between(-reach, reach), dice.between(-reach, reach)];
  return new Vector3(x, y, z);
};
const euler = (dice: Dice, round: number) => {
  const { x, y, z } = vector(dice, 4);
  return new Euler(x, y, z, ORDERS[round % 6]);
};
const pose = (dice: Dice, round: number) => {
  const place = vector(dice, 500);
  const turn = new Quaternion().setFromEuler(euler(dice, round));
  const scale = vector(dice, 3);
  return new Matrix4().compose(place, turn, scale);
};

record('vector', (dice, digest) => {
  const [a, b] = [vector(dice), vector(dice)];
  const t = dice.between(-1, 2);
  for (const v of [a.clone().cross(b), a.clone().normalize(), a.clone().lerp(b, t), a.clone().setLength(t), a.clone().projectOnVector(b), a.clone().reflect(b.clone().normalize()), a.clone().divideScalar(t), a.clone().clamp(b.clone().min(a), b), new Vector3().normalize()]) digest.numbers(v.toArray());
  digest.numbers([a.dot(b), a.length(), a.distanceTo(b), a.angleTo(b)]);
});

record('euler', (dice, digest, round) => {
  const angles = euler(dice, round);
  const turn = new Quaternion().setFromEuler(angles);
  const matrix = new Matrix4().makeRotationFromEuler(angles);
  digest.numbers(matrix.elements).numbers(turn.toArray());
  const back = new Euler().setFromRotationMatrix(matrix, ORDERS[round % 6]);
  digest.numbers([back.x, back.y, back.z]);
  const other = new Euler().setFromQuaternion(turn, ORDERS[(round + 1) % 6]);
  digest.numbers([other.x, other.y, other.z]);
  const straight = new Euler(Math.PI / 2, Math.PI / 2, Math.PI / 2, ORDERS[round % 6]);
  const locked = new Euler().setFromRotationMatrix(new Matrix4().makeRotationFromEuler(straight), ORDERS[round % 6]);
  digest.numbers([locked.x, locked.y, locked.z]);
});

record('quaternion', (dice, digest, round) => {
  const a = new Quaternion().setFromEuler(euler(dice, round));
  const axis = vector(dice).normalize();
  const b = new Quaternion().setFromAxisAngle(axis, dice.between(-7, 7));
  const t = dice.unit();
  const near = a.clone().slerp(b, 0.001);
  const point = vector(dice);
  for (const q of [b, a.clone().multiply(b), a.clone().slerp(b, t), a.clone().slerp(near, t), a.clone().invert(), new Quaternion().setFromRotationMatrix(new Matrix4().makeRotationFromQuaternion(a)), new Quaternion().setFromUnitVectors(axis, point.clone().normalize()), new Quaternion().setFromUnitVectors(axis, axis.clone().negate())]) digest.numbers(q.toArray());
  digest.numbers(point.clone().applyQuaternion(a).toArray());
  digest.number(a.angleTo(b));
});

record('matrix', (dice, digest, round) => {
  const a = pose(dice, round);
  const b = pose(dice, round + 1);
  const angle = dice.between(-7, 7);
  const [p, q] = [vector(dice), vector(dice)];
  const place = new Vector3();
  const turn = new Quaternion();
  const scale = new Vector3();
  a.decompose(place, turn, scale);
  digest.numbers(place.toArray()).numbers(turn.toArray()).numbers(scale.toArray());
  const near = dice.between(0.01, 1);
  for (const m of [a, a.clone().multiply(b), a.clone().invert(), a.clone().transpose(), new Matrix4().makeRotationX(angle), new Matrix4().makeRotationY(angle), new Matrix4().makeRotationZ(angle), new Matrix4().makeRotationAxis(p.clone().normalize(), angle), new Matrix4().makeTranslation(1, 2, 3).multiply(new Matrix4().makeScale(2, 3, 4)), new Matrix4().lookAt(p, q, new Vector3(0, 1, 0)), new Matrix4().lookAt(p, p, new Vector3(0, 0, 1)), a.clone().setPosition(p), a.clone().scale(p)]) digest.numbers(m.elements);
  for (const [system, reversed] of [[2000, false], [2001, false], [2001, true]] as const) {
    digest.numbers(new Matrix4().makePerspective(-1, 1.5, 0.7, -0.6, near, 900, system, reversed).elements);
    digest.numbers(new Matrix4().makeOrthographic(-10, 15, 7, -6, near, 900, system, reversed).elements);
  }
  digest.numbers([a.determinant(), a.getMaxScaleOnAxis()]);
  digest.numbers(p.clone().applyMatrix4(a).toArray()).numbers(p.clone().transformDirection(a).toArray());
  digest.numbers(new Vector4(p.x, p.y, p.z, angle).applyMatrix4(a).toArray());
  const normals = new Matrix3().getNormalMatrix(a);
  digest.numbers(normals.elements).numbers(p.clone().applyMatrix3(normals).toArray());
  digest.numbers(normals.clone().multiply(new Matrix3().setFromMatrix4(b)).elements);
});

record('bounds', (dice, digest, round) => {
  const points = Array.from({ length: 5 }, () => vector(dice, 50));
  const box = new Box3().setFromPoints(points);
  const matrix = pose(dice, round);
  const moved = box.clone().applyMatrix4(matrix);
  const sphere = new Sphere().setFromPoints(points);
  const far = sphere.clone().applyMatrix4(matrix);
  const around = box.getBoundingSphere(new Sphere());
  digest.numbers([...box.getCenter(new Vector3()).toArray(), ...box.getSize(new Vector3()).toArray()]);
  digest.numbers([...moved.min.toArray(), ...moved.max.toArray(), ...sphere.center.toArray(), sphere.radius, ...far.center.toArray(), far.radius, around.radius]);
  const view = new Matrix4().makePerspective(-1, 1, 0.6, -0.6, 1, 400).multiply(pose(dice, round).invert());
  for (const [system, reversed] of [[2000, false], [2001, false], [2001, true]] as const) {
    const frustum = new Frustum().setFromProjectionMatrix(view, system, reversed);
    for (const plane of frustum.planes) digest.numbers([...plane.normal.toArray(), plane.constant]);
    digest.numbers([+frustum.intersectsSphere(sphere), +frustum.intersectsBox(box), +frustum.containsPoint(points[0])]);
  }
});

record('color', (dice, digest) => {
  const hex = dice.below(0x1000000);
  const [a, b] = [new Color(hex), new Color().setRGB(dice.unit(), dice.unit(), dice.unit())];
  digest.numbers(a.toArray()).numbers(a.clone().lerp(b, dice.unit()).toArray()).numbers([b.getHex(), a.getHex()]);
  digest.numbers(b.clone().multiply(a).multiplyScalar(1.3).convertLinearToSRGB().toArray());
});

record('scalar', (dice, digest) => {
  const [x, y, t] = [dice.between(-900, 900), dice.between(-900, 900), dice.unit()];
  digest.numbers([scalar.clamp(x, -100, 300), scalar.clamp01(x), scalar.lerp(x, y, t), scalar.fract(x), scalar.wrapDegrees(x), scalar.wrapAngle(x), scalar.lerpDegrees(x, y, t)]);
});

const inertia = createInertia({ frequency: 9, damping: 0.4 });
record('inertia', (dice, digest, round) => {
  const velocity = [dice.between(-9, 9), dice.between(-9, 9)];
  const dt = dice.between(-0.001, 0.05);
  inertia.step(dt, round % 7 ? velocity : null, dice.between(-4, 4));
  digest.numbers([inertia.ahead, inertia.aside]);
});

writeFileSync(new URL('../crates/shared/tests/math.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
