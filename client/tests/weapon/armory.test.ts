import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import { VIEWS } from '../../src/weapon/aim.ts';
import { WEAPONS } from '../../src/weapon/catalog.ts';
import { SOUNDS } from '../../src/weapon/gun-sound/table.ts';
import { placeParts } from '../../src/weapon/parts.ts';
import { createTrigger, pull, step, take } from '../../src/weapon/trigger.ts';
import { barrelOf } from '../../src/net/guns.ts';
import { createModules } from '../../src/weapon/modules.ts';
import { RACKS } from '../../src/weapon/modules/catalog.ts';
import { startRig } from '../support/weapon-rig.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { Reload } from '../../src/weapon/reload/plan.ts';
import type { MeshCall } from '../support/weapon-rig.ts';

const root = new URL('../../', import.meta.url);
const REST = [0, 0, 0];
const FRAME = 1 / 60;

const serverRules = () => {
  const source = readFileSync(new URL('../server/src/weapons.rs', root), 'utf8');
  const blocks = [...source.matchAll(/const (\w+): Rules = Rules \{(.*?)\n\};/gs)];
  const rules: Record<string, object> = {};
  for (const [, name, body] of blocks) {
    const base = body.match(/\.\.(\w+)/)?.[1].toLowerCase();
    const number = (field: string) => body.match(new RegExp(`${field}: ([\\d.]+)`))?.[1];
    const falloff = body.match(/falloff: \(([\d.]+), ([\d.]+), ([\d.]+)\)/);
    const own = { interval: number('interval'), rays: number('rays'), range: number('range'), damage: number('damage') };
    const known = Object.fromEntries(Object.entries(own).filter(([, value]) => value !== undefined).map(([field, value]) => [field, Number(value)]));
    rules[name.toLowerCase()] = { ...rules[base!], ...known, falloff: falloff!.slice(1).map(Number) };
  }
  return rules;
};

const shootOnce = (name: WeaponName, loaded: number) => {
  const weapon = WEAPONS[name];
  const [state, store] = [createTrigger(), { loaded, reserve: 0 }];
  take(state, name, weapon, store);
  state.cooldown = 0;
  pull(state, weapon, store);
  return Array.from({ length: 90 }, () => step(state, weapon, store, FRAME, true)).flat().map(({ type, step: sound, stage }) => [type, sound ?? stage].filter(Boolean).join(' '));
};

test('Catalog_EveryWeapon_MatchesServerRules', () => {
  // Arrange
  const expected = serverRules();

  // Act
  const rebuilt = (Object.keys(WEAPONS) as WeaponName[]).flatMap((name) => RACKS[name].magazine.options.filter(({ weapon }) => weapon?.caliber).map((option) => ({ name, option })));
  const built = Object.fromEntries(rebuilt.map(({ name, option }) => {
    const modules = createModules();
    modules.fit(name, 'magazine', option.name);
    return [`${name}_${option.weapon!.caliber}`, modules.weapon(name)];
  }));
  const actual = Object.fromEntries(Object.entries({ ...WEAPONS, ...built }).map(([name, { interval, pellets = 1, range = 350, damage, falloff }]) =>
    [name, { interval: Math.round(interval * 1000), rays: pellets, range, damage, falloff }]));

  // Assert
  assert.deepEqual(actual, expected);
});

for (const [name, weapon] of Object.entries(WEAPONS))
  test(`Sounds_${name}_CoverShotRaiseCaseAndWholeReload`, () => {
    // Arrange
    const plan = weapon.reload({ dry: true, count: weapon.capacity });

    // Act
    const needed = ['shot', 'raise', 'casing', ...(weapon.cycle ? ['pump'] : []), ...plan.steps.map(({ sound }) => sound).filter(Boolean)];

    // Assert
    const missing = needed.filter((sound) => !SOUNDS[`${name}-${sound}`]?.files.every((file) => existsSync(new URL(`sounds/${file}.m4a`, root))));
    assert.deepEqual(missing, []);
  });

for (const name of Object.keys(WEAPONS))
  test(`OtherPlayers_${name}_SeeItsBarrel`, () => {
    // Arrange
    const weapon = name;

    // Act
    const length = barrelOf(weapon);

    // Assert
    assert.ok(length > 0);
  });

