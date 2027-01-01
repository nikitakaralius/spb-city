import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';

import { createCar, FRAME, pedals } from '../support/car-driver.ts';
import { createGame } from '../support/game.ts';
import type { GameDouble } from '../support/game.ts';
import { matchesGolden } from '../support/golden.ts';
import { startCar } from '../support/subjects/car.ts';
import { createWorld } from '../support/world.ts';
import type { CarState } from '../../src/engine/page/player/car-drive/state.ts';
import type { PlayerCar } from '../../src/engine/page/player/car-drive.ts';
import type { Player } from '../../src/engine/page/player/placement.ts';
import type { Car } from '../../src/car/index.ts';
import type { LogEntry } from '../support/game.ts';
import type { SkidKit } from '../../src/car/skid-marks.ts';

interface Asked {
  from: number[];
  heading: number[];
  limit: number;
}

interface Point {
  x: number;
  y: number;
  z: number;
}

interface MarksGeometry {
  attributes: Record<'position' | 'aT', { array: Float32Array; needsUpdate: boolean }>;
  index: number[];
}

const { abs, hypot } = Math;
const CAP = 50;

let game: GameDouble;
let people: ReturnType<typeof createCrowd>;
let api: Car;
let car: CarState;
let engine: ReturnType<typeof createEngine>;
let crashSteps: number;
let soundsMade: unknown[][];
let geometry: MarksGeometry | null;
let shown: { transparent: boolean; depthWrite: boolean }[];

const createKit = () => ({
  add: (marks: unknown, vertex: string, fragment: string, uniforms: object, defines: object, options: (typeof shown)[number]) => {
    if (marks === geometry) shown.push(options);
    return { userData: {} };
  },
  Geometry: class {
    declare index: unknown;

    attributes: Record<string, unknown> = {};

    setAttribute(name: string, attribute: unknown) {
      this.attributes[name] = attribute;
      if (name === 'aT') geometry = this as unknown as MarksGeometry;
    }

    setIndex(index: unknown) {
      this.index = index;
    }
  },
  Attribute: class {
    constructor(array: Float32Array, size: number) {
      Object.assign(this, { array, size });
    }
  },
});

const createEngine = () => {
  const log: LogEntry[] = [];
  const record = (name: string) => (...args: unknown[]) => void log.push([name, ...args]);
  return { log, ...Object.fromEntries(['start', 'stop', 'shift', 'handbrake', 'update', 'mute'].map((name) => [name, record(name)])) };
};

const createCrowd = (...targets: unknown[]) => ({
  asked: [] as Asked[],
  hits: [] as { target: unknown; direction: number[]; force: number }[],
  trace(from: number[], heading: number[], limit: number) {
    this.asked.push({ from, heading, limit });
    return targets.length ? { target: targets[(this.asked.length - 1) % targets.length], distance: 1 } : null;
  },
  hit(target: unknown, direction: number[], force: number) {
    this.hits.push({ target, direction, force });
  },
});

const ride = (seconds: number, input?: object, visit = () => {}) => {
  for (let i = 0; i < Math.round(seconds / FRAME); i++) {
    api.drive(car, FRAME, pedals({ cap: CAP, ...input }));
    visit();
  }
};
const show = (kit = createKit(), on = true) => api.frame(kit as unknown as SkidKit, { on, carState: car, parkedCar: null } as unknown as PlayerCar);
const hear = ({ on = true, dt = FRAME, honk = false, ac = { destination: 'speakers' }, out = null, allowed = true }: { on?: boolean; dt?: number; honk?: boolean; ac?: object | null; out?: unknown; allowed?: boolean } = {}) => api.sound({ on, carState: car }, dt, honk, { audioContext: ac, out, on: allowed } as unknown as Parameters<Car['sound']>[3]);
const heard = (name: string) => engine.log.filter(([called]) => called === name);
const smoke = () => game.log.filter(([name]) => name === 'DB.emit');
const marksDrawn = () => geometry!.attributes.position.array.reduce((count: number, _, i: number, places) => count + (i % 12 === 0 && places.subarray(i, i + 12).some(Boolean) ? 1 : 0), 0);
const press = (options = {}, target: EventTarget = window) => target.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyL', bubbles: true, ...options }));
const lookFromBehind = (place: object, player = { yaw: 0, pitch: 0 }) => {
  api.nextView();
  for (let i = 0; i < 200; i++) api.camera(car, place as Point, player as Player);
};

