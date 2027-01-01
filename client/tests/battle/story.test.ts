import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createRound } from '../../src/battle/round.ts';
import { startStory } from '../../src/battle/story/index.ts';
import { createGame } from '../support/game.ts';
import { createWorld } from '../support/world.ts';
import type { RideSpot } from '../../src/engine/page/player/ride-mode.ts';
import type { FlightStart } from '../../src/engine/page/player/glide/flight.ts';
import type { Mark } from '../../src/net/map.ts';
import type { Phase, Round, ServerMessage } from '../../src/net/protocol.ts';
import type { ScreenName } from '../../src/battle/story/rules.ts';

type StoryParts = Parameters<typeof startStory>[1];

/** что бой просил у игры и сервера */
interface StoryLog {
  votes: boolean[];
  rides: (() => RideSpot | null)[];
  glides: FlightStart[];
  salutes: number;
  again: number;
  finishes: number;
  resets: number;
  opened?: number;
  toggled?: number;
}

const OWN = 5;
const RIVAL = 7;

const createStand = ({ touch = false } = {}) => {
  const { document, clock } = createWorld({ touch, html: '<canvas id="c"></canvas><div id="top"></div><div id="ma"></div><button id="jump"></button>' });
  document.body.classList.add('play');
  const log: StoryLog = { votes: [], rides: [], glides: [], salutes: 0, again: 0, finishes: 0, resets: 0 };
  const game = createGame({
    jump: (x: number, y: number, done: () => void) => done(),
    ride(place: () => RideSpot | null) {
      log.rides.push(place);
      game.mode = 'plane';
    },
    glideFrom(place: FlightStart) {
      log.glides.push(place);
      game.mode = 'glide';
    },
    canOpenGlider: false,
    openGlider: () => game.canOpenGlider && Boolean(log.opened = (log.opened ?? 0) + 1),
    toggleGlider: () => (log.toggled = (log.toggled ?? 0) + 1),
    playSalute: () => log.salutes++,
    toggleMap() {},
  });
  const link = { ready: true, vote: (ready: boolean) => log.votes.push(ready), again: () => log.again++, finish: () => log.finishes++ };
  const marks: Mark[] = [{ id: RIVAL, x: 30, y: 0, mode: 'walk' }];
  const peers = { marks: () => marks, name: (id: number) => (id === RIVAL ? 'Боря' : 'Ты') };
  const round = createRound();
  const health = { state: { cause: '' }, reset: () => log.resets++ };
  const story = startStory(game, { round, net: { link: link as unknown as StoryParts['net']['link'], peers }, now: clock.now, weapon: { reset: () => log.resets++ }, health: health as unknown as StoryParts['health'] });
  const hear = (message: ServerMessage) => {
    round.receive(message);
    story.receive(message);
  };
  const receive = (message: ServerMessage) => {
    hear(message);
    clock.frame();
  };
  const describe = (phase: Phase, changes: Partial<Round> = {}): ServerMessage => ({
    type: 'round', phase, until: clock.now() + 40000, place: 'Сенная', camp: { x: 100, y: 200, radius: 20 },
    flight: { x: 0, y: 0, height: 300, vx: 50, vy: 0, since: clock.now(), until: clock.now() + 10000 },
    zone: { stage: 1, from: { x: 0, y: 0, radius: 600 }, to: { x: 0, y: 0, radius: 300 }, since: clock.now() + 9e4, until: clock.now() + 2e5, harm: 1 },
    fighters: 20, left: 20, waiting: 2, ...changes,
  });
  const enter = (phase: Phase, changes?: Partial<Round>) => receive(describe(phase, changes));
  receive({ type: 'welcome', id: OWN } as ServerMessage);
  return {
    document, clock, game, link, log, marks, receive, enter,
    /** Вкладка свёрнута: сообщения идут, кадров нет. */
    hearHidden: (phase: Phase, changes?: Partial<Round>) => hear(describe(phase, changes)),
    press(code: string) {
      const event = new KeyboardEvent('keydown', { code, bubbles: true, cancelable: true });
      document.body.dispatchEvent(event);
      clock.frame();
      return event.defaultPrevented;
    },
    fall(by: number) {
      receive({ type: 'died', id: OWN, by, weapon: 'rifle' });
      receive({ type: 'placed', id: OWN, place: 7, kills: 2 });
    },
    isOn: (screen: ScreenName | 'card') => document.body.classList.contains(`br-${screen}`),
  };
};

