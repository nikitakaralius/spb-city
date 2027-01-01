import gunModels from 'gun-models';

import { startApp } from './app/index.ts';
import { startBench } from './bench/index.ts';
import { isBench } from './bench/mode.ts';
import { startBattle } from './battle/index.ts';
import { startShotArrow } from './battle/hit/index.ts';
import { isBattle } from './battle/mode.ts';
import { startEntry } from './battle/story/entry.ts';
import { enterAtOnce } from './battle/story/passage.ts';
import { createCrashSound } from './car/crash-sound.ts';
import { startCrash } from './car/crash.ts';
import { startRace } from './race/index.ts';
import { race } from './engine/page/race/mode.ts';
import { press } from './ui/touch/press.ts';
import { startCarFinder } from './car/finder.ts';
import { startCar } from './car/index.ts';
import { createCarSound } from './car/sound.ts';
import { createHooks } from './engine-hooks.ts';
import { startJet } from './jet/index.ts';
import { startParachutes } from './jet/parachutes.ts';
import { startMusic } from './music/index.ts';
import { chooseServer, isLocal } from './net/address.ts';
import { startKillMark } from './kill/index.ts';
import { startNet } from './net/index.ts';
import { createPeople } from './people/index.ts';
import { holdControlsOfDead } from './player/health/controls.ts';
import { createFootwork } from './player/footwork.ts';
import { startHealth } from './player/health.ts';
import { createChase } from './police/chase/index.ts';
import { startPolice } from './police/index.ts';
import { createLifeBars } from './police/life-bars.ts';
import { everyFrame } from './shared/frame.ts';
import { offlineCrew } from './net/crew.ts';
import { startMenu } from './ui/menu.ts';
import { addButtons } from './ui/touch/buttons.ts';
import { keepPageScale } from './ui/touch/page-scale.ts';
import { startTouch } from './ui/touch.ts';
import { startWeapon } from './weapon/index.ts';
import { createPools } from './world/blood-pools.ts';
import { createRopeLayer } from './world/rope-layer.ts';
import type { Vector4 } from 'three';
import type { Car } from './car/index.ts';
import type { CityMapKit, HookLinks, Hooks } from './engine-hooks.ts';
import type { Game } from './engine/page/boot/startup/game-object.ts';
import type { Police, PoliceShot } from './net/fight.ts';
import type { Net } from './net/index.ts';
import type { TouchButtons } from './ui/touch/buttons.ts';
import type { GunModels } from './weapon/models.ts';
import type { DrawKit } from './world/instances.ts';

type Battle = ReturnType<typeof startBattle>;

/** все части игры, которые видит прослойка движка */
export type GameParts = ReturnType<typeof start>;

const battling = isBattle(location);
/** Замер один в городе: чужие игроки сделали бы его разным. */
const measuring = !battling && isBench(location);
let buttons: TouchButtons;

/** До движка: он ищет наши кнопки на странице, а погибший не должен управлять игрой раньше остальных обработчиков. */
const prepare = () => {
  holdControlsOfDead();
  keepPageScale();
  buttons = addButtons();
};

/** Сломанная часть не должна ронять остальную игру. */
const attempt = <Part>(title: string, begin: () => Part): Part | null => {
  try {
    return begin();
  } catch (error) {
    console.error(`Не запустилось: ${title}`, error);
    return null;
  }
};

