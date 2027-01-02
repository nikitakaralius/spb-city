/** Снимает отпечатки людей: сетки, позы, клипы. node --import ./client/scripts/wgsl-hook.ts game/tools/people-reference.ts */
import { writeFileSync } from 'node:fs';
import { buildPersonMesh } from '../../client/src/engine/page/people/body.ts';
import { buildCombinedPerson } from '../../client/src/engine/page/people/crowd/create-crowd/combined-person.ts';
import { pedestrianTypes } from '../../client/src/engine/page/people/crowd/pedestrian-types.ts';
import { buildFarPersonMesh } from '../../client/src/engine/page/people/far-person.ts';
import { LOOKS } from '../../client/src/engine/page/people/player-looks.ts';
import { makeSkin, PosedPerson } from '../../client/src/engine/page/people/skeleton.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { standIn } from './lib/stand-ins.ts';

standIn('page/people/crowd-animation.ts', { './figure.ts': { PosedPerson } });
const { bakePoseTexture, clipHandMasks, crowdClips } = await import('../../client/src/engine/page/people/crowd-animation.ts');

const meshes: Record<string, unknown> = {};
const prints: Record<string, string> = {};

const addMesh = (name: string, mesh: any, extra: number[] = []) => {
  const print = (values: ArrayLike<number>) => createDigest().numbers(values).hex;
  meshes[name] = {
    vertices: mesh.positions.length / 3,
    indices: mesh.indices.length,
    dry: mesh.dry ?? -1,
    prints: [mesh.positions, mesh.normals, mesh.paint, mesh.b, mesh.indices, extra].map(print),
  };
};

for (const type of pedestrianTypes as any[]) {
  for (const [season, outfit] of [['summer', type.summerOutfit], ['winter', type.x]]) {
    for (const detail of [0, 1]) {
      addMesh(`${type.typeName} ${season} ${detail}`, buildPersonMesh({ opts: 1, phone: 1, umbrella: 1, isFemale: type.isFemale, ...outfit }, detail as never));
    }
  }
}
addMesh('combined 0', buildCombinedPerson(0));
addMesh('combined 1', buildCombinedPerson(1));
addMesh('far', buildFarPersonMesh());

const addLook = (name: string, look: any) => {
  for (const detail of [0, 1] as const) {
    const [mesh, palette, code] = makeSkin(look, detail);
    addMesh(`${name} ${detail}`, mesh, [...Array.from({ length: 16 }, (_, i) => palette[i] ?? [0, 0, 0]).flat(), code]);
  }
};
(LOOKS as any[]).forEach((look, x) => addLook(`player ${x}`, { ...look, leftHandPose: 1, rightHandPose: 1, shoes: '#15161a', solid: false, x }));
const NAVY = { top: '#1b2743', pants: '#141a2b', belt: '#0b0c0f', hat: 'police', hatc: '#1a2440', shoes: '#0c0d10', shoe: 'boot', vest: '#b6cc00', stripe: '#e4e8ec', rightHandPose: 1 };
[{ height: 1.82, fat: 0.35 }, { height: 1.72, skin: '#e0b592' }, { height: 1.77, hair: '#6a4a2a' }, { height: 1.69, isFemale: 1, hair: '#7a5530' }, { height: 1.88 }].forEach((look, x) => addLook(`police ${x}`, { ...NAVY, ...look, x }));
['hidden', 'beanie', 'pom', 'cap', 'kepka', 'ushanka', 'platok', 'hood', 'beret', 'panama', 'brim', 'police', 'top', 'helmet'].forEach((hat, x) =>
  addLook(`hat ${x}`, { hat, hatc: '#8a3028', isFemale: x % 2, x, glasses: x % 3 || undefined, scarf: (x + 1) % 3 || undefined, glove: '#101010' }),
);
['bald', 'bob', 'braid', 'bun', 'crop', 'curly', 'knot', 'long', 'part', 'short', 'side', 'tail', 'top'].forEach((style, x) => {
  addLook(`hair ${x}`, { style, isFemale: x % 2, beard: x % 3 == 0 ? 1 : 0, must: x % 4 == 0 ? 1 : undefined, phones: 1, x });
  addLook(`hair under hat ${x}`, { style, hat: 'cap', isFemale: (x + 1) % 2, x });
});
['tee', 'shirt', 'knit', 'zip', 'suit', 'coat', 'puff', 'plaid', 'skin'].forEach((wear, x) => {
  addLook(`wear ${x}`, { wear, fat: x / 10 - 0.3, sleeve: x % 2 ? 0 : undefined, isFemale: x % 2, belt: '#111111', pack: 1, bag: (x % 3) + 1, x });
  addLook(`coat ${x}`, { wear, coat: (x % 2) + 1, skirt: x % 3, skirtc: '#445566', legs: '#223344', isFemale: 1, long: 1, camera: 1, x });
  addLook(`skirt ${x}`, { wear, skirt: (x % 2) + 1, isFemale: 1, umbrella: 1, phone: 1, x });
  addLook(`vest ${x}`, { wear, vest: '#b6cc00', stripe: '#ffffff', box: 1, stick: 1, x });
});
['reg', 'wide', 'slim', 'tight', 'sport', 'roll'].forEach((legFit, x) => addLook(`legs ${x}`, { legFit, shorts: x % 2 ? 1 : undefined, rightHandPose: x % 4, leftHandPose: x % 2, x }));
['sneak', 'shoe', 'boot', 'high', 'kir', 'heel'].forEach((shoe, x) => addLook(`shoe ${x}`, { shoe, legFit: x % 2 ? 'slim' : 'wide', isFemale: x % 2, x }));
addLook('shirtless', { top: '#d8a888', pants: '#d8a888', bald: 1, x: 3.5 });

