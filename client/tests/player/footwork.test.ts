import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createGame } from '../support/game.ts';
import { createWorld } from '../support/world.ts';

interface Lowered {
  lowered: number;
  stance: string;
}

type Walking = ReturnType<typeof enter>;

const { createFootwork } = await import('../../src/player/footwork.ts');

const STEP = 1 / 60;

/** Игрок в пустом поле: ноги спрашивают каждый кадр, как это делает ходьба движка. */
const enter = ({ speed = 0, battle = false, ...options } = {}) => {
  const { clock, document } = createWorld({ html: '<input id="field">' });
  const game = createGame(options);
  const footwork = createFootwork(game, { battle });
  const body = { velocityX: 0, velocityY: speed, sideInput: 0, air: false, onIce: false };
  let way = 0;
  const frames = (count: number) => {
    for (let i = 0; i < count; i++) {
      const carried = footwork.step(STEP, body);
      if (carried) [body.velocityX, body.velocityY] = carried;
      way += Math.hypot(body.velocityX, body.velocityY) * STEP;
      clock.frame();
    }
  };
  frames(1);
  return {
    game, footwork, body, frames, document,
    get way() { return way; },
    speed: () => Math.hypot(body.velocityX, body.velocityY),
    key: (code = 'KeyC', target = document.body, init = {}) => target.dispatchEvent(new KeyboardEvent('keydown', { code, bubbles: true, ...init })),
  };
};

test('Press_Standing_CrouchesAndSecondPressStandsUp', () => {
  // Arrange
  const player = enter();

  // Act
  player.key();
  player.frames(60);
  const crouched = [player.footwork.stance, player.footwork.pace, Math.round((player.game.player as unknown as Lowered).lowered * 100) / 100, (player.game.player as unknown as Lowered).stance];
  player.key();
  player.frames(60);

  // Assert
  assert.deepEqual(crouched, ['crouch', 0.55, 0.62, 'crouch']);
  assert.deepEqual([player.footwork.stance, player.footwork.pace, Math.abs(Math.round(player.footwork.lowered * 100))], ['stand', 1, 0]);
});

test('Press_Running_SlidesFasterThanRunAndEndsInCrouch', () => {
  // Arrange
  const player = enter({ speed: 11 });

  // Act
  player.key();
  player.frames(1);
  const [stance, speed] = [player.footwork.stance, player.speed()];
  player.frames(120);

  // Assert
  assert.equal(stance, 'slide');
  assert.ok(speed > 13 && speed < 14, `${speed}`);
  assert.equal(player.footwork.stance, 'crouch');
});

test('Run_HeavyWeapon_TiresAsFastAsLight', () => {
  // Arrange
  const tireWith = (load: number) => {
    const player = enter({ battle: true });
    for (let i = 0; i < 300; i++) {
      player.footwork.run(true, load);
      player.game.player.y += 7 * load * STEP;
      player.frames(1);
    }
    let seconds = 5;
    for (; player.footwork.run(true, load) && seconds < 30; seconds += STEP) {
      player.game.player.y += 7 * load * STEP;
      player.frames(1);
    }
    return seconds;
  };

  // Act
  const [light, heavy] = [1.04, 0.9].map(tireWith);

  // Assert
  assert.ok(light < 30 && Math.abs(light - heavy) < 0.1, `${light} и ${heavy}`);
});

test('Slide_RunStillHeld_EndsOnFeet', () => {
  // Arrange
  const player = enter({ speed: 11 });
  player.footwork.run(true);

  // Act
  player.key();
  player.frames(1);
  const mayRun = player.footwork.run(true);
  player.frames(120);

  // Assert
  assert.equal(mayRun, false);
  assert.equal(player.footwork.stance, 'stand');
  assert.equal(player.footwork.run(true), true);
});

test('Slide_RightAfterAnother_GivesNoNewPush', () => {
  // Arrange
  const player = enter({ speed: 11 });
  player.key();
  player.frames(30);
  player.key();
  player.body.velocityY = 11;
  player.frames(5);

  // Act
  player.key();
  player.frames(1);

  // Assert
  assert.equal(player.footwork.stance, 'slide');
  assert.ok(player.speed() <= 11);
});

test('Slide_OnIce_GoesFarther', () => {
  // Arrange
  const [street, ice] = [false, true].map((onIce) => {
    const player = enter({ speed: 11 });
    player.body.onIce = onIce;
    return player;
  });

  // Act
  for (const player of [street, ice]) {
    player.key();
    player.frames(300);
  }

  // Assert
  assert.equal(street.footwork.stance, 'crouch');
  assert.ok(ice.way > street.way + 1);
});

test('Slide_SideInput_TurnsWithoutLosingWay', () => {
  // Arrange
  const player = enter({ speed: 11 });
  player.body.sideInput = 1;

  // Act
  player.key();
  player.frames(30);

  // Assert
  assert.ok(player.body.velocityX > 2);
});

test('Press_InAir_SlidesAfterLanding', () => {
  // Arrange
  const player = enter({ speed: 11 });
  player.body.air = true;

  // Act
  player.key();
  player.frames(20);
  const flying = player.footwork.stance;
  player.body.air = false;
  player.frames(1);

  // Assert
  assert.deepEqual([flying, player.footwork.stance], ['stand', 'slide']);
});

