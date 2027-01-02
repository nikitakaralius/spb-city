/**
 * Снимает со старой игры отпечатки оружия: модули, сборки, перезарядку, разброс, руки, дым, гильзы. Кладёт в crates/play/tests/weapon/reference.json.
 * Из папки game: node --import ../client/scripts/wgsl-hook.ts tools/weapon-reference.ts
 */
import { mkdirSync, writeFileSync } from 'node:fs';
import { createAccuracy, createSway } from '../../client/src/weapon/accuracy.ts';
import { WEAPONS } from '../../client/src/weapon/catalog.ts';
import { createHipfire } from '../../client/src/weapon/hipfire.ts';
import { createModules, standardMagazine, standardParts } from '../../client/src/weapon/modules.ts';
import { RACKS } from '../../client/src/weapon/modules/catalog.ts';
import { createStash, FINDS } from '../../client/src/weapon/modules/stash.ts';
import { createArsenal } from '../../client/src/weapon/arsenal.ts';
import { createHeft } from '../../client/src/weapon/heft.ts';
import { createIdle, heaviness } from '../../client/src/weapon/idle.ts';
import { lean, shakySpeed, steadiness } from '../../client/src/weapon/lean.ts';
import { lightFor, smokeColor } from '../../client/src/weapon/light.ts';
import { refit } from '../../client/src/weapon/magazine.ts';
import { climbView, createStance, followPlayer, followPose, holdWeapon, lowered, poseOf, shakeView, takeInHands } from '../../client/src/weapon/pose.ts';
import { breadthOf, forwardOf, lensFor, pointOn, seenAt, toWorld } from '../../client/src/weapon/projection.ts';
import { flashQuads, lensQuad, reticleQuad, tracerQuads } from '../../client/src/weapon/quads.ts';
import { createRecoil } from '../../client/src/weapon/recoil.ts';
import { createShells } from '../../client/src/weapon/shells.ts';
import { createSmoke, puffQuads, wispQuads } from '../../client/src/weapon/smoke.ts';
import { createSwing } from '../../client/src/weapon/swing.ts';
import { beginReload, createTrigger, pull, release, step as stepTrigger, take } from '../../client/src/weapon/trigger.ts';
import { toClip } from '../../client/src/shared/clip.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { createCrates } from '../../client/src/weapon/crates.ts';
import { armsIn, BATTLE, CITY, keyOf } from '../../client/src/weapon/crates/grid.ts';
import { packGuns } from '../../client/scripts/gun-models.ts';
import { createWeaponModels } from '../../client/src/weapon/models.ts';
import { buildBag } from '../../client/src/weapon/models/bag.ts';
import { directionTo, loudnessAt, toneAt } from '../../client/src/weapon/far-shot.ts';
import { layOut, nearestTile, scaleFor } from '../../client/src/weapon/bench/layout.ts';
import { createBenchMotion } from '../../client/src/weapon/bench/motion.ts';
import { drawParts } from '../../client/src/weapon/bench/picture.ts';
import { powerAt } from '../../client/src/weapon/pellets.ts';
import { cellAt, layOut as layOutMenu, scaleFor as menuScale } from '../../client/src/weapon/search/layout.ts';
import { matrixOf } from '../../client/src/weapon/search/plane.ts';
import { closenessOf } from '../../client/src/weapon/whizz.ts';
import type { TriggerEvent } from '../../client/src/weapon/trigger.ts';
import type { WeaponName } from '../../client/src/weapon/catalog.ts';
import type { Plan, Reload } from '../../client/src/weapon/reload/plan.ts';
import type { AimView } from '../../client/src/weapon/aim.ts';

type Digest = ReturnType<typeof createDigest>;
const NAMES = Object.keys(WEAPONS) as WeaponName[];
const reference: Record<string, Record<string, string>> = {};
const record = (group: string, name: string, run: (digest: Digest) => void) => {
  const digest = createDigest();
  run(digest);
  (reference[group] ??= {})[name] = digest.hex;
};