const texture = bakePoseTexture() as any;
const tracks = Object.entries(crowdClips as any).map(([name, clip]: any) => {
  const row = 66 * 4;
  const texels = texture.image.data.subarray(clip.firstFrame * row, (clip.firstFrame + clip[0] + 1) * row);
  return { name, frames: clip[0], first: clip.firstFrame, period: clip.period, stride: clip.strideLength, miss: clip.miss ?? 0, hands: clipHandMasks[name], print: createDigest().numbers(texels).hex };
});

const dice = createDice(11);
const bones: any[] = [];
const figure = new PosedPerson({ set: (index: number, matrix: any) => void (bones[index] = matrix) }, { x: 3, y: 2, z: -5, height: 1.7 }) as any;
const poses = createDigest();
const some = (low: number, high: number, size = 1) => Array.from({ length: size }, () => dice.between(low, high));
const grip = () => ({
  handPoint: [some(-0.5, 0.5)[0], some(0.6, 1.7)[0], some(-0.2, 0.6)[0]],
  fingerDirection: some(-1, 1, 3),
  palmNormal: some(-1, 1, 3),
  elbowDirection: dice.unit() < 0.5 ? some(-1, 1, 3) : undefined,
});
const samples: number[][] = [];
for (let round = 0; round < 400; round++) {
  const pose: any = {
    tilt: some(-40, 40)[0], roll: some(-20, 20)[0], dy: some(-0.5, 0.5)[0], torso: some(-40, 40, 3), head: some(-40, 40, 3),
    leftArm: some(-90, 160, 3), rightArm: some(-90, 160, 3), leftElbow: some(0, 120)[0], rightElbow: some(0, 120)[0],
    leftLeg: some(-40, 90, 2), rightLeg: some(-40, 90, 2), leftKnee: some(0, 90)[0], rightKnee: some(0, 90)[0],
    leftFoot: some(-30, 30)[0], pelvisYaw: some(-20, 20)[0], pelvisRoll: some(-20, 20)[0], pelvisShift: some(-0.1, 0.1)[0],
  };
  if (round % 3 == 0) pose.free = true;
  if (round % 2) pose.leftGrip = { ...grip(), root: round % 4 == 1 ? 1 : 0, hip: round % 8 == 3 ? 1 : undefined };
  if (round % 5 == 0) pose.rightGrip = { ...grip(), root: 1, w: round % 10 ? 0.4 : undefined };
  figure.a = some(-400, 400)[0];
  figure.yawSign = round % 7 ? 1 : -1;
  figure.pose(pose);
  const numbers = [...Array(15).keys()].flatMap((bone) => [...bones[bone].elements]).concat(figure.miss);
  poses.numbers(numbers);
  if (round % 20 == 0) samples.push([figure.miss, ...bones[13].elements]);
}
prints.poses = poses.hex;

writeFileSync(new URL('../crates/world/tests/people.json', import.meta.url), JSON.stringify({ meshes, tracks, prints, samples }, null, 1) + '\n');
