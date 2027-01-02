/** Снимает отпечатки толпы: внешность, раскладка по моделям, спутники, площади. node --import ./client/scripts/wgsl-hook.ts game/tools/crowd-reference.ts */
import { writeFileSync } from 'node:fs';
import { PosedPerson } from '../../client/src/engine/page/people/skeleton.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { dump } from './lib/frames.ts';
import { standIn } from './lib/stand-ins.ts';

const PEOPLE = '../../client/src/engine/page/people';
standIn('page/people/crowd-animation.ts', { './figure.ts': { PosedPerson } });
Object.assign(globalThis, { window: { __spb: { mode: 'walk' } } });
// приглушение цветов и номера типажей из people/crowd.ts
await import(`${PEOPLE}/crowd.ts`);
const { createCrowd } = await import(`${PEOPLE}/crowd/create-crowd.ts`);
const { describePerson } = await import(`${PEOPLE}/crowd/create-crowd/appearance.ts`);
const { crowdClips } = await import(`${PEOPLE}/crowd-animation.ts`);

const clipNames = Object.keys(crowdClips);
const prints: Record<string, string> = {};

const lookRow = (look: any) => [look.w, look.typeIndex, look.heightScale, look.widthScale, look.partMask, clipNames.indexOf(look.walkClip), clipNames.indexOf(look.standClip), look.speedFactor, look.lookSeed, look.buildScale, look.cut, ...look.outfitColors, ...look.E.slice(0, 3), look.hasJacket ? 1 : 0, look.bagBit];

const dice = createDice(5);
const looks = createDigest();
const rows: number[][] = [];
for (let round = 0; round < 3000; round++) {
  const flag = (chance: number) => (dice.unit() < chance ? 1 : undefined);
  const person: any = {
    seed: dice.unit(), heightScale: dice.between(0.55, 1.1), kid: flag(0.05), sit: flag(0.2), isStationary: flag(0.1), ice: flag(0.03), leader: flag(0.15) && {},
    isFemale: round % 5 == 0 ? 1 : round % 5 == 1 ? 0 : undefined,
  };
  const night = dice.unit();
  const row = lookRow(describePerson(person, round % 2, () => night));
  looks.numbers(row);
  if (round < 200) rows.push(row);
}
prints.looks = looks.hex;

const geometryPrint = (geometry: any) => {
  const digest = createDigest();
  for (const name of ['position', 'normal', 'aH', 'aB']) digest.numbers(geometry.attributes[name].array);
  return digest.numbers(geometry.index.array).hex;
};

const runCrowd = (winter: boolean, isLean: boolean, quality: number, seed: number) => {
  const random = createRandom(seed);
  // толпа запоминает свой источник, а three берёт числа для имён из общего
  let isCreating = true;
  const common = Math.random;
  Math.random = () => (isCreating ? common() : random());
  const player = { x: 5, y: -30, yaw: 0.4, eyeHeight: 1.7 };
  let now = 20;
  let frame = 0;
  let rain = 0;
  const meshes: any[] = [];
  const geometries = new Map<any, string>();
  const crowd = createCrowd({
    job: () => frame % 5 != 0,
    add: ((geometry: any) => {
      const mesh = { geometry, userData: {} };
      meshes.push(mesh);
      return mesh;
    }) as never,
    player,
    time: () => now,
    winter: () => winter,
    rain: () => rain,
    night: () => 0.2,
    qual: () => quality,
    go: ((person: any, x: number, y: number, z: number) => Math.round(person.seed * 9) + z * 0) as never,
    dodge: ((walker: any, _: number, dt: number) => void (walker.x += 0.05 * dt * Math.sin(walker.y))) as never,
  }) as any;
  Math.random = common;
  isCreating = false;
  crowd.lean = isLean;
  const isWalkable = (x: number, y: number) => Math.sin(x * 0.7) * Math.cos(y * 0.6) < 0.8;
  const isWater = (x: number, y: number) => x > 40;
  const people: any[] = [];
  const place = createDice(seed + 7);
  for (let i = 0; i < 70; i++) {
    const walker: any = {
      x: place.between(-35, 45), y: place.between(-75, 15), yaw: place.between(-4, 4), seed: random(), heightScale: 0.92 + random() * 0.14, speed: 0, walkSpeed: place.between(0.8, 1.6), r: 0,
    };
    people.push(walker);
    if (i % 9 == 0) walker.z = 0.4;
    if (i % 6 == 0) {
      if (crowd.shore(walker, 1, 0, isWater)) continue;
    }
    people.push(...crowd.mates(walker));
  }
  for (let i = 0; i < 18; i++) {
    people.push({ x: place.between(-15, 25), y: place.between(-50, -10), z: 0, yaw: i, heightScale: 0.94, speed: 0, seed: place.unit(), sit: 1, two: i % 3 == 0 });
  }
  const frames: string[] = [];
  for (; frame < 240; frame++) {
    const dt = [1 / 30, 1 / 60, 0.05, 0.02][frame % 4];
    now += dt;
    rain = frame > 120 ? 0.6 : 0;
    const speed = frame % 80 < 40 ? 5 : 1.2;
    player.yaw += 0.01;
    player.x += Math.sin(player.yaw) * speed * dt;
    player.y += Math.cos(player.yaw) * speed * dt;
    player.eyeHeight = frame % 100 > 90 ? 20 : 1.7;
    crowd.prepare(dt, frame % 7 != 0);
    for (const person of people) {
      if (person.sit) continue;
      if (person.leader) crowd.follow(person, dt, isWalkable);
      crowd.live(person, dt);
      if (!person.leader && person.walkSpeed && !person.act) {
        person.speed = person.walkSpeed;
        person.x += Math.sin(person.yaw) * person.walkSpeed * dt;
        person.y += Math.cos(person.yaw) * person.walkSpeed * dt;
      }
    }
    const shown = people.concat(crowd.plaza(dt, 1.1, isWalkable));
    crowd.draw(shown, [3, -2]);
    crowd.glide(0.01);
    const digest = createDigest();
    const levels = [260, 160, 60].map((capacity) => meshes.find((mesh) => mesh.cap == capacity));
    for (const mesh of [...levels, ...Object.keys(crowd.typeMeshes).map(Number).sort((a, b) => a - b).map((key) => crowd.typeMeshes[key])]) {
      if (!mesh || !mesh.userData.on) continue;
      if (!geometries.has(mesh)) geometries.set(mesh, geometryPrint(mesh.geometry));
      const drawn = Math.min(mesh.geometry.drawRange.count, mesh.geometry.index.count);
      const numbers = mesh.D.array.subarray(0, mesh.n * 20);
      digest.number(mesh.n).number(drawn).numbers(numbers);
      dump(`толпа ${seed} кадр ${frame} людей ${mesh.n}`, [...numbers]);
    }
    const breath = meshes.find((mesh) => !mesh.cap);
    if (breath?.userData.on) {
      const { iA, iB } = breath.geometry.attributes;
      for (let i = 0; i < breath.geometry.instanceCount; i++) digest.numbers([...iA.array.subarray(i * 4, i * 4 + 4), ...iB.array.subarray(i * 4, i * 4 + 4)]);
    }
    digest.number(crowd.stats.tris).number(shown.length);
    frames.push(digest.hex);
  }
  return { frames, geometries: [...geometries.values()].sort(), after: random() };
};
const runs = [runCrowd(false, false, 2, 1), runCrowd(true, false, 1, 2), runCrowd(false, true, 0, 3)];
writeFileSync(new URL('../crates/world/tests/crowd.json', import.meta.url), JSON.stringify({ prints, rows, runs }, null, 1) + '\n');
