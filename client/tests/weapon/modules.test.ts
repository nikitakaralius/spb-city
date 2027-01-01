import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { packGuns } from '../../scripts/gun-models.ts';
import { VIEWS } from '../../src/weapon/aim.ts';
import { WEAPONS } from '../../src/weapon/catalog.ts';
import { SOUNDS } from '../../src/weapon/gun-sound/table.ts';
import { refit } from '../../src/weapon/magazine.ts';
import { buildModules } from '../../src/weapon/models/modules.ts';
import { createModules, standardParts } from '../../src/weapon/modules.ts';
import { RACKS } from '../../src/weapon/modules/catalog.ts';
import { MOUNTS } from '../../src/weapon/modules/mounts.ts';
import { SIGHTS } from '../../src/weapon/modules/sights.ts';
import type { SightName } from '../../src/weapon/modules/sights.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { Reload } from '../../src/weapon/reload/plan.ts';

const NAMES = Object.keys(WEAPONS) as WeaponName[];
const everyOption = () => NAMES.flatMap((weapon) => Object.values(RACKS[weapon]).flatMap(({ options }) => options.map((option, i) => ({ weapon, i, option }))));
const fitAll = (...names: string[]) => {
  const modules = createModules();
  for (const [slot, { options }] of Object.entries(RACKS.rifle)) {
    const wanted = options.find(({ name }) => names.includes(name));
    if (wanted) modules.fit('rifle', slot, wanted.name);
  }
  return modules;
};

test('Modules_SightGripAndMagazineFitted_WeaponAsInCatalog', () => {
  // Arrange
  const modules = fitAll('holographic', 'vertical', 'standard');

  // Act
  const [weapon, view, factors] = [modules.weapon('rifle'), modules.view('rifle'), modules.factors('rifle')];

  // Assert
  assert.deepEqual([weapon, view], [WEAPONS.rifle, VIEWS.rifle]);
  assert.ok(Object.values(factors).every((factor) => factor === 1));
});

test('Modules_OptionChangesWhatServerChecks_TellsCaliber', () => {
  // Arrange
  const fields = ['damage', 'interval', 'range', 'falloff', 'pellets'];
  const options = everyOption();

  // Act
  const changed = options.filter(({ option: { weapon = {} } }) => !('caliber' in weapon) && fields.some((field) => field in weapon));

  // Assert
  assert.deepEqual(changed, []);
});

test('Modules_FoundWeapon_KicksMoreAndAimsSlower', () => {
  // Arrange
  const modules = createModules();

  // Act
  const [weapon, view] = [modules.weapon('rifle'), modules.view('rifle')];

  // Assert
  assert.ok(weapon.climb > WEAPONS.rifle.climb && view.time > VIEWS.rifle.time && view.zoom < VIEWS.rifle.zoom);
});

test('Modules_EveryOptionButStandard_HasGoodSide', () => {
  // Arrange
  const options = everyOption().filter(({ i, option }) => i > 0 && option.name !== 'irons');

  // Act
  const useless = options.filter(({ option: { good } }) => !good.length);

  // Assert
  assert.deepEqual(useless, []);
});

test('Hand_WithoutGrip_HoldsHandguard', () => {
  // Arrange
  const grips = ['none', 'vertical', 'angled', 'pointer'];

  // Act
  const hands = grips.map((grip) => fitAll(grip).hand('rifle'));

  // Assert
  assert.deepEqual(hands, ['openHand', 'hand', 'hand', 'openHand']);
});

test('Modules_EveryPart_ExistsInModel', () => {
  // Arrange
  const { modules: shared, ...guns } = JSON.parse(packGuns(new URL('../../models/', import.meta.url)));
  const built = Object.fromEntries(NAMES.map((name) => [name, { magazine: [1], ...buildModules(name, guns[name], shared, [0, -0.1, 0, 0, 0, 1, 1, 1, 1]) } as Record<string, number[]>]));

  // Act
  const missing = everyOption().filter(({ weapon, option: { part } }) => part && !built[weapon][part]?.length);

  // Assert
  assert.deepEqual(missing.map(({ weapon, option }) => `${weapon} ${option.name}`), []);
});