test('Fight_TabWasHiddenAllFlight_StillJumpsFromThePlane', () => {
  // Arrange
  const { clock, log, hearHidden } = createStand();
  const flight = { x: 0, y: 0, height: 300, vx: 50, vy: 0, since: clock.now() - 20000, until: clock.now() - 10000 };

  // Act
  hearHidden('flight', { flight });
  hearHidden('fight', { flight });

  // Assert
  assert.deepEqual(log.glides.map(({ x, y, height }) => ({ x: Math.round(x), y, height })), [{ x: 500, y: 0, height: 300 }]);
});

test('Gathering_Begins_BringsPlayerToCampWithFreshWeaponAndHealth', () => {
  // Arrange
  const { enter, game, log, isOn } = createStand();

  // Act
  enter('gathering');

  // Assert
  const [, x, y] = game.log.find(([name]) => name === 'tp') as [string, number, number];
  assert.ok(Math.hypot(x - 100, y - 200) <= 20);
  assert.equal(log.resets, 2);
  assert.ok(isOn('gathering'));
});

test('Enter_DuringGathering_VotesAndTakesVoteBack', () => {
  // Arrange
  const { enter, press, log } = createStand();
  enter('gathering');

  // Act
  for (const code of ['Enter', 'Enter']) press(code);

  // Assert
  assert.deepEqual(log.votes, [true, false]);
});

test('Space_InPlane_JumpsOnceFromWherePlaneIs', () => {
  // Arrange
  const { enter, press, log, clock } = createStand();
  enter('flight');
  clock.frame(2000);

  // Act
  const taken = ['Space', 'Space'].map(press);

  // Assert
  assert.deepEqual(taken, [true, true]);
  assert.equal(log.glides.length, 1);
  assert.ok(log.glides[0].x > 90 && log.glides[0].x < 110);
  assert.equal(log.glides[0].height, 300);
});

test('Flight_EndsWithoutJump_PlayerJumpsByItself', () => {
  // Arrange
  const { enter, log, clock } = createStand();
  enter('flight');

  // Act
  clock.frame(10001);

  // Assert
  assert.equal(log.glides.length, 1);
  assert.equal(log.glides[0].x, 500);
});

test('Fight_StartsWhilePlayerInPlane_PlayerJumps', () => {
  // Arrange
  const { enter, log } = createStand();
  enter('flight');

  // Act
  enter('fight');

  // Assert
  assert.equal(log.glides.length, 1);
});

test('Space_InAir_FoldsAndOpensParachuteAsOftenAsWanted', () => {
  // Arrange
  const { enter, press, log } = createStand();
  enter('flight');

  // Act
  const taken = ['Space', 'Space', 'Space'].map(press);

  // Assert
  assert.deepEqual(taken, [true, true, true]);
  assert.deepEqual([log.glides[0].isOpen, log.toggled], [false, 2]);
});

test('Space_InFight_OpensParachuteOnlyWhenFallingAndLetsJumpThrough', () => {
  // Arrange
  const { enter, press, game, log } = createStand();
  enter('fight');
  game.mode = 'roof';

  // Act
  const jumped = press('Space');
  game.canOpenGlider = true;
  const opened = press('Space');

  // Assert
  assert.deepEqual([jumped, opened, log.opened], [false, true, 1]);
});

test('Placed_OwnDefeat_FallsThenShowsCardThenWatchesKiller', () => {
  // Arrange
  const { enter, fall, clock, press, isOn, log } = createStand();
  enter('fight');

  // Act
  fall(RIVAL);
  const first = isOn('fall');
  clock.frame(3100);
  const second = isOn('defeat');
  press('Space');

  // Assert
  assert.deepEqual([first, second, isOn('watch')], [true, true, true]);
  assert.equal(log.rides.at(-1)!()!.x, 30);
});

