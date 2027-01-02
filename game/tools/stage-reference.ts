/** Снимает отпечатки площадки с фигурами: сетка отряда и игроков с оружием, кости в позах. node --import ./client/scripts/wgsl-hook.ts game/tools/stage-reference.ts */
import { writeFileSync } from 'node:fs';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import { makeSkin } from '../../client/src/engine/page/people/skeleton.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { standIn } from './lib/stand-ins.ts';

const skeleton = await import('../../client/src/engine/page/people/skeleton.ts');
const figure = { ...skeleton, makePersonModel: (person: any) => makeSkin(person, 1) };
for (const file of ['scene-engine/stage.ts', 'scene-engine/mesh-buffers.ts']) standIn(file, { '../../people/figure.ts': figure });
const fakeCanvas = { getContext: () => new Proxy({}, { get: (_, name) => (name === 'getImageData' ? () => ({ data: new Uint8Array(4) }) : () => {}), set: () => true }), width: 0, height: 0 };
Object.assign(globalThis, { location: { search: '' }, OffscreenCanvas: class { constructor() { return fakeCanvas as never; } } });

const { createSceneBuilder } = await import('../../client/src/engine/page/places/scene-engine/scene-builder.ts');
const { createSquadPlace } = await import('../../client/src/police/squad/place.ts');
const { aimPose, walkPose } = await import('../../client/src/police/squad/poses.ts');
const { createFigures } = await import('../../client/src/net/figures.ts');

const game: any = { player: { x: 0, y: 0 }, ground: () => 0, sceneManager: { entries: [] } };
createFigures(game).show([], true);
const figuresPlace = game.sceneManager.entries[0].description;
const GROUND = 2.5;

const build = (place: any) => {
  Object.assign(place, { x: 120, y: -340 });
  const built: Record<string, Float32Array | Uint32Array> = {};
  let bones: any;
  const tools: any = {
    isLite: () => false,
    player: { x: 1e6, y: 0 },
    groundAt: () => GROUND,
    prepareProto: buildPropGeometry,
    addMesh: (geometry: any, _v: string, _f: string, uniforms: any) => {
      for (const [name, attribute] of Object.entries(geometry.attributes) as any) built[name] = attribute.array.slice();
      built.index = geometry.index.array.slice();
      bones = uniforms.uBn.value.image.data;
      built.transform = new Float32Array(uniforms.uW.value.elements);
      return { userData: {}, material: { userData: {} } };
    },
  };
  const next = createSceneBuilder(place, tools);
  let stage: any;
  while (!stage) stage = next();
  const prints = Object.fromEntries(Object.entries(built).map(([name, array]) => [name, createDigest().numbers(array).hex]));
  return { stage, prints, vertices: built.position.length / 3, bones: () => (stage.flush(), createDigest().numbers(bones).hex), boneData: () => bones };
};

const squad = build(createSquadPlace());
const atRest = squad.bones();
const dice = createDice(5);
const shown: string[] = [];
const hands: number[][] = [];
for (let round = 0; round < 40; round++) {
  for (const [slot, man] of squad.stage.people.entries()) {
    const [x, y, yaw, height] = [120 + dice.between(-90, 90), -340 + dice.between(-90, 90), dice.between(-4, 4), GROUND + dice.between(-1, 3)];
    const stand = { phase: dice.between(0, 6), pace: dice.between(0, 5), pitch: dice.between(-40, 40), kick: dice.unit() };
    const [sceneX, sceneZ] = squad.stage.at(x, y);
    if (slot % 4 == 3) man.at(slot, 0, 0, -60).pose({});
    else man.at(sceneX, sceneZ, (yaw * 180) / Math.PI, height - GROUND).pose(slot % 2 ? aimPose(stand) : walkPose(stand));
    const hand = man.hand('R');
    if (round == 0) hands.push([...squad.stage.world(hand.x, hand.z), hand.y + GROUND]);
  }
  shown.push(squad.bones());
}
const { createBody } = await import('../../client/src/net/body/motion.ts');
const { walk } = await import('../../client/src/net/gait.ts');