const maybe = (digest: Digest, values?: (number | boolean | undefined)[] | null) => digest.numbers((values ?? []).map(Number));

const digestPlan = (digest: Digest, { duration, steps, pose }: Plan) => {
  digest.number(duration);
  for (const { at, sound, nudge, drop, load, unlock, pump } of steps) {
    digest.number(at).text(sound ?? '');
    const { back = 0, lift = 0, side = 0, pitch = 0, yaw = 0, roll = 0, view = {} } = nudge ?? {};
    digest.numbers([back, lift, side, pitch, yaw, roll, view.pitch ?? 0, view.yaw ?? 0, view.roll ?? 0, view.zoom ?? 0]);
    maybe(digest, drop && [...drop.velocity, ...drop.spin]);
    maybe(digest, [!!load, !!unlock, !!pump]);
  }
  for (let now = -0.05; now < duration + 0.1; now += 0.037) {
    const { gun, hand, magazine, slide } = pose(now);
    digest.numbers([...gun.shift, ...gun.turn, ...hand.shift, ...hand.turn]).text(magazine);
    maybe(digest, slide === undefined ? [] : [slide]);
  }
};
const digestReload = (digest: Digest, reload: Reload) => {
  for (const [dry, count] of [[false, 1], [false, 3], [true, 7]] as const) digestPlan(digest, reload({ dry, count }));
};
const digestView = (digest: Digest, { sight, window, distance, time, zoom, kick, reticle, lens }: AimView) => {
  digest.numbers([...sight, ...window, distance, time, zoom, kick ?? 1]);
  maybe(digest, reticle && [reticle.size, reticle.dot ?? 0, reticle.ring ?? 0]);
  maybe(digest, lens && [lens.radius, !!lens.etched]);
};

type Modules = ReturnType<typeof createModules>;
const digestBuild = (digest: Digest, modules: Modules, name: WeaponName) => {
  const { climb, kick, cone, hip, sway, flash, aimTime, reload, pace, reach } = modules.factors(name);
  digest.numbers([climb, kick, cone, hip, sway, flash, aimTime, reload, pace, reach]);
  const gun = modules.weapon(name);
  const { cycle, bolt } = gun;
  digest.text(gun.title);
  maybe(digest, [gun.automatic, gun.interval, gun.damage, gun.range ?? 0, ...gun.falloff, gun.capacity, gun.reserve, !!gun.boltLocks, !!gun.pump, gun.pellets ?? 0]);
  maybe(digest, cycle && [cycle.time, cycle.delay, cycle.eject, cycle.push]);
  maybe(digest, bolt && [...bolt.reach, ...bolt.axis, bolt.turn]);
  digest.numbers([...gun.at, ...gun.turn, ...gun.muzzle, gun.slideTravel, gun.climb, gun.spread, gun.flash, ...gun.port, gun.toss, gun.smoke.heat, gun.smoke.puffs]);
  digest.numbers([gun.punch, gun.force, ...gun.hand, ...gun.grip, ...gun.grab, +!!gun.quiet]);
  digest.text(gun.voice ?? '').text(gun.caliber ?? '').text(gun.barrel ?? '');
  digestReload(digest, gun.reload);
  digestView(digest, modules.view(name));
  digest.text(modules.parts(name).join()).text(modules.riders(name).join()).text(modules.idle(name).join());
  digest.text(modules.hand(name)).text(modules.magazine(name)).text(modules.title(name));
  digest.number(modules.handBack(name));
  for (const [part, by] of Object.entries(modules.moved(name))) digest.text(part).number(by);
  for (const [slot, point] of Object.entries(modules.points(name))) digest.text(slot).numbers(point);
};