test('Card_KilledByPlayer_NamesKillerAndWeapon', () => {
  // Arrange
  const { enter, fall, clock, document } = createStand();
  enter('fight');

  // Act
  fall(RIVAL);
  clock.frame(3100);

  // Assert
  assert.ok(document.querySelector('#bcard')!.textContent.includes('Боря'));
  assert.ok(document.querySelector('#bcard .rival svg'));
});

test('Watch_NobodyIsSeen_StillOffersToPlayAgain', () => {
  // Arrange
  const { enter, fall, clock, press, document, marks } = createStand();
  marks.length = 0;
  enter('fight');
  fall(0);
  clock.frame(3100);

  // Act
  press('Space');

  // Assert
  assert.equal(document.querySelector<HTMLElement>('#bwatch')!.hidden, false);
  assert.ok(document.querySelector('#bwatch button.main'));
});

test('Over_OwnVictory_ShowsVictoryAndSalute', () => {
  // Arrange
  const { enter, receive, isOn, log } = createStand();
  enter('fight');
  receive({ type: 'placed', id: OWN, place: 1, kills: 4 });

  // Act
  enter('over');

  // Assert
  assert.ok(isOn('victory'));
  assert.equal(log.salutes, 1);
});

test('Over_NobodyWon_ShowsCardWithKillsAndNoSalute', () => {
  // Arrange
  const { enter, receive, isOn, log, document } = createStand();
  enter('fight');
  receive({ type: 'died', id: RIVAL, by: OWN, weapon: 'rifle' });

  // Act
  enter('over');

  // Assert
  assert.ok(isOn('over') && isOn('card'));
  assert.equal(document.querySelector('#bcard .stat b')!.textContent, '1');
  assert.equal(log.salutes, 0);
});

for (const [name, phase, shown] of [['Gathering', 'gathering', false], ['Flight', 'flight', true], ['Fight', 'fight', true], ['Over', 'over', false]] as [string, Phase, boolean][])
  test(`Finish_${name}_${shown ? 'IsOffered' : 'IsHidden'}`, () => {
    // Arrange
    const { enter, document } = createStand();

    // Act
    enter(phase);

    // Assert
    assert.equal(!document.querySelector<HTMLElement>('#bfinish')!.hidden, shown);
  });

for (const [name, held, finishes] of [['ShortPress_DoesNothing', 300, 0], ['Held_AsksServerOnce', 900, 1]] as [string, number, number][])
  test(`Finish_${name}`, () => {
    // Arrange
    const { enter, document, log, clock } = createStand();
    enter('fight');
    const button = document.querySelector('#bfinish')!;

    // Act
    button.dispatchEvent(new Event('pointerdown'));
    clock.frame(held);
    button.dispatchEvent(new Event('pointerup'));
    clock.frame(2000);

    // Assert
    assert.equal(log.finishes, finishes);
  });

test('Again_AfterDefeat_AsksForNewBattleAndForgetsOldOne', () => {
  // Arrange
  const { enter, fall, clock, press, receive, isOn, log } = createStand();
  enter('fight');
  fall(0);
  clock.frame(3100);

  // Act
  press('Enter');
  receive({ type: 'welcome', id: OWN } as ServerMessage);
  enter('gathering');

  // Assert
  assert.equal(log.again, 1);
  assert.ok(isOn('gathering'));
  assert.equal(isOn('card'), false);
});

test('Connection_LostForLong_ShowsCardUntilItReturns', () => {
  // Arrange
  const { enter, clock, link, isOn } = createStand();
  enter('fight');

  // Act
  link.ready = false;
  clock.frames(2);
  const first = isOn('lost');
  clock.frame(26000);
  const second = isOn('offline');
  link.ready = true;
  clock.frame();

  // Assert
  assert.deepEqual([first, second, isOn('fight')], [true, true, true]);
});