const restart = async () => {
  const createCarSound = (...args: unknown[]) => {
    soundsMade.push(args);
    return engine;
  };
  api = await startCar(game, { people, crash: { step: () => crashSteps++ }, createCarSound });
};

beforeEach(async () => {
  createWorld();
  game = createGame({ mode: 'car' });
  people = createCrowd();
  car = createCar();
  engine = createEngine();
  crashSteps = 0;
  soundsMade = [];
  geometry = null;
  shown = [];
  await restart();
});

test('Drive_Turning_ReturnsHeadingChange', () => {
  // Arrange
  ride(3, { throttle: 1 });
  ride(0.5, { throttle: 1, steering: 1 });
  const before = car.a;

  // Act
  const turned = api.drive(car, FRAME, pedals({ cap: CAP, steering: 1 }));

  // Assert
  assert.ok(turned > 0 && turned === car.a - before);
});

test('Drive_AnyCar_RemembersItForOtherModules', () => {
  // Arrange
  const before = api.car;

  // Act
  ride(FRAME, {});

  // Assert
  assert.equal(before, null);
  assert.equal(api.car, car);
});

for (const cap of [9, 14, 30])
  test(`Drive_FullThrottleWithCap${cap}_DoesNotGoFasterThanCap`, () => {
    // Arrange
    const speeds: number[] = [];

    // Act
    ride(20, { throttle: 1, cap }, () => speeds.push(car.speed));

    // Assert
    const fastest = Math.max(...speeds);
    assert.ok(fastest <= cap * 1.02 && fastest > cap - 1.5, String(fastest));
  });

test('Drive_MuchFasterThanCap_BrakesByItself', () => {
  // Arrange
  car.speed = 20;
  const lights: unknown[] = [];

  // Act
  ride(1, { cap: 14 }, () => lights.push(car.isBraking));

  // Assert
  assert.equal(lights[0], 1);
  assert.ok(car.speed < 16);
});

test('Drive_SlightlyFasterThanCap_OnlyCoasts', () => {
  // Arrange
  car.speed = 14.4;

  // Act
  ride(FRAME, { cap: 14, throttle: 1 });

  // Assert
  assert.equal(car.isBraking, 0);
  assert.equal(car.throttle, 0);
});

test('Drive_FasterThanCapWithFullBrake_KeepsDriversBrake', () => {
  // Arrange
  const other = createCar({ speed: 20 });
  car.speed = 20;
  ride(1, { cap: 14, brake: 1 });
  const braked = car.speed;
  car = other;

  // Act
  ride(1, { cap: 14 });

  // Assert
  assert.ok(braked < car.speed - 1);
});

test('Drive_CarPlacedAnew_ForgetsPreviousRide', () => {
  // Arrange
  ride(5, { throttle: 1 });
  ride(1, { steering: 1, handbrake: true });
  car = createCar({ placement: 1 });

  // Act
  ride(FRAME, {});

  // Assert
  assert.deepEqual([api.state.slipRear, api.state.slipFront, api.state.spin, api.state.events.length], [0, 0, 0, 0]);
});

test('Drive_CarOnlyRotating_KeepsPreviousRide', () => {
  // Arrange
  ride(5, { throttle: 1 });
  car = createCar({ w: 0.5 });

  // Act
  ride(FRAME, {});

  // Assert
  assert.ok(api.state.events.length > 0);
});

test('Drive_HandbrakeHeld_SoundsOnce', () => {
  // Arrange
  hear();

  // Act
  ride(0.5, { handbrake: true });

  // Assert
  assert.equal(heard('handbrake').length, 1);
});