for (const name of ['mp9', 'apc9', 'scar', 'aa12', 'mrad', 'barrett', 'ak12', 'akm', 'vityaz', 'pp2000', 'saiga', 'svch'] as const)
  test(`Reload_${name}_HandBringsMagazineToItsPlaceAndReturns`, () => {
    // Arrange
    const { reload, grab } = WEAPONS[name];
    const plan = reload({ dry: true } as Parameters<Reload>[0]);
    const seated = plan.steps.find(({ sound }) => sound === 'magazineIn')!.at;

    // Act
    const [fitting, end] = [seated * 1.03, plan.duration].map((time) => plan.pose(time));

    // Assert
    assert.ok(fitting.hand.shift.every((value: number, i: number) => Math.abs(value - grab[i]) < 0.004), `${fitting.hand.shift} != ${grab}`);
    assert.deepEqual([end.hand.shift, end.magazine], [REST, 'fitted']);
  });

test('Shoot_BoltAction_CyclesBoltAndOnlyThenThrowsCase', () => {
  // Arrange
  const name = 'mrad';

  // Act
  const events = shootOnce(name, 3);

  // Assert
  assert.deepEqual(events, ['shot', 'sound pump', 'pump pull', 'eject', 'pump push']);
});

test('Shoot_BoltActionLastRound_LeavesBoltForReload', () => {
  // Arrange
  const name = 'mrad';

  // Act
  const events = shootOnce(name, 1);

  // Assert
  assert.deepEqual(events, ['shot']);
});

test('Reload_EmptyBoltAction_EndsWithBolt', () => {
  // Arrange
  const { reload } = WEAPONS.mrad;

  // Act
  const [dry, tactical] = [true, false].map((empty) => reload({ dry: empty } as Parameters<Reload>[0]).steps.map(({ sound }) => sound).filter(Boolean));

  // Assert
  assert.deepEqual([dry, tactical], [['magazineOut', 'magazineIn', 'pump'], ['magazineOut', 'magazineIn']]);
});

test('PlaceParts_BoltHalfway_RightHandHoldsHandleAndPulls', () => {
  // Arrange
  const weapon = WEAPONS.mrad;
  const stance = { slide: 0, hand: REST, handTurn: REST };
  const at = (part: number) => placeParts(weapon, { pumped: part * weapon.cycle!.time } as Parameters<typeof placeParts>[1], stance, 'fitted').gun;

  // Act
  const [before, pulled, after] = [0, 0.47, 1].map(at);

  // Assert
  assert.deepEqual([before.right!.shift, after.right!.shift], [REST, REST]);
  assert.ok(Math.abs(pulled.slide!.shift![2] - weapon.slideTravel) < 1e-9);
  assert.ok(Math.abs(pulled.right!.shift![2] - weapon.bolt!.reach[2] - weapon.slideTravel) < 1e-9);
});

const scoped = (name: string) => startRig({ outfit: { slots: [name, null], ammo: { [name]: { loaded: 5, reserve: 5 } } } });

test('Aim_SniperRifle_OpensSeeThroughEyepiece', async () => {
  // Arrange
  const rig = await scoped('mrad');
  rig.arm('mrad');
  rig.weapon.modules.fit('mrad', 'sight', 'scope');
  const lensOf = (draws: MeshCall[]) => draws.find(({ layer }) => layer === 'lens');

  // Act
  const hip = lensOf(rig.drawFrame());
  rig.press(2);
  rig.seconds(1);
  const aimed = lensOf(rig.drawFrame())!;

  // Assert
  assert.equal(hip, undefined);
  assert.deepEqual([aimed.blend, aimed.depth, aimed.vertices[0][1][2]], [null, false, 1]);
  assert.equal(rig.weapon.lookSpeed(), 1 - VIEWS.mrad.zoom);
});

test('Aim_RedDot_HasNoEyepiece', async () => {
  // Arrange
  const rig = await scoped('mp9');
  rig.arm('mp9');
  rig.weapon.modules.fit('mp9', 'sight', 'collimator');

  // Act
  rig.press(2);
  rig.seconds(1);
  const layers = rig.drawFrame().map(({ layer }) => layer);

  // Assert
  assert.ok(layers.includes('reticle') && !layers.includes('lens'));
});