test('Hint_InPlane_ShownOnlyUntilFirstJump', () => {
  // Arrange
  const { enter, press, document } = createStand();
  const isHinted = () => document.getElementById('bhint')!.textContent!.includes('прыгнуть');

  // Act
  enter('flight');
  const before = isHinted();
  press('Space');
  enter('gathering');
  enter('flight');

  // Assert
  assert.deepEqual([before, isHinted()], [true, false]);
});

test('Phone_PlaneAirAndFight_ShowsHeightAndButtonWithoutWords', () => {
  // Arrange
  const { enter, press, document, game, clock } = createStand({ touch: true });
  const words = () => document.getElementById('bhint')!.textContent!.replace(/[\d\s]/g, '');
  const isJumpLit = () => document.body.classList.contains('br-glide');

  // Act
  enter('flight');
  const inPlane = words();
  press('Space');
  const inAir = words();
  Object.assign(game, { mode: 'walk', canOpenGlider: true });
  enter('fight');
  clock.frame();
  const falling = [document.getElementById('bhint')!.hidden, isJumpLit()];
  game.canOpenGlider = false;
  clock.frame();

  // Assert
  assert.deepEqual([inPlane, inAir, falling, isJumpLit()], ['', 'м', [true, true], false]);
});

test('Welcome_BackToSameBattle_ContinuesFightWithoutReset', () => {
  // Arrange
  const stand = createStand();
  stand.enter('flight');
  stand.press('Space');
  stand.game.mode = 'walk';
  stand.enter('fight');
  const { resets } = stand.log;

  // Act
  stand.receive({ type: 'welcome', id: OWN, back: true } as ServerMessage);
  stand.enter('fight');

  // Assert
  assert.ok(stand.isOn('fight'));
  assert.deepEqual([stand.log.resets, stand.log.glides.length], [resets, 1]);
});

test('Refused_ByVersion_ReloadsOnceNewBuildIsOut', async () => {
  // Arrange
  const { clock, document, receive } = createStand();
  let [latest, reloads] = ['old', 0];
  document.documentElement.dataset.build = 'old';
  globalThis.fetch = (async () => ({ ok: true, json: async () => ({ build: latest }) })) as unknown as typeof fetch;
  globalThis.location = { reload: () => void reloads++ } as unknown as Location & string;
  const wait = async () => {
    clock.frame(5000);
    await new Promise((done) => setImmediate(done));
  };
  receive({ type: 'refused', reason: 'version' });

  // Act
  await wait();
  const early = reloads;
  latest = 'new';
  await wait();
  await wait();

  // Assert
  assert.deepEqual([early, reloads], [0, 1]);
});

const keptIn = (log: ReturnType<typeof createStand>['game']['log']) => log.filter(([name]) => name === 'keepPlaces').at(-1)![1];

const AHEAD = {
  flight: { x: -600, y: 10, height: 320, vx: 50, vy: 0, since: 1000, until: 25000 },
  zone: { stage: 0, from: { x: 5, y: 6, radius: 600 }, to: { x: 5, y: 6, radius: 600 }, since: 25000, until: 25000, harm: 0 },
};

test('Gathering_RouteIsKnown_PreparesFieldAndBothEndsOfFlight', () => {
  // Arrange
  const { enter, game } = createStand();

  // Act
  enter('gathering', AHEAD);

  // Assert
  assert.deepEqual(keptIn(game.log), [
    { x: 5, y: 6, height: 0 },
    { x: -600, y: 10, height: 320 },
    { x: 600, y: 10, height: 320 },
  ]);
});

test('Fight_Begins_KeepsOnlyField', () => {
  // Arrange
  const { enter, game } = createStand();
  enter('flight', AHEAD);

  // Act
  enter('fight', AHEAD);

  // Assert
  assert.deepEqual(keptIn(game.log), [{ x: 5, y: 6, height: 0 }]);
});

test('Over_RoundEnds_ReleasesPlaces', () => {
  // Arrange
  const { enter, game } = createStand();
  enter('fight', AHEAD);

  // Act
  enter('over', AHEAD);

  // Assert
  assert.deepEqual(keptIn(game.log), []);
});
