import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { beforeEach, test } from 'node:test';

import { SOUNDS } from '../../src/weapon/gun-sound/table.ts';
import { matchesGolden } from '../support/golden.ts';
import { loadGunSound } from '../support/subjects/gun-sound.ts';
import { createAudio } from '../support/weapon-audio.ts';
import { createWorld } from '../support/world.ts';
import type { GunSound } from '../../src/weapon/gun-sound.ts';

let createGunSound: typeof import('../../src/weapon/gun-sound.ts').createGunSound;

beforeEach(async () => {
  createWorld();
  ({ createGunSound } = await loadGunSound());
});

const EVENTS: Parameters<GunSound['play']>[] = [
  ...['pistol', 'rifle'].flatMap((weapon) => ['shot', 'magazineOut', 'magazineIn', 'bolt', 'raise', 'casing'].map((step): [string, string] => [step, weapon])),
  ...['shot', 'shell', 'pump', 'raise', 'casing'].map((step): [string, string] => [step, 'shotgun']),
  ['dry', undefined],
  ['pickup', undefined],
];

const open = async (options?: Parameters<typeof createAudio>[0], folder?: string) => {
  const audio = createAudio(options);
  const sound = createGunSound(audio.context, { shots: audio.output, hands: audio.output }, folder);
  await sound.ready;
  await new Promise(setImmediate);
  return { ...audio, sound };
};
const playMany = (sound: GunSound, times: number, ...event: Parameters<GunSound['play']>) => {
  for (let i = 0; i < times; i++) sound.play(...event);
};

test('Create_DefaultFolder_LoadsEveryExistingFileOnce', async () => {
  // Arrange
  const root = new URL('../../', import.meta.url);

  // Act
  const { requested } = await open();

  // Assert
  assert.equal(new Set(requested).size, requested.length);
  assert.ok(requested.every((url) => url.startsWith('sounds/') && existsSync(new URL(url, root))));
});

test('Create_CustomFolder_LoadsFromIt', async () => {
  // Arrange
  const folder = 'other/';

  // Act
  const { requested } = await open({}, folder);

  // Assert
  assert.ok(requested.length > 0 && requested.every((url) => url.startsWith('other/')));
});

test('Play_EveryGameEvent_UsesSameFilesLevelAndRate', async (t) => {
  // Arrange
  const { sound, played } = await open();
  const describe = ([step, weapon]: Parameters<GunSound['play']>) => {
    played.length = 0;
    playMany(sound, 60, step, weapon);
    const files = [...new Set(played.map(({ file }) => file))].sort();
    const middle = t.mock.method(Math, 'random', () => 0.5);
    sound.play(step, weapon);
    middle.mock.restore();
    const { level, rate } = played.at(-1)!;
    return { step, weapon, files, level, rate };
  };

  // Act
  const table = EVENTS.map(describe);

  // Assert
  matchesGolden('weapon/gun-sound-table', table);
});

test('Play_Sound_GoesThroughGainToOutputAtOnce', async () => {
  // Arrange
  const { sound, played } = await open();

  // Act
  sound.play('shot', 'rifle');

  // Assert
  assert.deepEqual([played.length, played[0].heard, played[0].when, played[0].level], [1, true, 0, 0.85]);
});

for (const [kind, args] of [['NoPan', []], ['ZeroPan', [1, 0]]] as const)
  test(`Play_${kind}_SkipsPanner`, async () => {
    // Arrange
    const { sound, played } = await open();

    // Act
    sound.play('shot', 'pistol', ...args);

    // Assert
    assert.deepEqual([played[0].pan, played[0].heard], [null, true]);
  });

for (const [side, pan] of [['Left', -0.6], ['Right', 0.8]] as const)
  test(`Play_Pan${side}_GoesThroughPannerToOutput`, async () => {
    // Arrange
    const { sound, played } = await open();

    // Act
    sound.play('shot', 'pistol', 0.5, pan);

    // Assert
    assert.deepEqual([played[0].pan, played[0].heard, played[0].level], [pan, true, 0.45]);
  });

