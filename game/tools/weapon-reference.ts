/** Снимает со старой игры отпечатки оружия: модули, сборки, перезарядку, разброс. Кладёт в crates/play/tests/weapon/reference.json. */
import { mkdirSync, writeFileSync } from 'node:fs';
import { createAccuracy, createSway } from '../../client/src/weapon/accuracy.ts';
import { WEAPONS } from '../../client/src/weapon/catalog.ts';
import { createHipfire } from '../../client/src/weapon/hipfire.ts';
import { createModules, standardMagazine, standardParts } from '../../client/src/weapon/modules.ts';
import { RACKS } from '../../client/src/weapon/modules/catalog.ts';
import { createStash, FINDS } from '../../client/src/weapon/modules/stash.ts';
import { createDice, createDigest } from './lib/digest.ts';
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

const folder = new URL('../crates/play/tests/weapon/', import.meta.url);
mkdirSync(folder, { recursive: true });
writeFileSync(new URL('reference.json', folder), `${JSON.stringify(reference, null, 1)}\n`);