for (const name of NAMES) {
  record('rack', name, (digest) => {
    digest.text(standardParts(name).join()).text(standardMagazine(name));
    for (const [slot, { title, side, at, options }] of Object.entries(RACKS[name])) {
      digest.text(slot).text(title).text(side).numbers(at);
      for (const option of options) {
        digest.text(option.name).text(option.title).text(option.part ?? (option.part === null ? '-' : '')).text(option.hand ?? '');
        maybe(digest, option.tip === undefined ? [] : [option.tip]);
        maybe(digest, [!!option.behind, !!option.replaces, !!option.rides]);
        digest.text(option.icon?.part ?? '').number(option.icon?.above ?? 0);
        digest.text(option.good.join()).text(option.bad.join());
      }
    }
  });
  for (const [slot, { options }] of Object.entries(RACKS[name]))
    for (const option of options)
      record('single', `${name} ${slot} ${option.name}`, (digest) => {
        const modules = createModules();
        modules.fit(name, slot, option.name);
        digestBuild(digest, modules, name);
      });
  record('mixed', name, (digest) => {
    const modules = createModules();
    const dice = createDice(77);
    for (let round = 0; round < 60; round++) {
      const rows = Object.entries(RACKS[name]);
      const [slot, { options }] = rows[dice.below(rows.length)];
      modules.fit(name, slot, options[dice.below(options.length)].name);
      digestBuild(digest, modules, name);
    }
  });
}

record('stash', 'finds', (digest) => {
  const dice = createDice(78);
  const finds = Object.keys(FINDS) as (keyof typeof FINDS)[];
  for (let round = 0; round < 40; round++) {
    const stash = createStash({ all: round % 10 === 9 });
    const modules = createModules();
    for (let i = dice.below(8); i >= 0; i--) {
      stash.add(finds[dice.below(finds.length)]);
      const name = NAMES[dice.below(NAMES.length)];
      digest.number(+stash.hasNews(name));
      if (dice.below(3) === 0) stash.look(name);
      for (const one of NAMES) {
        digest.number(+stash.hasNews(one));
        digest.text(stash.spare(one, modules.fitted(one)).map(([slot, option]) => `${slot}:${option}`).join());
        for (const [slot, { options }] of Object.entries(RACKS[one])) for (const option of options) digest.number(+stash.has(one, slot, option.name));
      }
    }
  }
});

record('spread', 'cones', (digest) => {
  const dice = createDice(79);
  for (const name of NAMES) {
    const [hipfire, accuracy, sway] = [createHipfire(), createAccuracy(), createSway()];
    for (let i = 0; i < 400; i++) {
      const motion = { speed: dice.between(0, 9), air: dice.below(5) === 0 };
      const dt = dice.between(0.001, 0.03);
      const [crouched, moving] = [dice.unit(), dice.unit()];
      if (dice.below(8) === 0) {
        hipfire.shot(name);
        accuracy.shot(name);
      }
      if (dice.below(60) === 0) {
        hipfire.reset();
        accuracy.reset();
      }
      hipfire.step(name, dt, motion);
      accuracy.step(name, dt, motion);
      sway.step(dt, i % 200 > 60);
      digest.numbers([hipfire.cone(name), accuracy.cone(name, crouched), accuracy.moving, ...sway.turn(name, { crouched, moving })]);
    }
  }
});

let clock = 0;
Object.defineProperty(globalThis.performance, 'now', { value: () => clock, configurable: true });
const listeners: Record<string, (event: object) => void> = {};
Object.assign(globalThis, { addEventListener: (name: string, run: (event: object) => void) => (listeners[name] = run) });
const { createSprint } = await import('../../client/src/weapon/sprint.ts');

const vector = (dice: ReturnType<typeof createDice>, reach: number) => [dice.between(-reach, reach), dice.between(-reach, reach), dice.between(-reach, reach)];
const cameraOf = (dice: ReturnType<typeof createDice>) => {
  const [yaw, pitch] = [dice.between(-3, 3), dice.between(-1, 1)];
  const [cy, sy, cp, sp] = [Math.cos(yaw), Math.sin(yaw), Math.cos(pitch), Math.sin(pitch)];
  return {
    matrixWorld: { elements: [cy, 0, -sy, 0, sy * sp, cp, cy * sp, 0, sy * cp, -sp, cy * cp, 0, ...vector(dice, 50), 1] },
    projectionMatrix: { elements: [dice.between(0.8, 2), 0, 0, 0, 0, dice.between(1, 3), 0, 0, 0, 0, -1, -1, 0, 0, -0.2, 0] },
  };
};
const DT = 1 / 60;