const start = (game: Game, { crowd, look }: HookLinks) => {
  let car: Car | undefined;
  let police: Police | null | undefined;
  let net: Net | null | undefined;
  let battle: Battle | null | undefined;
  const crowded = () => net?.peers.online! > 0;
  const pools = createPools(game);
  const people = createPeople(game, { pools, crowd, car: () => car?.car, guests: () => net?.targets() ?? [] });
  const crash = startCrash({ game, people, createCrashSound, foreign: () => net?.rams });
  car = startCar({ game, people, crash, createCarSound });
  if (race.enabled) {
    const vehicle = car;
    press(buttons.view, () => vehicle.nextView());
    startMenu(game);
    everyFrame(people.step);
    startRace(game);
    const idle = () => {};
    return { car, crash, people, health: { crash: idle, land: idle, camera: idle },
      drawWorld: idle, drawSky: idle, drawCityMap: idle, footwork: null, net: null, weapon: null,
      police: { state: {level: 0}, drawMap: idle, lights: idle } };
  }
  const health = startHealth(game, { onHurt: (left) => net?.hurt(left), crowded, mortal: battling });
  attempt('меню', () => startMenu(game, { allows: hooks.allows }));
  attempt('своё окно', () => startApp({ battling, say: game.say, enterAtOnce }));
  const carFinder = attempt('машина рядом', () => startCarFinder(game, { shared: battling }));
  everyFrame(people.step);
  const footwork = attempt('присед', () => createFootwork(game, { battle: battling }));
  const weapon = attempt('оружие', () => startWeapon(game, {
    people, gunModels: gunModels as unknown as GunModels, battle: battling, footwork: footwork ?? undefined,
    witness: (men, scared) => police?.witness(men, scared),
    onShot: (name, hits, quiet, built) => net?.shot(name, hits, quiet, built),
    askCrate: (cell) => net?.takeCrate(cell),
  }));
  const killMark = weapon && attempt('череп за убийство', () => startKillMark(weapon.sound.play));
  if (weapon) {
    footwork?.connectGrapple(weapon.world, (anchor) => net?.rope(anchor));
    police = battling ? null : attempt('полиция', () => startPolice(game, {
      weapon, health, crowded,
      createChase: (parts: Omit<Parameters<typeof createChase>[0], 'crash'>) => createChase({ ...parts, crash }),
      onShot: (shot: PoliceShot) => net?.replied(shot),
      onKill: () => (net ? net.felled() : killMark?.show({ name: 'Полицейский', officer: true })),
      rivals: () => net?.peers.wanted() ?? [],
    }));
    attempt('кнопки на экране', () => startTouch({ buttons, weapon, footwork, look, car }));
  }
  const jet = !battling && weapon ? attempt('истребитель', () => startJet(game, weapon, health, () => net)) : null;
  const server = measuring ? '' : chooseServer(location);
  const hit = battling ? startShotArrow(game) : police;
  net = server ? attempt('мультиплеер', () => startNet(game, { url: server, weapon, footwork, health, people, crash, police: () => police, onStruck: (from) => hit?.struck(from), onKill: (kill) => killMark?.show(kill), mode: battling ? 'battle' : 'city', onMessage: (message) => { battle?.receive(message); jet?.receive(message); } })) : null;
  if (battling && net) battle = attempt('бой', () => startBattle(game, { net, footwork, weapon, health, car, people, carFinder }));
  const drawParachutes = jet && attempt('парапланы', () => startParachutes(game, net ?? null));
  attempt('музыка', () => startMusic(game, {
    battling,
    battle: () => (battle && net?.link?.ready ? { round: battle.round, now: net.clock.now() } : null),
    wanted: () => (police?.state.level ?? 0) > 0,
  }));
  if (!net && !battling && !measuring) everyFrame(offlineCrew(game));
  if (measuring) attempt('замер', () => startBench(game));
  attempt('вход в бой', () => startEntry({ battling, online: Boolean(net) }));
  if (police) {
    const lifeBars = createLifeBars(game, police.sees);
    everyFrame((now: number) => lifeBars.show([...police.report().map((cop) => ({ ...cop, id: cop.number })), ...(net?.officers() ?? [])], now));
  }
  const lawless = { state: { level: 0 } };
  const lights = (uniform: Vector4) => {
    net?.lights(uniform);
    police?.lights(uniform);
  };
  const drawMap = (...canvas: [context: CanvasRenderingContext2D, scale: number, edge: number]) => {
    battle?.drawMap(...canvas);
    carFinder?.drawMap(...canvas);
    weapon?.drawMap(...canvas);
    net?.drawMap(...canvas);
    police?.drawMap(...canvas);
  };
  const drawWorld = (kit: DrawKit) => {
    pools.draw(kit);
    weapon?.draw(kit);
  };
  const drawRopes = createRopeLayer();
  const drawSky = (kit: DrawKit) => {
    net?.catchUp();
    battle?.draw(kit);
    jet?.draw(kit);
    drawParachutes?.(kit);
    drawRopes(kit, net?.ropes() ?? []);
  };
  return { jet, car, crash, drawWorld, drawSky, drawCityMap: (kit: CityMapKit) => battle?.drawCityMap(kit), health, footwork, net, people, police: { ...(police ?? lawless), drawMap, lights }, weapon };
};

/** На своём компьютере части игры видны снаружи: через них её проверяет `npm run play`. */
const startInSight: typeof start = (game, links) => {
  const parts = start(game, links);
  if (isLocal(location)) globalThis.__parts = parts;
  return parts;
};

export const hooks: Hooks = createHooks({ prepare, start: startInSight, battle: battling });