test('Drive_HandbrakePulledAgain_SoundsAgain', () => {
  // Arrange
  hear();
  ride(0.2, { handbrake: true });
  ride(0.2, {});

  // Act
  ride(0.2, { handbrake: true });

  // Assert
  assert.equal(heard('handbrake').length, 2);
});

test('Drive_PersonAhead_IsThrownForwardAndUp', async () => {
  // Arrange
  const person = {};
  people = createCrowd(person);
  await restart();
  Object.assign(car, { speed: 10, a: Math.PI / 2 });

  // Act
  ride(FRAME, {});

  // Assert
  const [{ target, direction, force }] = people.hits;
  assert.equal(target, person);
  assert.ok(abs(direction[0] - 1) < 1e-6 && direction[1] === 0.25 && abs(direction[2]) < 1e-6);
  assert.ok(force > 1.9 && force <= 2);
});

test('Drive_PersonAhead_SlowsCarAndSoundsHit', async () => {
  // Arrange
  people = createCrowd({});
  await restart();
  car.speed = 10;

  // Act
  ride(FRAME, {});

  // Assert
  assert.ok(car.speed < 10 * 0.96 ** 3 && car.speed > 8.5);
  assert.deepEqual(game.log.filter(([name]) => name === 'SN.hit'), Array(3).fill(['SN.hit', 'melon', 0.8]));
});

test('Drive_Fast_LooksForPeopleAcrossWholeBumper', () => {
  // Arrange
  Object.assign(car, { x: 5, y: 7, g: 2, speed: 10 });

  // Act
  ride(FRAME, {});

  // Assert
  assert.deepEqual(people.asked.map(({ from }) => Number((from[0] - 5).toFixed(6))), [-0.7, 0, 0.7]);
  assert.ok(people.asked.every(({ from, heading, limit }) => from[1] === 2.7 && abs(from[2] + 7) < 1e-9 && heading[2] === -1 && abs(limit - 2.1 - car.speed * FRAME) < 1e-9));
});

test('Drive_DriftingCar_LooksAlongItsMovement', () => {
  // Arrange
  Object.assign(car, { speed: 6, sideSpeed: 6 });

  // Act
  ride(FRAME, {});

  // Assert
  const [{ heading }] = people.asked;
  assert.ok(heading[0] > 0.6 && heading[2] < -0.6);
});

test('Drive_SlowerThanFour_DoesNotTouchPeople', () => {
  // Arrange
  car.speed = 3.9;

  // Act
  ride(FRAME, {});

  // Assert
  assert.equal(people.asked.length, 0);
});

test('Drive_PersonAlreadyLying_IsNotHitAgain', async () => {
  // Arrange
  people = createCrowd({ body: {} });
  await restart();
  car.speed = 10;

  // Act
  ride(FRAME, {});

  // Assert
  assert.equal(people.hits.length, 0);
});

for (const [speed, expected] of [[4.5, 1.5], [40, 4]] as const)
  test(`Drive_PersonHitAt${speed}_ForceIs${expected}`, async () => {
    // Arrange
    people = createCrowd({}, { body: {} }, { body: {} });
    await restart();
    car.speed = speed;

    // Act
    ride(FRAME, {});

    // Assert
    assert.equal(people.hits[0].force, expected);
  });

test('Drive_PeopleNotReady_KeepsDriving', async () => {
  // Arrange
  people = undefined as unknown as typeof people;
  await restart();
  car.speed = 10;

  // Act
  ride(1, { throttle: 1 });

  // Assert
  assert.ok(car.speed > 10);
});

const move = () => {
  const [s, c] = [Math.sin(car.a), Math.cos(car.a)];
  car.x += (car.speed * s + car.sideSpeed * c) * FRAME;
  car.y += (car.speed * c - car.sideSpeed * s) * FRAME;
};
const drift = () => {
  ride(4, { throttle: 1 }, move);
  ride(1, { steering: 1, handbrake: true }, move);
};