test('Stocks_AnyWeapon_LeaveIronSightsOpen', () => {
  // Arrange
  const { modules: shared, ...guns } = JSON.parse(packGuns(new URL('../../models/', import.meta.url)));
  const stocks = NAMES.flatMap((name) => (RACKS[name].stock?.options ?? []).flatMap(({ part }) => (part ? [{ name, part }] : [])));
  const topOf = ({ name, part }: (typeof stocks)[number]) => buildModules(name, guns[name], shared, [0, -0.1, 0, 0, 0, 1, 1, 1, 1], [part])[part].reduce((top, value, i) => (i % 9 === 1 ? Math.max(top, value) : top), -1);

  // Act
  const blocking = stocks.filter((stock) => topOf(stock) > RACKS[stock.name].sight.options[0].view!.sight![1]);

  // Assert
  assert.deepEqual(blocking, []);
});

/** Магазины под свой патрон оружия. */
const sameRounds = (name: WeaponName) => RACKS[name].magazine.options.filter(({ weapon }) => !weapon?.caliber);

test('Rack_AnyWeapon_IsFoundWithSmallestMagazine', () => {
  // Arrange
  const capacityOf = (name: WeaponName, weapon: { capacity?: number } = {}) => weapon.capacity ?? WEAPONS[name].capacity;

  // Act
  const wrong = NAMES.filter((name) => {
    const [first, ...others] = sameRounds(name).map(({ weapon }) => capacityOf(name, weapon));
    return others.some((capacity) => capacity < first);
  });

  // Assert
  assert.deepEqual(wrong, []);
});

test('StandardParts_FoundWeapon_HasNoOptics', () => {
  // Arrange
  const names = NAMES;

  // Act
  const withOptics = names.filter((name) => standardParts(name).some((part) => part in SIGHTS));

  // Assert
  assert.deepEqual(withOptics, []);
});

test('Views_NativeSight_EyeWhereModuleStands', () => {
  // Arrange
  const native = NAMES.flatMap((name) => RACKS[name].sight.options.filter(({ part, view }) => part && !view).map(({ part }) => ({ name, kind: part as SightName })));

  // Act
  const away = native.map(({ name, kind }) => Math.hypot(...VIEWS[name].sight.map((value, i) => value - MOUNTS[name].rail[i] - SIGHTS[kind].eye[i] - (i === 2 ? SIGHTS[kind].back : 0))));

  // Assert
  assert.equal(native.length, NAMES.length);
  assert.ok(away.every((distance) => distance < 0.002), `${away}`);
});

test('Fit_Suppressor_AnyWeapon_IsQuietAndLonger', () => {
  // Arrange
  const modules = createModules();

  // Act
  const fitted = NAMES.map((name) => {
    modules.fit(name, 'muzzle', 'suppressor');
    return modules.weapon(name);
  });

  // Assert
  assert.ok(fitted.every(({ quiet, muzzle }, i) => quiet && muzzle[2] < WEAPONS[NAMES[i]].muzzle[2]));
  assert.ok(NAMES.every((name) => `${name}-quiet` in SOUNDS));
});

test('Fit_PistolSight_RidesOnSlide', () => {
  // Arrange
  const modules = createModules();

  // Act
  const riders = (['pistol', 'mp9'] as const).map((name) => {
    modules.fit(name, 'sight', RACKS[name].sight.options[1].name);
    return modules.riders(name);
  });

  // Assert
  assert.deepEqual(riders, [['reflex'], []]);
});

test('Fit_LongMagazine_HoldsMoreAndReloadsSlower', () => {
  // Arrange
  const usual = WEAPONS.rifle.reload({ dry: false } as Parameters<Reload>[0]).duration;

  // Act
  const weapon = fitAll('long').weapon('rifle');

  // Assert
  assert.equal(weapon.capacity, 45);
  assert.equal(weapon.reload({ dry: false } as Parameters<Reload>[0]).duration, usual * 1.5);
});

test('Fit_Magazines_BiggerAlwaysCostsSpeed', () => {
  // Arrange
  const modules = createModules();
  const costs = (name: WeaponName, option: string) => {
    modules.fit(name, 'magazine', option);
    const { pace, aimTime, reload } = modules.factors(name);
    return [-pace, aimTime, reload];
  };

  // Act
  const free = NAMES.filter((name) => name !== 'shotgun').filter((name) => {
    const track = sameRounds(name).map((option) => costs(name, option.name));
    return track.slice(1).some((cost, i) => cost.some((value, axis) => value <= track[i][axis]));
  });

  // Assert
  assert.deepEqual(free, []);
});