/** Двадцать игроков на шестнадцать мест: ходят, падают, летят, едут, стреляют и умирают. */
const playTroupe = () => {
  const WEAPONS = ['empty', 'rifle', 'pistol', 'shotgun', 'beretta', 'mp9', 'apc9', 'scar', 'aa12', 'mrad', 'barrett', 'ak12', 'akm', 'vityaz', 'pp2000', 'saiga', 'svch'];
  const city: any = { player: { x: 120, y: -340 }, ground: () => GROUND, sceneManager: { entries: [] } };
  const fallen: number[] = [];
  const troupe = createFigures(city, { onFall: ({ id }) => fallen.push(id) });
  troupe.show([], true);
  const [entry] = city.sceneManager.entries;
  const built = build(entry.description);
  entry.stage = built.stage;
  const dice = createDice(9);
  const players = Array.from({ length: 20 }, (_, i) => ({
    id: i * 7 + 1, phase: 0, shown: null, health: 100, dead: 0, body: createBody(0),
    place: { mode: 'walk', stance: 'stand', weapon: 'empty', x: 120 + dice.between(-80, 80), y: -340 + dice.between(-80, 80), height: GROUND, yaw: 0, pitch: 0, vx: 0, vy: 0 },
  })) as any[];
  const frames: unknown[] = [];
  for (let frame = 0; frame < 300; frame++) {
    for (const player of players) {
      const { place } = player;
      if (dice.unit() < 0.03) place.mode = ['walk', 'walk', 'walk', 'glide', 'fall'][dice.below(5)];
      if (dice.unit() < 0.03) place.stance = ['stand', 'stand', 'crouch', 'slide', 'ride'][dice.below(5)];
      if (dice.unit() < 0.05) place.weapon = WEAPONS[dice.below(17)];
      if (dice.unit() < 0.05) [place.vx, place.vy] = [dice.between(-9, 9), dice.between(-9, 9)];
      if (dice.unit() < 0.02) player.health = player.health ? 0 : 100;
      if (dice.unit() < 0.05) player.kick = 1;
      place.yaw += dice.between(-0.1, 0.1);
      place.pitch = dice.between(-0.7, 0.7);
      if (player.health) place.x += place.vx / 30;
      if (player.health) place.y += place.vy / 30;
      if (place.mode !== 'walk') place.height = GROUND + dice.between(3, 5);
      else place.height = GROUND;
      walk(player, { ...place }, 1 / 30);
    }
    const seen = players.filter(({ id }) => (Math.floor(frame / 20) + id) % 5 > 0).map(({ place, body, ...player }) => ({ ...place, ...player, body }));
    troupe.show(seen, true);
    if (frame % 10 == 9) troupe.move({ ...seen[3], x: seen[3].x + 0.5 });
    const targets = createDigest().numbers(troupe.targets().flatMap(({ id, x, z, bottom, height }) => [id!, x, z, bottom, height]));
    const muzzles = createDigest().numbers(players.flatMap(({ id }) => troupe.muzzle(id) ?? [0]));
    frames.push([built.bones(), targets.hex, muzzles.hex]);
  }
  return { frames, fallen };
};

const figures = build(figuresPlace);
const hidden = Array.from(figures.boneData().slice(16 * 16, 17 * 16));
writeFileSync(
  new URL('../crates/play/tests/people/stage.json', import.meta.url),
  JSON.stringify({ squad: { prints: squad.prints, vertices: squad.vertices, atRest, shown, hands }, figures: { prints: figures.prints, vertices: figures.vertices, atRest: figures.bones(), played: playTroupe() } }, null, 1) + '\n',
);
console.log(squad.vertices, figures.vertices, 'кость спрятанного ствола', hidden.join(' '));