const digestEvents = (digest: Digest, events: TriggerEvent[]) => {
  for (const { type, step, stage, drop, nudge } of events) digest.text(type).text(step ?? stage ?? '').numbers([...(drop?.velocity ?? [])]).number(nudge?.pitch ?? 0);
};
for (const name of NAMES)
  record('trigger', name, (digest) => {
    const dice = createDice(80);
    const modules = createModules();
    const state = createTrigger();
    const store = { loaded: 3, reserve: WEAPONS[name].capacity * 2 };
    take(state, name, modules.weapon(name), store);
    for (let i = 0; i < 2400; i++) {
      const weapon = modules.weapon(name);
      const act = dice.below(60);
      const ready = dice.below(40) !== 0;
      if (act < 3) digestEvents(digest, pull(state, weapon, store));
      if (act === 3) release(state, weapon, ready);
      if (act === 4 && dice.below(4) === 0) beginReload(state, weapon, store);
      if (act === 5 && dice.below(20) === 0) {
        const rows = Object.entries(RACKS[name]);
        const [slot, { options }] = rows[dice.below(rows.length)];
        modules.fit(name, slot, options[dice.below(options.length)].name);
        Object.assign(store, refit(store, modules.weapon(name).capacity));
        take(state, name, modules.weapon(name), store);
      }
      if (act === 6 && dice.below(8) === 0) store.reserve += 30;
      digestEvents(digest, stepTrigger(state, modules.weapon(name), store, dice.between(0.004, 0.03), ready));
      digest.numbers([state.cooldown, state.pumped, +state.trigger, +state.tapped, +state.locked, state.reload?.time ?? -1, state.reload?.duration ?? -1, store.loaded, store.reserve]);
    }
  });

record('arsenal', 'deals', (digest) => {
  const dice = createDice(81);
  const arsenal = createArsenal();
  for (let i = 0; i < 600; i++) {
    if (dice.below(50) === 0) arsenal.reset();
    const [name, held] = [NAMES[dice.below(NAMES.length)], dice.below(4) ? NAMES[dice.below(NAMES.length)] : null];
    const [bag, drop, rounds] = [dice.below(2) === 0, dice.below(3) ? undefined : NAMES[dice.below(NAMES.length)], dice.below(4) ? undefined : { loaded: dice.below(20), reserve: dice.below(60) }];
    const spent = arsenal.ammo[NAMES[dice.below(NAMES.length)]];
    spent.loaded = dice.below(spent.loaded + 1);
    spent.reserve = dice.below(spent.reserve + 1);
    const offer = arsenal.offer(name, held, { bag });
    const deal = arsenal.take(name, held, { bag, drop, rounds });
    digest.text(offer ? `${offer.kind} ${offer.drop ?? ''}` : '').text(deal ? `${deal.kind} ${deal.drop ?? ''}` : '').text(arsenal.slots.map((slot) => slot ?? '').join());
    for (const one of NAMES) digest.numbers([arsenal.ammo[one].loaded, arsenal.ammo[one].reserve]);
  }
});

