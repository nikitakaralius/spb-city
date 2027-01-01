import { everyFrame } from '../shared/frame.ts';
import { createFollower } from '../shared/follower.ts';
import { clamp } from '../shared/math.ts';
import { spread } from '../shared/random.ts';
import { SCREENS } from '../ui/screens.ts';
import { createBallistics } from '../world/ballistics.ts';
import { createImpact } from '../world/impacts.ts';
import { createAccuracy, createSway } from './accuracy.ts';
import { createAim, WALK } from './aim.ts';
import { BARE, createArsenal, START } from './arsenal.ts';
import { createBags } from './bags.ts';
import { createBench } from './bench.ts';
import { WEAPONS } from './catalog.ts';
import { FOUND, MEDKIT, MODULE } from './crates/grid.ts';
import { createKits } from './crates/kits.ts';
import { createCrates } from './crates.ts';
import { createHeft } from './heft.ts';
import { createHipfire, scatter } from './hipfire.ts';
import { createIdle, heaviness } from './idle.ts';
import { createHud } from './hud.ts';
import { ICONS } from './icons.ts';
import { listenInput } from './input.ts';
import { canAim, lean, shakySpeed, steadiness, UPRIGHT } from './lean.ts';
import { createLoot } from './loot.ts';
import { refit } from './magazine.ts';
import { createWeaponModels } from './models.ts';
import { createModules } from './modules.ts';
import { createStash } from './modules/stash.ts';
import { MOUNTS } from './modules/mounts.ts';
import { createOffers } from './offers.ts';
import { createOptics } from './optics.ts';
import { FALL_TIME } from './parts.ts';
import { createPicture } from './picture.ts';
import { climbView, createStance, followPlayer, followPose, holdWeapon, lowered, poseOf, shakeView, takeInHands } from './pose.ts';
import { breadthOf } from './projection.ts';
import { TRACER_LIFE } from './quads.ts';
import { createRecoil } from './recoil.ts';
import { createRenderer } from './renderer.ts';
import { createSearch } from './search.ts';
import { createShells } from './shells.ts';
import { createSmoke } from './smoke.ts';
import { createSprint } from './sprint.ts';
import { createSwing } from './swing.ts';
import * as mechanics from './trigger.ts';
import { createGunVoice } from './voice.ts';
import { createVolley } from './volley.ts';
import type { PerspectiveCamera } from 'three';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { People } from '../people/index.ts';
import type { Pack, Weapon as Carried } from '../net/protocol.ts';
import type { Hit } from '../world/ballistics.ts';
import type { DrawKit } from '../world/instances.ts';
import type { AimView } from './aim.ts';
import type { Outfit } from './arsenal.ts';
import type { Weapon, WeaponName } from './catalog.ts';
import type { Cell } from './crates/grid.ts';
import type { Footing } from './lean.ts';
import type { GunModels } from './models.ts';
import type { FallenMagazine } from './parts.ts';
import type { Held } from './projection.ts';
import type { Tracer } from './quads.ts';
import type { Recoil } from './recoil.ts';
import type { ReloadPose } from './reload/plan.ts';
import type { TriggerEvent, TriggerState } from './trigger.ts';
import type { Witness } from './volley.ts';

/** оружие игрока целиком */
export type Gun = ReturnType<typeof startWeapon>;

export interface GunState extends TriggerState {
  aiming: boolean;
  tracers: Tracer[];
}

interface GunOptions {
  people: People;
  gunModels: GunModels;
  witness: Witness;
  onShot?: (name: WeaponName, hits: Hit[], quiet: boolean, built: Pick<Weapon, 'caliber' | 'barrel'>) => void;
  askCrate?: (cell: Cell) => unknown;
  footwork?: Footing;
  battle?: boolean;
  outfit?: Outfit;
}

const MODES = new Set(['walk', 'roof', 'top', 'boat']);
const isTouch = () => matchMedia('(pointer:coarse)').matches;
const LONGEST_FRAME = 0.05;
/** Модуль защёлкнулся: оружие подпрыгивает и чуть перекатывается в руках. */
const SEATED = { lift: 0.012, back: 0.012, pitch: 0.05, roll: 0.11 };