test('Fit_SeveralModules_EffectsMultiply', () => {
  // Arrange
  const names = ['suppressor', 'angled', 'collimator', 'standard'];

  // Act
  const modules = fitAll(...names);

  // Assert
  assert.ok(Math.abs(modules.view('rifle').time - VIEWS.rifle.time * 1.15 * 0.78 * 0.8) < 1e-9);
  assert.deepEqual([modules.weapon('rifle').quiet, modules.view('rifle')!.reticle!.ring], [true, 0]);
});

test('Fit_AnotherSight_ReplacesOldAtOnce', () => {
  // Arrange
  const modules = createModules();

  // Act
  const [before, done, after] = [modules.parts('rifle'), modules.fit('rifle', 'sight', 'collimator'), modules.parts('rifle')];

  // Assert
  assert.deepEqual([before, done, after], [['irons', 'guard', 'hider', 'stock'], true, ['collimator', 'guard', 'hider', 'stock']]);
});

test('Fit_SameModule_ChangesNothing', () => {
  // Arrange
  const modules = createModules();

  // Act
  const done = modules.fit('rifle', 'sight', 'irons');

  // Assert
  assert.equal(done, false);
});

test('Reset_FittedWeapon_ReturnsStandardModules', () => {
  // Arrange
  const modules = fitAll('suppressor', 'long');

  // Act
  modules.reset('rifle');

  // Assert
  assert.deepEqual(modules.fitted('rifle'), createModules().fitted('rifle'));
});

test('Refit_SmallerMagazine_ReturnsExtraRoundsToReserve', () => {
  // Arrange
  const store = { loaded: 30, reserve: 60 };

  // Act
  const [smaller, bigger] = [20, 45].map((capacity) => refit(store, capacity));

  // Assert
  assert.deepEqual([smaller, bigger], [{ loaded: 20, reserve: 70 }, store]);
});

test('Modules_BarrelOfAnotherLength_ReachesAsServerCounts', () => {
  // Arrange
  const source = readFileSync(new URL('../../../server/src/weapons.rs', import.meta.url), 'utf8');
  const rules = Object.fromEntries([...source.matchAll(/Barrel::(\w+)( if own\.rays > 1)? => ([\d.]+),/g)].map(([, name, pellets, reach]) => [name.toLowerCase() + (pellets ? 'Pellets' : ''), Number(reach)]));
  const reachOf = (name: WeaponName, barrel: string) => (WEAPONS[name].pellets && rules[`${barrel}Pellets`]) || rules[barrel];
  const options = NAMES.flatMap((name) => RACKS[name].guard.options.map((option) => ({ name, option })));

  // Act
  const reaches = options.map(({ name, option: { weapon = {}, factors = {} } }) => ({ name, barrel: weapon.barrel ?? 'usual', reach: factors.reach ?? 1 }));

  // Assert
  assert.deepEqual(reaches.filter(({ name, barrel, reach }) => reachOf(name, barrel) !== reach), []);
  assert.equal(new Set(reaches.map(({ barrel }) => barrel)).size, 3);
});

test('Modules_LongAndShortBarrel_CarryMuzzleDeviceWithThem', () => {
  // Arrange
  const modules = createModules();
  const seen = () => ({ muzzle: modules.weapon('rifle').muzzle[2], moved: Object.values(modules.moved('rifle'))[0] ?? 0 });
  const usual = seen();

  // Act
  const [short, long] = ['compact', 'marksman'].map((barrel) => {
    modules.fit('rifle', 'guard', barrel);
    return seen();
  });

  // Assert
  assert.ok(long.muzzle < usual.muzzle && usual.muzzle < short.muzzle);
  for (const { muzzle, moved } of [short, long]) assert.ok(Math.abs(muzzle - usual.muzzle - moved) < 1e-9);
});

test('Title_ModulesOfAnotherGun_NamesWhatWasBuilt', () => {
  // Arrange
  const modules = createModules();
  const found = modules.title('rifle');

  // Act
  modules.fit('rifle', 'guard', 'silent');
  modules.fit('rifle', 'stock', 'pdw');

  // Assert
  assert.deepEqual([found, modules.title('rifle'), modules.weapon('rifle').quiet], ['M4A1', 'Honey Badger', true]);
  assert.deepEqual(modules.idle('rifle'), ['muzzle']);
});