for (const name of NAMES)
  record('hands', name, (digest) => {
    const dice = createDice(82);
    Math.random = createRandom(5);
    clock = 1000;
    const modules = createModules();
    const [weapon, view] = [modules.weapon(name), modules.view(name)];
    const [state, store] = [createTrigger(), { loaded: weapon.capacity, reserve: 500 }];
    const [stance, recoil, swing, heft, idle, sprint] = [createStance(), createRecoil(name), createSwing(), createHeft(), createIdle(), createSprint({ battle: dice.below(2) === 0 })];
    take(state, name, weapon, store);
    takeInHands(stance, weapon);
    const player = { x: 0, y: 0, yaw: 0, pitch: 0 };
    let [vx, vy, aim, phase] = [0, 0, 0, 0];
    for (let i = 0; i < 1800; i++) {
      const dt = dice.between(0.006, 0.03);
      clock += dt * 1000;
      const resting = i > 1000;
      if (i % 90 === 0) {
        [vx, vy] = resting ? [0, 0] : [dice.between(-7, 7), dice.between(-7, 7)];
        aim = resting ? 0 : dice.unit();
        if (!resting && dice.below(3) === 0) beginReload(state, weapon, store);
        if (dice.below(4) === 0) listeners.keydown({ code: 'ShiftLeft', repeat: false });
        if (dice.below(4) === 0) listeners.keyup({ code: 'ShiftLeft' });
      }
      if (!resting && dice.below(40) === 0) {
        recoil.shot(dice.between(0.5, 2));
        Object.assign(stance, { slide: 1, flash: 1, rise: stance.rise + weapon.climb });
        store.loaded = Math.max(0, store.loaded - 3);
      }
      player.x += vx * dt;
      player.y += vy * dt;
      if (!resting) player.yaw += dice.between(-0.1, 0.1);
      const speed = Math.hypot(vx, vy);
      phase += speed * dt;
      const running = sprint.ask(dice.below(6) !== 0, dice.between(-0.2, 1), dice.below(200) === 0);
      stepTrigger(state, weapon, store, dt, false);
      const pose = poseOf(weapon, state.reload);
      recoil.step(dt);
      followPose(stance, pose, dt);
      player.pitch = climbView(stance, player.pitch, dt);
      const walked = followPlayer(stance, player, dt);
      sprint.step(dt, { speed, reloading: Boolean(state.reload) });
      const footing = { stance: 'stand' as const, crouched: dice.unit() * (i % 400 > 200 ? 1 : 0), sliding: dice.unit() * (i % 300 > 250 ? 1 : 0), lowered: 0 };
      const carried = sprint.place(name, lean({ at: weapon.at, turn: weapon.turn }, footing), phase);
      heft.step(dt, [vx, vy] as never, player.yaw);
      swing.step(dt, player.yaw, heaviness(view.time));
      idle.step(dt, { speed: walked, busy: !resting && dice.below(3) === 0, crouched: footing.crouched, weight: heaviness(view.time) });
      const held = holdWeapon(stance, { view, carried, recoil, aim, carry: sprint.carry, breadth: 0.7, phase, speed: walked, dt });
      const placed = lowered(swing.place(heft.place(idle.place(held), aim), aim), i % 500 > 450 ? 0.5 : 0);
      digest.numbers([...placed.offset, ...placed.turn, player.pitch, walked, sprint.carry, sprint.raise, sprint.boost(), +sprint.ready, +running, shakySpeed(walked, footing), steadiness(footing)]);
      digest.numbers(shakeView([0.1, 0.2, 0.3], stance, recoil.view().turn, sprint.look(phase), aim));
      digest.numbers([...stance.hand, ...stance.handTurn, stance.slide, stance.flash, stance.raise]);
      if (i % 20 === 0) {
        const camera = cameraOf(dice) as never;
        const lens = lensFor({ width: dice.between(300, 2000), height: dice.between(300, 2000) });
        const muzzle = pointOn(placed, weapon.muzzle);
        digest.numbers([...lens, ...muzzle, ...seenAt(camera, lens, muzzle), ...toWorld(camera, forwardOf(placed), 0), breadthOf({ width: dice.between(300, 900), height: 900 })]);
        const light = lightFor(camera, { x: 0.4, y: 0.8, z: 0.45 }, { sun: [3, 2.8, 2.4], top: [0.3, 0.45, 0.7], bottom: [0.25, 0.22, 0.2] });
        digest.numbers([...light.sun, ...light.sunColor, ...light.sky, ...light.earth, ...smokeColor(light)]);
      }
    }
  });