/**
 * Запускает оружие игрока.
 * outfit: с чем начать, battle: идёт бой, руки пустые, в ящиках другое.
 * footwork: присел игрок, скользит или едет, см. src/player/footwork.ts.
 * askCrate(cell) просит сервер отдать ящик и возвращает true, если тот ответит.
 */
export const startWeapon = (game: Game, { people, gunModels, witness, onShot, askCrate, footwork = UPRIGHT, battle = false, outfit = battle ? BARE : START }: GunOptions) => {
  const hud = createHud();
  const renderer = createRenderer(game.renderer.createOverlay(hud.canvas));
  const ballistics = createBallistics(game, people);
  const world = { trace: ballistics.trace, impact: createImpact(game, people, ballistics) };
  const volley = createVolley({ people, world, witness });
  const voice = createGunVoice(game);
  const optics = createOptics(game);
  const smoke = createSmoke();
  const sprint = createSprint({ battle });
  const hipfire = createHipfire();
  const accuracy = createAccuracy();
  const sway = createSway();
  const aim = createAim();
  const models = createWeaponModels(gunModels);
  const draw = createPicture(game, renderer, models);
  const shells = createShells(game, { onLand: (name, loudness) => voice.play('casing', name, loudness) });
  const arsenal = createArsenal(outfit);
  const modules = createModules();
  const stash = createStash({ all: !battle });
  const { ammo } = arsenal;
  const state: GunState = { ...mechanics.createTrigger(), name: arsenal.slots[0], aiming: false, tracers: [] };
  const stance = createStance();
  const heft = createHeft();
  const idle = createIdle();
  const swing = createSwing();
  const kits = createKits();
  const bags = createBags();
  const lower = createFollower();
  let askBag: (number: number, pack: Pack, left: Carried) => unknown = () => false;
  let shots = 0;
  let calm = false;
  let breathless = false;
  let recoil = (state.name && createRecoil(state.name)) as Recoil;
  let held: Held | null = null;
  let fallen: FallenMagazine[] = [];

  const weaponNow = () => modules.weapon(state.name!);
  const viewNow = () => modules.view(state.name!);
  const usable = () => MODES.has(game.mode) && !document.body.matches(`${SCREENS},.dead,.out`) && !document.querySelector('#map.on');
  const armed = () => Boolean(state.name && usable());

  const coneNow = () => {
    const factors = modules.factors(state.name!);
    const [hip, aimed] = [hipfire.cone(state.name!) * steadiness(footwork) * factors.hip, accuracy.cone(state.name!, footwork.crouched) * factors.cone];
    return hip + (aimed - hip) * aim.value;
  };

  const placeNow = () => held ?? { offset: weaponNow().at, turn: weaponNow().turn };

  const eject = () => {
    const weapon = weaponNow();
    const [right, up, back] = optics.axes(placeNow());
    const [aside, above, behind] = [2.3, 1.7, 0.35].map((speed) => speed * weapon.toss * (0.8 + Math.random() * 0.4));
    const speed = right.map((value, i) => value * aside + up[i] * above + back[i] * behind);
    shells.add(state.name!, { at: optics.point(placeNow(), weapon.port), speed, yaw: game.player.yaw });
  };

  const shoot = () => {
    const weapon = weaponNow();
    const muzzle = optics.point(placeNow(), weapon.muzzle);
    const cone = coneNow();
    const directions = Array.from({ length: weapon.pellets ?? 1 }, () => optics.through(scatter(cone)));
    const hits = volley(weapon, optics.eye(), directions);
    for (const { point } of hits) state.tracers.push({ from: muzzle, to: point, age: 0 });
    shots++;
    onShot?.(state.name!, hits, Boolean(weapon.quiet), weapon);
    if (!weapon.cycle) eject();
    Object.assign(stance, { slide: 1, flash: 1, flashTurn: Math.random() * 3 });
    recoil.shot(modules.factors(state.name!).kick);
    sprint.interrupt();
    hipfire.shot(state.name!);
    accuracy.shot(state.name!);
    smoke.shot(muzzle, optics.barrel(placeNow()), weapon.smoke);
    stance.rise += weapon.climb * (0.8 + Math.random() * 0.4);
    game.player.yaw += spread(weapon.climb * 0.45);
    voice.play(weapon.quiet ? 'quiet' : 'shot', weapon.voice ?? state.name);
  };

  const reload = () => {
    if (armed() && !bench.open) mechanics.beginReload(state, weaponNow(), ammo[state.name!]);
  };

  const reactions: Record<TriggerEvent['type'], (event: TriggerEvent) => void> = {
    sound: ({ step }) => voice.play(step!, state.name),
    nudge: ({ nudge }) => recoil.nudge(nudge!),
    pump: ({ stage }) => recoil.pump(stage!),
    drop: ({ drop }) => held && fallen.push({ ...drop!, ...held, name: state.name!, part: modules.magazine(state.name!), age: 0 }),
    eject,
    shot: shoot,
    reload,
  };
  const react = (events: TriggerEvent[]) => {
    for (const event of events) reactions[event.type](event);
  };

  const bench = createBench({
    modules,
    meshes: models.parts,
    has: stash.has,
    onOpen: stash.look,
    onFit(name: WeaponName, slot: string, option: string) {
      if (!stash.has(name, slot, option) || !modules.fit(name, slot, option)) return voice.play('dry', name);
      Object.assign(ammo[name], refit(ammo[name], modules.weapon(name).capacity));
      voice.play('magazineIn', name);
      recoil.nudge(SEATED);
    },
  });

  /** Оружие осматривают только стоя на своих ногах с готовым к стрельбе стволом. */
  const inspect = () => {
    if (!armed() || state.reload || state.aiming) return;
    loot.stopSearch();
    bench.press(state.name!, performance.now());
  };

  const pull = () => {
    if (loot.searching) return loot.choose();
    if (bench.open) return bench.choose();
    react(mechanics.pull(state, weaponNow(), ammo[state.name!]));
  };
  const release = () => armed() && mechanics.release(state, weaponNow(), sprint.ready);

  const hold = (name: WeaponName | null) => {
    bench.close();
    mechanics.take(state, name, WEAPONS[name!], ammo[name!]);
    takeInHands(stance, WEAPONS[name!]);
    if (name) recoil = createRecoil(name);
    fallen = [];
    aim.reset();
    hipfire.reset();
    accuracy.reset();
    smoke.cool();
    if (name) voice.play('raise', name);
  };

  const agility = () => (armed() ? modules.factors(state.name!).pace : 1);

  const select = (chosen: WeaponName) => {
    if (arsenal.has(chosen)) hold(state.name === chosen ? null : chosen);
  };

  /** С телефона крестовину не открыть, поэтому там находки сами встают на пустые места. */
  const dress = (name: WeaponName) => {
    if (battle && isTouch()) for (const [slot, option] of stash.spare(name, modules.fitted(name))) modules.fit(name, slot, option);
    Object.assign(ammo[name], refit(ammo[name], modules.weapon(name).capacity));
  };

  const search = createSearch(game, {
    pictures: models.pictures(),
    onTouch: () => loot.choose(),
    room: (eye, direction) => ballistics.trace(eye, direction, 3, { people: false }).distance,
  });

  const crates = createCrates(game, models.crates(battle ? [...Object.keys(WEAPONS) as WeaponName[], MEDKIT, MODULE] : FOUND), { battle });

  const loot = createLoot(game, {
    offers: createOffers({ arsenal, kits, stash, held: () => state.name }), search, arsenal, bags, kits, stash, onModule: () => state.name && dress(state.name), hud, voice, usable, battle,
    hold(name: WeaponName, returned: boolean) {
      if (!battle && !returned) modules.reset(name);
      dress(name);
      hold(name);
    },
    crates,
    held: () => state.name,
    ask: askCrate,
    lift: (number, pack, left) => askBag(number, pack, left),
  });

  const putAway = () => {
    bench.close();
    Object.assign(state, { trigger: false, aiming: false, tracers: [], reload: null });
    aim.reset();
    smoke.clear();
  };

  const move = (weapon: Weapon, view: AimView, pose: ReloadPose, dt: number) => {
    recoil.step(dt);
    aim.step(view, state.aiming && !state.reload && stance.raise > 0.6, dt);
    followPose(stance, pose, dt);
    game.player.pitch = climbView(stance, game.player.pitch, dt);
    bench.step(dt);
    const speed = shakySpeed(followPlayer(stance, game.player, dt), footwork);
    sprint.step(dt, { speed, reloading: Boolean(state.reload) });
    const motion = { speed, air: game.mode === 'walk' && game.player.air };
    hipfire.step(state.name!, dt, motion);
    accuracy.step(state.name!, dt, motion);
    sway.step(dt, breathless && aim.value > 0.5);
    const phase = game.player.bobPhase || 0;
    const carried = bench.place(lean(sprint.place(state.name!, weapon, phase), footwork), MOUNTS[state.name!].away);
    held = holdWeapon(stance, { view, carried, recoil, aim: aim.value, carry: sprint.carry, breadth: breadthOf({ width: innerWidth, height: innerHeight }), phase, speed, dt });
    lower.step(Number(loot.searching), dt);
    heft.step(dt, game.mode === 'walk' ? [game.player.velocityX ?? 0, game.player.velocityY ?? 0] : null, game.player.yaw);
    idle.step(dt, {
      speed,
      busy: aim.value > 0 || state.trigger || stance.flash > 0 || Boolean(state.reload) || bench.open || loot.searching || stance.raise < 0.9 || sprint.carry > 0.05,
      crouched: footwork.crouched,
      weight: heaviness(view.time),
    });
    swing.step(dt, game.player.yaw, heaviness(view.time));
    held = idle.place(swing.place(heft.place(lowered(held, lower.value), aim.value), aim.value));
    smoke.step(dt, optics.point(held, weapon.muzzle), optics.barrel(held));
  };

  const showCrosshair = () => {
    const opacity = clamp(1 - aim.value * 2, 0, 1) * clamp(1 - lower.value, 0, 1) * clamp(1 - sprint.carry, 0, 1);
    hud.showCrosshair(opacity, (coneNow() * game.camera.projectionMatrix.elements[5] * innerHeight) / 2);
  };

  const age = <Item extends { age: number }>(items: Item[], limit: number, dt: number) => items.filter((item) => (item.age += dt) < limit);

  const play = (dt: number) => {
    const [weapon, view] = [weaponNow(), viewNow()];
    react(mechanics.step(state, weapon, ammo[state.name!], dt, sprint.ready && !bench.open && !loot.searching));
    if (state.reload) bench.close();
    const pose = poseOf(weapon, state.reload);
    if (bench.open) pose.hand = bench.hand;
    move(weapon, view, pose, dt);
    showCrosshair();
    fallen = age(fallen, FALL_TIME, dt);
    state.tracers = age(state.tracers, TRACER_LIFE, dt);
    const freeHand = { place: sprint.hand(game.player.bobPhase || 0), share: sprint.raise };
    bench.show(held!);
    const fitted = { magazine: modules.magazine(state.name!), parts: modules.parts(state.name!), riders: modules.riders(state.name!), hand: modules.hand(state.name!), moved: modules.moved(state.name!), handBack: modules.handBack(state.name!) };
    draw({ state, weapon, modules: fitted, stance, held: held!, view, magazine: pose.magazine, freeHand, aim: aim.value, smoke: smoke.state, fallen });
  };

  let previous = performance.now();
  everyFrame((now: number) => {
    const dt = Math.min(LONGEST_FRAME, (now - previous) / 1000);
    previous = now;
    voice.prepare();
    shells.step(dt);
    renderer.prepare();
    if (!canAim(footwork)) state.aiming = false;
    const active = armed();
    hud.showWeapon(active);
    hud.showList(usable() && !isTouch(), arsenal.slots, state.name, now);
    hud.showFit(active, active && stash.hasNews(state.name!));
    if (battle) hud.showKits(kits);
    loot.step(now, dt);
    if (active) hud.showCounter(state.name!, ammo[state.name!], Boolean(state.reload), weaponNow().capacity);
    else hud.hideCounter();
    if (active) play(dt);
    else {
      putAway();
      sprint.step(dt, { speed: 0, reloading: false });
    }
  });

  listenInput({
    usable, armed, pull, release, reload, select, inspect,
    endInspection: () => bench.lift(performance.now()),
    current: () => state.name,
    busy: () => loot.searching,
    aim(on: boolean) {
      if (on && loot.searching) return loot.stopSearch();
      if (on) bench.close();
      state.aiming = on && canAim(footwork);
    },
    letGo() {
      bench.close();
      Object.assign(state, { trigger: false, aiming: false });
    },
    slots: () => arsenal.slots,
    open: loot.take,
    letGoLoot: loot.release,
  }, hud);

  return {
    weapons: WEAPONS, icons: ICONS, state, ammo, arsenal, people, world, sound: voice,
    owned: arsenal.owned,
    openCrate: loot.open,
    /** Раскладывает вещи по ящикам боя. */
    fillCrates: crates.fill,
    /** Аптечки в запасе. */
    kits,
    /**
     * Рюкзаки погибших: add кладёт на землю, lifted(number, pack, own, left) забирает вещи из него или из ящика боя, own отдаёт их игроку, left кладёт на их место его оружие.
     * askWith задаёт, как просить вещи у сервера: ask(number, pack, left) возвращает true, если тот ответит.
     */
    bags: { all: bags.all, add: bags.add, lifted: loot.lifted, askWith: (ask: (number: number, pack: Pack, left: Carried) => unknown) => (askBag = ask) },
    /** { shown, open }: видны ли ящики и можно ли их открывать. */
    allowLoot: loot.allow,
    /** Сменные модули и крестовина, на которой их меняют. */
    modules, bench, stash, search,
    /** Сколько раз игрок выстрелил. */
    get shots() {
      return shots;
    },
    /** Пока on, игрок не бегает. */
    keepCalm: (on: boolean) => (calm = on),
    /** Начало боя: с чем начинали, ящики полны, сумок нет. */
    reset() {
      arsenal.reset();
      (Object.keys(WEAPONS) as WeaponName[]).forEach(modules.reset);
      loot.reset();
      putAway();
      hold(arsenal.slots[0]);
    },
    drawMap: loot.drawMap,
    usable, select, pull, release, reload,
    boost: () => sprint.boost() * agility(),
    /** Во сколько раз игрок с этим оружием бежит быстрее или медленнее обычного. */
    agility,
    lookSpeed: () => (bench.open || loot.searching ? 0 : armed() ? 1 - viewNow().zoom * aim.value : 1),
    walkSpeed: () => (armed() ? 1 - (1 - WALK) * aim.value : 1),
    /** Целится ли игрок. */
    get aiming() {
      return armed() && state.aiming;
    },
    /** Пока on, прицел почти не гуляет, но дыхания хватает ненадолго. */
    holdBreath: (on: boolean) => (breathless = on),
    running: (wanted: unknown, forward: number) => sprint.ask(wanted && !calm, forward, armed() && (state.aiming || state.trigger || bench.open)),
    view(pitch: number, yaw: number, roll: number, camera: PerspectiveCamera) {
      if (!armed()) return [pitch, yaw, roll];
      const { turn, zoom } = recoil.view();
      camera.fov *= (1 + zoom) * (1 - viewNow().zoom * aim.value);
      const steady = modules.factors(state.name!).sway * aim.value;
      const [up, aside] = sway.turn(state.name!, { crouched: footwork.crouched, moving: accuracy.moving }).map((value) => value * steady);
      return shakeView([pitch + up, yaw + aside, roll], stance, turn, sprint.look(game.player.bobPhase || 0), aim.value);
    },
    draw(kit: DrawKit) {
      loot.draw(kit);
      shells.draw(kit);
    },
  };
};