test('Drive_Drift_LeavesSkidMarksAndSmoke', () => {
  // Arrange
  show();

  // Act
  drift();

  // Assert
  assert.ok(marksDrawn() > 10 && smoke().length > 10);
});

test('Drive_Drift_MarksAndSmokeAsBefore', () => {
  // Arrange
  show();
  const written = [];

  // Act
  drift();
  written.push([...geometry!.attributes.position.array.slice(0, 12 * 40)], [...geometry!.attributes.aT.array.slice(0, 8 * 40)]);

  // Assert
  matchesGolden('car/traces', { written, count: marksDrawn(), puffs: smoke().filter((_, i: number) => i % 10 === 0) });
});

test('Drive_CruisingStraight_LeavesNoTraces', () => {
  // Arrange
  show();
  car.speed = 15;

  // Act
  ride(1, { throttle: 0.2 });

  // Assert
  assert.deepEqual([marksDrawn(), smoke().length], [0, 0]);
});

test('Drive_DriftBeforeFirstFrame_LeavesNoTraces', () => {
  // Act
  drift();

  // Assert
  assert.equal(smoke().length, 0);
});

test('Drive_WetRoad_SmokesLess', () => {
  // Arrange
  show();
  drift();
  const dry = smoke().length;
  game.log.length = 0;
  game.sharedUniforms.uWet.value = 1;
  car = createCar();

  // Act
  drift();

  // Assert
  assert.ok(smoke().length > 0 && smoke().length < dry * 0.6);
});

test('Drive_WetRoad_LeavesPalerMarks', () => {
  // Arrange
  show();
  const slide = () => Object.assign(car, { y: car.y + 0.5, speed: 10, sideSpeed: 6 });
  const strongest = () => geometry!.attributes.aT.array.reduce((most: number, value: number, i: number) => (i % 2 ? most : Math.max(most, value)), 0);
  ride(0.5, {}, slide);
  const dry = strongest();
  game.sharedUniforms.uWet.value = 1;
  ride(0.1, {}, slide);
  geometry!.attributes.aT.array.fill(0);

  // Act
  ride(1, {}, slide);

  // Assert
  assert.ok(strongest() > 0 && strongest() < dry * 0.5);
});

test('Drive_SlideWithoutMoving_DoesNotStretchMark', () => {
  // Arrange
  show();
  ride(4, { throttle: 1 });
  const before = marksDrawn();
  const place = { ...car };

  // Act
  ride(0.3, { handbrake: true, steering: 1 }, () => Object.assign(car, { x: place.x, y: place.y, a: place.a }));

  // Assert
  assert.equal(marksDrawn(), before);
});

test('Drive_CarMovedFarWhileSliding_DoesNotDrawMarkAcrossCity', () => {
  // Arrange
  show();
  const longest = () => {
    const { array } = geometry!.attributes.position;
    return Math.max(...Array.from({ length: marksDrawn() }, (_, i) => hypot(array[i * 12] - array[i * 12 + 9], array[i * 12 + 2] - array[i * 12 + 11])));
  };
  drift();

  // Act
  car.y += 300;
  ride(0.5, { steering: 1, handbrake: true }, move);

  // Assert
  assert.ok(marksDrawn() > 5 && longest() < 5);
});

test('Drive_LongDrift_ReusesOldestMarks', () => {
  // Arrange
  show();
  const slide = () => Object.assign(car, { y: car.y + 0.5, speed: 10, sideSpeed: 6 });
  ride(1, {}, slide);
  const first = [...geometry!.attributes.position.array.slice(0, 12)];

  // Act
  ride(10, {}, slide);

  // Assert
  assert.equal(marksDrawn(), geometry!.attributes.position.array.length / 12);
  assert.notDeepEqual([...geometry!.attributes.position.array.slice(0, 12)], first);
});