record('air', 'smoke', (digest) => {
  const dice = createDice(83);
  Math.random = createRandom(6);
  const smoke = createSmoke();
  for (let i = 0; i < 900; i++) {
    const [muzzle, forward] = [vector(dice, 1), vector(dice, 1)];
    if (dice.below(25) === 0) smoke.shot(muzzle, forward, { heat: dice.between(0, 0.6), puffs: dice.below(7) });
    if (dice.below(300) === 0) smoke.cool();
    if (dice.below(500) === 0) smoke.clear();
    smoke.step(dice.between(0.004, 0.03), muzzle, forward);
    if (i % 30) continue;
    const camera = cameraOf(dice);
    const view = { toClip: (point: number[]) => toClip(camera as never, point.map((value, axis) => value + camera.matrixWorld.elements[12 + axis] - 2 * camera.matrixWorld.elements[8 + axis])), zoom: dice.between(1, 3), aspect: dice.between(0.5, 2) };
    digest.number(smoke.state.heat).numbers(wispQuads(smoke.state.wisps, view, [0.1, 0.2, 0.3])).numbers(puffQuads(smoke.state.puffs, view, [0.3, 0.2, 0.1]));
  }
});

record('air', 'shells', (digest) => {
  const dice = createDice(84);
  Math.random = createRandom(7);
  const player = { x: 1, y: 2 };
  const ground = (x: number, y: number, below?: number) => {
    const height = x > 1.5 ? -2 : Math.sin(x * 3) * 0.2 + y * 0.1;
    return x < -2 || height > below! ? null : height;
  };
  let layer: { attributes: Record<string, { array: Float32Array }>; instanceCount: number } | undefined;
  class Attribute {
    declare array: Float32Array;
    constructor(array: Float32Array) {
      this.array = array;
    }
  }
  class Geometry {
    attributes: Record<string, unknown> = {};
    setAttribute(name: string, value: unknown) { this.attributes[name] = value; }
    setIndex() {}
  }
  const kit = { Geometry, Attribute, InstancedAttribute: Attribute, isInSight: () => true, add: (geometry: typeof layer) => ({ geometry: (layer = geometry), userData: {} }) };
  const shells = createShells({ ground, water: (x: number) => x > 1.5, waterLevel: -1.5, player } as never, { onLand: (name, loudness) => digest.text(name).number(loudness).number(Math.random()) });
  for (let i = 0; i < 4000; i++) {
    if (dice.below(20) === 0) shells.add(NAMES[dice.below(NAMES.length)], { at: vector(dice, 2), speed: vector(dice, 3), yaw: dice.unit() });
    shells.step(dice.between(0.004, 0.03));
    if (i % 50) continue;
    shells.draw(kit as never);
    const { iA, iB } = layer!.attributes;
    digest.numbers(iA.array.subarray(0, layer!.instanceCount * 4)).numbers(iB.array.subarray(0, layer!.instanceCount * 4));
  }
});

record('air', 'quads', (digest) => {
  const dice = createDice(85);
  for (let i = 0; i < 300; i++) {
    const lens = [dice.between(1, 3), dice.between(1, 3)];
    const at = [dice.between(-0.1, 0.1), dice.between(-0.1, 0.1), dice.between(-1, -0.1)];
    digest.numbers(flashQuads({ center: at, size: dice.between(0.1, 1), turn: dice.between(0, 3), strength: dice.unit() }, lens));
    digest.numbers(reticleQuad(at, { size: dice.unit(), dot: dice.unit(), ring: dice.unit() }, lens));
    digest.numbers(lensQuad(at, { radius: dice.between(0.01, 0.1), etched: dice.below(2) === 0, mark: [dice.unit(), dice.unit()], open: dice.unit() }, lens));
    const camera = cameraOf(dice) as never;
    digest.numbers(tracerQuads({ from: vector(dice, 60), to: vector(dice, 90), age: dice.between(0, 0.12) }, (point) => toClip(camera, point), 1.5));
  }
});