test('Jump_FromEachStance_StandsUpButOnlyCrouchedStaysOnGround', () => {
  // Arrange
  const [standing, crouching, sliding] = [enter(), enter(), enter({ speed: 11 })];
  crouching.key();
  sliding.key();
  sliding.frames(1);

  // Act
  const jumped = [standing, crouching, sliding].map(({ footwork }) => footwork.jump());

  // Assert
  assert.deepEqual(jumped, [true, false, true]);
  assert.deepEqual([standing, crouching, sliding].map(({ footwork }) => footwork.stance), ['stand', 'stand', 'stand']);
});

test('Run_PressedWhileCrouching_StandsUp', () => {
  // Arrange
  const player = enter();
  player.key();

  // Act
  const running = player.footwork.run(true);

  // Assert
  assert.deepEqual([running, player.footwork.stance], [true, 'stand']);
});

for (const [name, spoil] of [
  ['CarEntered', ({ game }: Walking) => (game.mode = 'car')],
  ['Died', ({ document }: Walking) => document.body.classList.add('dead')],
  ['FellIntoWater', ({ game }: Walking) => (game.player.swim = 1)],
] as const)
  test(`Frame_${name}_StandsUp`, () => {
    // Arrange
    const player = enter();
    player.key();

    // Act
    spoil(player);
    player.frames(1);
    player.key();

    // Assert
    assert.equal(player.footwork.stance, 'stand');
  });

test('Key_TypedInSearchOrHeldDown_IsIgnored', () => {
  // Arrange
  const player = enter();

  // Act
  player.key('KeyC', player.document.querySelector('#field') as HTMLElement);
  player.key('KeyC', undefined, { repeat: true });
  player.key('KeyC', undefined, { metaKey: true });

  // Assert
  assert.equal(player.footwork.stance, 'stand');
});

for (const speed of [7, 8.5])
  test(`Slide_BattleRunAt${speed}_StartsFasterButIsNotQuickerOverall`, () => {
    // Arrange
    const player = enter({ speed, battle: true });
    player.key();
    player.frames(1);
    const [started, from] = [player.speed(), player.way];

    // Act
    let frames = 0;
    for (; player.footwork.stance === 'slide'; frames++) player.frames(1);

    // Assert
    const average = (player.way - from) / (frames * STEP);
    assert.ok(started > speed + 2, `${started}`);
    assert.ok(frames * STEP > 0.6 && average < speed * 1.05, `${average} ${frames}`);
  });

for (const [battle, wider] of [[true, true], [false, false]] as const)
  test(`View_RunningInBattle${battle}_WidensView${wider}`, () => {
    // Arrange
    const player = enter({ speed: 8.5, battle });
    const camera = { fov: 60 };
    player.frames(60);

    // Act
    player.footwork.view([0, 0, 0], camera);

    // Assert
    assert.equal(camera.fov > 64, wider);
  });

test('Run_ForLong_StopsUntilRested', () => {
  // Arrange
  const player = enter({ battle: true });
  const run = (count: number) => {
    let allowed = true;
    for (let i = 0; i < count; i++) {
      allowed = player.footwork.run(true);
      if (allowed) player.game.player.y += 7 / 60;
      player.frames(1);
    }
    return allowed;
  };

  // Act
  const answers = [run(600), run(300)];
  for (let i = 0; i < 240; i++) {
    player.footwork.run(false);
    player.frames(1);
  }
  answers.push(run(1));

  // Assert
  assert.deepEqual(answers, [true, false, true]);
});

test('Run_AgainstWall_SpendsNoStrength', () => {
  // Arrange
  const player = enter({ battle: true });

  // Act
  let allowed;
  for (let i = 0; i < 1200; i++) {
    allowed = player.footwork.run(true);
    player.frames(1);
  }

  // Assert
  assert.equal(allowed, true);
});

const createRideDouble = () => {
  const log: string[] = [];
  return { log, ride: { go: () => [0, 12], lean: 0, leave: () => log.push('leave') } };
};

test('Mount_Riding_ScooterGivesSpeedAndRaisesEyes', () => {
  // Arrange
  const player = enter({ battle: true });

  // Act
  const mounted = player.footwork.mount(createRideDouble().ride);
  player.frames(60);

  // Assert
  assert.deepEqual([mounted, player.footwork.stance, player.speed(), player.footwork.run(true), player.footwork.jump()], [true, 'ride', 12, false, true]);
  assert.ok(Math.abs(player.footwork.lowered + 0.15) < 0.01);
});

test('Press_Riding_AsksToLeave', () => {
  // Arrange
  const player = enter({ battle: true });
  const { ride, log } = createRideDouble();
  player.footwork.mount(ride);

  // Act
  player.key();

  // Assert
  assert.deepEqual([log, player.footwork.stance], [['leave'], 'ride']);
});

for (const [name, change] of Object.entries({
  Swims: ({ game }: Walking) => Object.assign(game.player, { swim: 1 }),
  SitsInCar: ({ game }: Walking) => Object.assign(game, { mode: 'car' }),
  Dies: ({ document }: Walking) => document.body.classList.add('dead'),
})) {
  test(`Frame_Rider${name}_LosesScooter`, () => {
    // Arrange
    const player = enter({ battle: true });
    player.footwork.mount(createRideDouble().ride);

    // Act
    change(player);
    player.frames(2);

    // Assert
    assert.equal(player.footwork.stance, 'stand');
  });
}

test('Frame_MenuOpened_KeepsRiding', () => {
  // Arrange
  const player = enter({ battle: true });
  player.footwork.mount(createRideDouble().ride);

  // Act
  player.document.body.classList.add('menu');
  player.frames(2);

  // Assert
  assert.equal(player.footwork.stance, 'ride');
});