test('Drive_NewMark_AsksToRedrawBuffers', () => {
  // Arrange
  show();

  // Act
  ride(1, {}, () => Object.assign(car, { y: car.y + 0.5, speed: 10, sideSpeed: 6 }));

  // Assert
  assert.deepEqual([geometry!.attributes.position.needsUpdate, geometry!.attributes.aT.needsUpdate], [true, true]);
});

test('Frame_EveryFrame_StepsCrashAndCreatesMarksOnce', () => {
  // Arrange
  const kit = createKit();

  // Act
  show(kit);
  const { view } = api;
  show(kit, false);

  // Assert
  assert.deepEqual([crashSteps, shown.length], [2, 1]);
  assert.ok(view && api.view === view);
});

test('Frame_FirstFrame_DrawsMarksAsTransparentLayer', () => {
  // Act
  show();

  // Assert
  assert.equal(shown[0].transparent, true);
  assert.equal(shown[0].depthWrite, false);
  assert.deepEqual(geometry!.index.slice(0, 12), [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
});

const dash = () => document.querySelector('#dash');

test('Draw_Driving_ShowsSpeedAndGear', () => {
  // Arrange
  Object.assign(car, { speed: 30, sideSpeed: 4, gear: 4, rpm: 3400 });

  // Act
  api.draw(car);

  // Assert
  assert.ok(dash()!.classList.contains('on') && !dash()!.classList.contains('hot'));
  assert.deepEqual([dash()!.querySelector('b')!.textContent, dash()!.querySelector('.v span')!.textContent, dash()!.querySelector<HTMLElement>('.t i')!.style.transform], ['4', '109', 'scaleX(0.500)']);
});

test('Draw_ReverseNearRedline_ShowsRAndHotScale', () => {
  // Arrange
  Object.assign(car, { speed: -10, gear: -1, rpm: 9000 });

  // Act
  api.draw(car);

  // Assert
  assert.ok(dash()!.classList.contains('hot'));
  assert.deepEqual([dash()!.querySelector('b')!.textContent, dash()!.querySelector('.v span')!.textContent, dash()!.querySelector<HTMLElement>('.t i')!.style.transform], ['R', '36', 'scaleX(1.000)']);
});

test('Draw_ExactlyAtHotLimit_IsNotHot', () => {
  // Arrange
  car.rpm = 5400;

  // Act
  api.draw(car);

  // Assert
  assert.equal(dash()!.classList.contains('hot'), false);
});

test('Draw_InsideAndOutside_MarksInsideView', () => {
  // Act
  api.draw(car);
  const inside = dash()!.classList.contains('in');
  api.nextView();
  api.draw(car);

  // Assert
  assert.deepEqual([inside, dash()!.classList.contains('in')], [true, false]);
});

test('Draw_ManyFrames_KeepsOneDash', () => {
  // Act
  api.draw(car);
  api.draw(car);

  // Assert
  assert.equal(document.querySelectorAll('#dash').length, 1);
});

test('Frame_LeftCar_HidesDash', () => {
  // Arrange
  api.draw(car);

  // Act
  show(createKit(), false);

  // Assert
  assert.equal(dash()!.classList.contains('on'), false);
});

test('NextView_ThreeTimes_ReturnsInside', () => {
  // Arrange
  const seen = [[api.inside, api.follow, api.pitch]];

  // Act
  for (let i = 0; i < 3; i++) {
    api.nextView();
    seen.push([api.inside, api.follow, api.pitch]);
  }

  // Assert
  assert.deepEqual(seen, [[true, 1, -0.09], [false, 0.5, -0.13], [false, 0.5, -0.13], [true, 1, -0.09]]);
});

test('KeyL_InCar_ChangesView', () => {
  // Act
  press();

  // Assert
  assert.equal(api.inside, false);
});

test('KeyL_OnFoot_DoesNothing', () => {
  // Arrange
  game.mode = 'walk';

  // Act
  press();

  // Assert
  assert.equal(api.inside, true);
});

for (const [name, options] of [['Held', { repeat: true }], ['OtherKey', { code: 'KeyK' }]] as const)
  test(`KeyL_${name}_DoesNothing`, () => {
    // Act
    press(options);

    // Assert
    assert.equal(api.inside, true);
  });

test('KeyL_TypedInInput_DoesNothing', () => {
  // Arrange
  const input = document.createElement('input');
  document.body.append(input);

  // Act
  press({}, input);

  // Assert
  assert.equal(api.inside, true);
});

test('KeyL_OnPageElement_ChangesView', () => {
  // Act
  press({}, document.body);

  // Assert
  assert.equal(api.inside, false);
});

test('Heading_Drift_LooksWhereCarMoves', () => {
  // Arrange
  Object.assign(car, { speed: 10, sideSpeed: 4 });
  ride(FRAME, {});

  // Act
  const inside = api.heading(car);
  api.nextView();
  const outside = api.heading(car);

  // Assert
  assert.ok(abs(inside - api.state.angle * 0.45) < 1e-12 && abs(outside - api.state.angle * 0.72) < 1e-12 && inside > 0);
});

test('Heading_HugeDrift_IsLimited', () => {
  // Arrange
  Object.assign(car, { speed: 5, sideSpeed: -20 });
  ride(FRAME, {});
  api.nextView();

  // Act
  const heading = api.heading(car);

  // Assert
  assert.equal(heading, -0.6);
});

test('Heading_Slow_IsZero', () => {
  // Arrange
  Object.assign(car, { speed: 10, sideSpeed: 4 });
  ride(FRAME, {});
  car.speed = 2.9;

  // Act
  const heading = api.heading(car);

  // Assert
  assert.equal(heading, 0);
});

test('Camera_OpenStreet_StandsBehindAndAboveCar', () => {
  // Arrange
  Object.assign(car, { x: 10, y: 20, g: 3 });
  const place = {} as Point;

  // Act
  lookFromBehind(place);

  // Assert
  assert.ok(abs(place.x - 10) < 1e-6 && abs(place.y - 4.2) < 1e-6 && abs(place.z + 14.4) < 1e-6);
});

test('Camera_SecondOuterView_IsFartherAndHigher', () => {
  // Arrange
  const [near, far] = [{} as Point, {} as Point];
  lookFromBehind(near);

  // Act
  lookFromBehind(far);

  // Assert
  assert.ok(abs(near.z - 5.6) < 1e-6 && abs(far.z - 8.4) < 1e-6 && far.y > near.y);
});

test('Camera_HighSpeed_MovesAwayNoMoreThanLimit', () => {
  // Arrange
  const [slow, fast] = [{} as Point, {} as Point];
  car.speed = 10;
  lookFromBehind(slow);
  api.nextView();
  api.nextView();
  car.speed = 100;

  // Act
  lookFromBehind(fast);

  // Assert
  assert.ok(abs(slow.z - 5.6 * 1.04) < 1e-6 && abs(fast.z - 5.6 * 1.16) < 1e-6);
});

test('Camera_ViewChanged_MovesSmoothly', () => {
  // Arrange
  const [before, after] = [{} as Point, {} as Point];
  lookFromBehind(before);
  api.nextView();

  // Act
  api.camera(car, after, { yaw: 0, pitch: 0 });

  // Assert
  assert.ok(after.z > before.z && after.z < before.z + 0.5);
});

test('Camera_PlayerLooksDown_RisesAboveCar', () => {
  // Arrange
  const place = {} as Point;

  // Act
  lookFromBehind(place, { yaw: Math.PI / 2, pitch: -0.5 });

  // Assert
  assert.ok(abs(place.x + 5.6 * Math.cos(0.5)) < 1e-6 && abs(place.z) < 1e-6 && abs(place.y - 1.2 - 5.6 * Math.sin(0.5)) < 1e-6);
});

test('Camera_PlayerLooksUp_StaysAboveGround', () => {
  // Arrange
  car.g = 2;
  const place = {} as Point;

  // Act
  lookFromBehind(place, { yaw: 0, pitch: 1 });

  // Assert
  assert.equal(place.y, 2.35);
});

for (const [name, wall, expected] of [['NearWall', 4, 3.1], ['RightAtWall', 1, 1.2]] as const)
  test(`Camera_${name}_StopsBeforeWall`, () => {
    // Arrange
    game.isInsideBuilding = (_, y: number) => y <= -wall;
    const place = {} as Point;

    // Act
    lookFromBehind(place);

    // Assert
    assert.ok(abs(place.z - expected) < 1e-6);
  });

test('Camera_BodySwaying_FollowsQuarterwise', () => {
  // Arrange
  const [still, raised] = [{} as Point, {} as Point];
  lookFromBehind(still);
  car.heave = 0.5;

  // Act
  const offset = api.camera(car, raised, { yaw: 0, pitch: 0 });

  // Assert
  assert.ok(abs(raised.y - still.y - 0.2) < 1e-6);
  assert.deepEqual(offset, [0, 0]);
});

test('Sound_InCar_StartsEngineOnceAndUpdatesEveryFrame', () => {
  // Act
  hear();
  hear();

  // Assert
  assert.deepEqual(soundsMade, [[{ destination: 'speakers' }, 'speakers']]);
  assert.deepEqual([heard('start').length, heard('update').length], [2, 2]);
});

test('Sound_OwnMixer_PlaysIntoIt', () => {
  // Act
  hear({ out: 'mixer' });

  // Assert
  assert.equal(soundsMade[0][1], 'mixer');
});

test('Sound_CarState_IsPassedToEngine', () => {
  // Arrange
  Object.assign(car, { speed: 3, sideSpeed: 4, rpm: 3000, throttle: 0.4, isBraking: 1 });
  game.sharedUniforms.uWet.value = 0.7;

  // Act
  hear({ honk: true });

  // Assert
  assert.deepEqual(heard('update')[0][1], { rpm: 3000, load: 0.4, speed: 5, slide: (4 - 2.2) / 3, spin: 0, braking: true, wet: 0.7, honk: true, inside: true });
});

test('Sound_HandbrakeSlide_UsesRearWheelSlip', () => {
  // Arrange
  ride(4, { throttle: 1 });
  ride(1, { steering: 1, handbrake: true });

  // Act
  hear();

  // Assert
  assert.ok(api.state.slipRear > 0.3);
  assert.equal((heard('update')[0][1] as { slide: number }).slide, Math.max(api.state.slipFront, api.state.slipRear / 0.6));
});

test('Sound_AfterShifts_TellsEachShiftOnce', () => {
  // Arrange
  ride(10, { throttle: 1 });
  const shifts = [...api.state.events];

  // Act
  hear();
  hear();

  // Assert
  assert.ok(shifts.length >= 2);
  assert.deepEqual(heard('shift').map(([, event]) => event), shifts);
  assert.equal(api.state.events.length, 0);
});

test('Sound_EveryFrame_TellsShiftBeforeUpdate', () => {
  // Arrange
  ride(10, { throttle: 1 });

  // Act
  hear();

  // Assert
  const order = engine.log.map(([name]) => name);
  assert.deepEqual([order[0], order.at(-1), order.at(-2)], ['start', 'update', 'shift']);
});

for (const [name, options, stops] of [['LeftCar', { on: false }, 1], ['Paused', { dt: 0 }, 0], ['SoundOff', { allowed: false }, 0], ['NoContext', { ac: null }, 0]] as const)
  test(`Sound_${name}_MutesAndForgetsShifts`, () => {
    // Arrange
    hear();
    ride(10, { throttle: 1 });
    engine.log.length = 0;

    // Act
    hear(options);

    // Assert
    assert.deepEqual(engine.log.map(([called]) => called), [...Array(stops).fill('stop'), 'mute']);
    assert.equal(api.state.events.length, 0);
  });

test('Sound_NeverAllowed_DoesNotCreateEngine', () => {
  // Act
  hear({ allowed: false });

  // Assert
  assert.equal(soundsMade.length, 0);
});