test('Play_Loudness_ScalesLevel', async () => {
  // Arrange
  const { sound, played } = await open();

  // Act
  sound.play('casing', 'pistol', 0.5);

  // Assert
  assert.equal(played[0].level, 0.15);
});

test('Play_Repeatedly_VariesPitchWithinThreePercent', async () => {
  // Arrange
  const { sound, played } = await open();

  // Act
  playMany(sound, 300, 'shot', 'pistol');

  // Assert
  const rates = played.map(({ rate }) => rate);
  assert.ok(Math.min(...rates) >= 0.97 && Math.max(...rates) <= 1.03);
  assert.ok(Math.min(...rates) < 0.975 && Math.max(...rates) > 1.025);
});

test('Play_SeveralTakes_NeverRepeatsSameOneInARow', async () => {
  // Arrange
  const { sound, played } = await open();

  // Act
  playMany(sound, 200, 'shot', 'shotgun');

  // Assert
  assert.ok(played.every(({ file }, i) => i === 0 || file !== played[i - 1].file));
  assert.equal(new Set(played.map(({ file }) => file)).size, 3);
});

test('Play_SingleTake_RepeatsIt', async () => {
  // Arrange
  const { sound, played } = await open();

  // Act
  playMany(sound, 2, 'pump', 'shotgun');

  // Assert
  assert.deepEqual(played.map(({ file }) => file), ['shotgun-pump', 'shotgun-pump']);
});

test('Play_LeadingSilence_StartsJustBeforeFirstLoudSample', async () => {
  // Arrange
  const { sound, played } = await open({ samples: () => [0, 0.02, -0.019, 0, 0, -0.5, 0.5] });

  // Act
  sound.play('dry');

  // Assert
  assert.ok(Math.abs(played[0].offset - 0.004) < 1e-9);
});

for (const [kind, samples] of [['LoudFromStart', [1, 1]], ['AllSilent', [0, 0]]] as const)
  test(`Play_${kind}_StartsAtZero`, async () => {
    // Arrange
    const { sound, played } = await open({ samples: () => samples });

    // Act
    sound.play('dry');

    // Assert
    assert.equal(played[0].offset, 0);
  });

test('Play_BeforeLoaded_IsSilent', () => {
  // Arrange
  const audio = createAudio();
  const sound = createGunSound(audio.context, { shots: audio.output, hands: audio.output });

  // Act
  sound.play('shot', 'pistol');

  // Assert
  assert.equal(audio.played.length, 0);
});

test('Play_MissingFile_WarnsAndKeepsOtherSounds', async (t) => {
  // Arrange
  const warn = t.mock.method(console, 'warn', () => {});
  const { sound, played } = await open({ missing: ['shotgun-pump'] });

  // Act
  sound.play('pump', 'shotgun');
  sound.play('shot', 'rifle');

  // Assert
  assert.equal(warn.mock.callCount(), 1);
  assert.equal(played.length, 1);
  assert.ok(played[0].file.startsWith('rifle-shot'));
});

test('Play_ShotAndReload_GoToSeparateOutputs', async () => {
  // Arrange
  const audio = createAudio();
  const hands = { target: null };
  const sound = createGunSound(audio.context, { shots: audio.output, hands: hands as unknown as AudioNode });
  await sound.ready;

  // Act
  sound.play('shot', 'rifle');
  sound.play('bolt', 'rifle');

  // Assert
  assert.deepEqual(audio.played.map(({ heard }) => heard), [true, false]);
});

test('Play_ReloadOfAnyWeapon_IsNotSlowedDownToDullThud', () => {
  // Arrange
  const reload = /-(magazineOut|magazineIn|bolt)$/;

  // Act
  const slowed = Object.entries(SOUNDS).filter(([name, { rate = 1 }]) => reload.test(name) && rate < 0.88);

  // Assert
  assert.deepEqual(slowed, []);
});