const gunModels = createWeaponModels(JSON.parse(packGuns(new URL('../../client/models/', import.meta.url))));
for (const [name, mesh] of Object.entries(gunModels.crates(['pistol', 'rifle', 'medkit', 'module']))) record('models', `crate-${name}`, (digest) => digest.numbers(mesh()));
for (const open of [false, true]) record('models', `bag-${open}`, (digest) => digest.numbers(buildBag({ open })));
for (const [name, picture] of Object.entries(gunModels.pictures()))
  record('models', `picture-${name}`, (digest) => {
    const { mesh, behind } = picture();
    digest.numbers(mesh).number(Number(Boolean(behind)));
  });
for (const name of NAMES)
  record('models', `gun-${name}`, (digest) => {
    for (const [part, mesh] of Object.entries(gunModels.parts(name)).sort(([a], [b]) => (a < b ? -1 : 1))) digest.text(part).numbers(mesh);
  });

const FINDS_LIST = Object.keys(FINDS);
/** Город, в котором часть мест занята, часть далеко от улиц. */
const streets = (player: { x: number; y: number }) => ({
  player,
  freeAt: (x: number, y: number) => (Math.sin(x * 0.3) > 0.8 ? null : [x + Math.sin(y) * 4, y + Math.cos(x) * 4]),
  streetAt: (x: number, y: number) => Math.sin(x * 0.02 + y * 0.03) > -0.3,
  ground: (x: number, y: number) => (Math.sin(y) > 0.9 ? null : Math.sin(x * 0.01)),
});
for (const battle of [false, true])
  record('crates', battle ? 'battle' : 'city', (digest) => {
    const dice = createDice(91);
    const player = { x: 0, y: 0 };
    const game = streets(player);
    const grid = battle ? BATTLE : CITY;
    const crates = createCrates(game as never, {}, { battle });
    const packOf = () => ({ weapons: NAMES.filter(() => dice.below(12) === 0), kits: dice.below(3), modules: FINDS_LIST.filter(() => dice.below(12) === 0) });
    for (let i = 0; i < 3000; i++) {
      if (dice.below(10) === 0) [player.x, player.y] = [player.x + dice.between(-60, 90), player.y + dice.between(-90, 60)];
      if (dice.below(700) === 0) crates.reset();
      if (dice.below(300) === 0) crates.settle();
      if (battle && dice.below(200) === 0)
        crates.fill(grid.cellsAround(player.x, player.y, 6).filter(() => dice.below(3) > 0).map(({ column, row }, number) => ({ number, cell: { column, row }, pack: packOf() })) as never);
      if (battle && dice.below(3) === 0) digest.number(Number(crates.lift(dice.below(150), packOf() as never, dice.below(3) === 0 ? NAMES[dice.below(NAMES.length)] : 'empty')));
      if (!battle && dice.below(4) === 0 && crates.all().length) crates.open(crates.all()[dice.below(crates.all().length)], dice.between(0, 900));
      crates.step(i * 16);
      if (i % 5) continue;
      for (const crate of crates.all()) {
        digest.text(keyOf(crate)).text(crate.weapon).numbers([crate.x, crate.y, crate.height, crate.yaw]);
        if ('pack' in crate) digest.number((crate as never as { number: number }).number).text(JSON.stringify(crate.pack));
      }
      const some = crates.get(dice.below(100));
      digest.text(some ? keyOf(some) : '');
    }
    for (const cell of grid.cellsAround(0, 0, 20)) digest.text(armsIn(cell)).text(keyOf(cell));
  });

const screenOf = (dice: ReturnType<typeof createDice>) => ({ width: dice.between(320, 2600), height: dice.between(320, 1500) });
record('screens', 'bench-layout', (digest) => {
  const dice = createDice(101);
  for (const name of NAMES)
    for (let i = 0; i < 12; i++) {
      const screen = screenOf(dice);
      const tiles = layOut(RACKS[name], screen);
      digest.number(scaleFor(screen));
      for (const { slot, option, x, y } of tiles) digest.text(slot).text(option).numbers([x, y]);
      for (let j = 0; j < 20; j++) {
        const near = nearestTile(tiles, [dice.between(-700, 700), dice.between(-400, 400)]);
        digest.text(near ? `${near.slot} ${near.option}` : '');
      }
    }
});
record('screens', 'bench-motion', (digest) => {
  const dice = createDice(102);
  const motion = createBenchMotion();
  let open = false;
  for (let i = 0; i < 4000; i++) {
    if (dice.below(80) === 0) open = !open;
    motion.step(dice.between(0.004, 0.05), open, [dice.between(-1, 1), dice.between(-1, 1)]);
    const { at, turn } = motion.place({ at: vector(dice, 1) as never, turn: vector(dice, 1) as never }, dice.unit());
    digest.numbers([...at, ...turn]);
  }
});
/** Холст, который запоминает, что на нём закрасили. */
const drawnFaces: number[][] = [];
Object.assign(globalThis, {
  document: {
    createElement: () => {
      let face: number[] = [];
      const add = (x: number, y: number) => void face.push(x, y);
      const context = { fillStyle: '', strokeStyle: '', beginPath: () => (face = []), moveTo: add, lineTo: add, closePath() {}, stroke() {}, fill: () => void drawnFaces.push([...face, parseInt(context.fillStyle.slice(4))]) };
      return { getContext: () => context };
    },
  },
});
for (const name of NAMES)
  record('screens', `bench-pictures-${name}`, (digest) => {
    const parts = gunModels.parts(name) as Record<string, number[]>;
    for (const { options } of Object.values(RACKS[name])) {
      drawnFaces.length = 0;
      const drawn = drawParts(options.map(({ part = 'frame', icon, tip, behind }) => ({ mesh: parts[icon?.part ?? part!], above: icon?.above, tip, behind })), { width: 116, height: 46 });
      digest.numbers(drawn.map((canvas) => Number(Boolean(canvas))));
      for (const face of drawnFaces) digest.numbers(face);
    }
  });
record('screens', 'search-layout', (digest) => {
  const dice = createDice(103);
  for (let guns = 0; guns < 5; guns++)
    for (let small = guns ? 0 : 1; small < 14; small++)
      for (const narrow of [false, true]) {
        const layout = layOutMenu(guns, small, narrow);
        digest.numbers([layout.width, layout.height, menuScale(layout, screenOf(dice))]);
        for (const { kind, index, x, y, width, height } of layout.cells) digest.text(kind).numbers([index ?? -1, x, y, width, height]);
        for (let i = 0; i < 20; i++) {
          const cell = cellAt(layout, [dice.between(-60, layout.width + 60), dice.between(-60, layout.height + 60)]);
          digest.text(cell ? `${cell.kind} ${cell.index ?? ''}` : '');
        }
      }
});
record('screens', 'search-matrix', (digest) => {
  const dice = createDice(104);
  for (let i = 0; i < 300; i++)
    digest.numbers(matrixOf(cameraOf(dice) as never, { corner: vector(dice, 60), right: vector(dice, 0.01), down: vector(dice, 0.01) }, screenOf(dice)));
});
record('shots', 'far', (digest) => {
  const dice = createDice(105);
  for (let i = 0; i < 2000; i++) {
    const [from, to, ear, distance] = [vector(dice, 40), vector(dice, 40), vector(dice, 10), dice.between(0, 900)];
    digest.numbers([closenessOf(from, to, ear), loudnessAt(distance), toneAt(distance), ...directionTo(from, to)]);
    for (const { falloff } of Object.values(WEAPONS)) digest.number(powerAt(distance, falloff));
  }
});

const folder = new URL('../crates/play/tests/weapon/', import.meta.url);
mkdirSync(folder, { recursive: true });
writeFileSync(new URL('reference.json', folder), `${JSON.stringify(reference, null, 1)}\n`);
