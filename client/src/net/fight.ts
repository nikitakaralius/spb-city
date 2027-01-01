import { createFarShot, directionTo } from '../weapon/far-shot.ts';
import { WEAPONS } from '../weapon/catalog.ts';
import { voiceOf } from '../weapon/modules/workshop.ts';
import { CAUSE, WOUND } from '../police/patrol/marksmanship.ts';
import { isHead } from '../kill/reward.ts';
import { createFightScreen } from './fight-screen.ts';
import type { CarOwner } from '../car/crash.ts';
import type { Aimed, Kill } from '../kill/reward.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { GuestTarget } from '../people/targets.ts';
import type { Health } from '../player/health.ts';
import type { startPolice } from '../police/index.ts';
import type { Weapon, WeaponName } from '../weapon/catalog.ts';
import type { Gun } from '../weapon/index.ts';
import type { Hit } from '../world/ballistics.ts';
import type { NetCars } from './cars.ts';
import type { Figures } from './figures.ts';
import type { Officers } from './officers.ts';
import type { Peers } from './peers.ts';
import type { Died, Fired, Ray, Replied, Reply, Shot, Struck, Wounded } from './protocol.ts';

/** полиция, которая гонится за этим игроком */
export type Police = ReturnType<typeof startPolice>;

/** выстрел своего полицейского; lucky: попал, rival: целился в этого игрока из другой игры */
export interface PoliceShot {
  number: number;
  from: number[];
  to: number[];
  lucky: boolean;
  rival?: number | null;
}

interface FightParts {
  game: Game;
  weapon?: Gun | null;
  health: Health;
  peers: Peers;
  figures: Figures;
  cars: NetCars;
  officers: Officers;
  police?: () => Police | null | undefined;
  send: { shoot: (shot: Shot) => void; reply: (shot: Reply) => void };
  /** в игрока попали оттуда */
  onStruck: (from: { x: number; y: number }) => void;
  /** этот игрок кого-то убил */
  onKill?: (kill: Kill) => void;
}

const CHEST = 1.35;
const BEYOND = 0.6;
/** Конец чужой пули известен, поэтому поверхность ищем только возле него. */
const SHORT_OF = 1.5;

/** Перестрелка: свои выстрелы уходят на сервер, чужие видно и слышно, раны и смерти решает сервер. */
export const createFight = ({ game, weapon, health, peers, figures, cars, officers, police = () => null, send, onStruck, onKill = () => {} }: FightParts) => {
  const screen = createFightScreen();
  const showShot = weapon && createFarShot({ game, weapon });
  const aimed = new Map<number, Aimed>();
  let kills = 0;

  const remember = (hits: Hit[]) => {
    const struck = hits.filter(({ target }) => target?.kind === 'player' && !target.officer);
    for (const { target, distance } of struck) {
      const { id } = target as GuestTarget;
      aimed.set(id!, { head: struck.some((hit) => (hit.target as GuestTarget).id === id && isHead(hit)), distance });
    }
  };

  const targetOf = ({ target, surface, point }: Hit): CarOwner => {
    if (target?.kind === 'player') return { target: target.id!, officer: target.officer ?? 0 };
    const own = target ? police()?.numberOf(target.man!) : 0;
    if (own) return { target: peers.own ?? 0, officer: own };
    return { target: (!target && surface === 'metal' && cars.ownerAt(point)) || 0, officer: 0 };
  };

  const placeOf = ({ target, officer }: CarOwner) => {
    if (!officer) return target && peers.place(target);
    return target === peers.own ? police()?.officer(officer) : officers.place(target, officer);
  };

  const land = (from: number[], to: number[], aim: CarOwner, weaponName: WeaponName) => {
    if (aim.target === peers.own && !aim.officer) return;
    const dir = directionTo(from, to);
    const rules = WEAPONS[weaponName];
    const place = placeOf(aim);
    if (place && place.mode !== 'car') {
      const { x, y, height } = place;
      weapon!.world.impact({ surface: 'person', target: { kind: 'player', x, z: -y, bottom: height, height: 1.84, isMetal: place.mode === 'jet' } as GuestTarget, point: to, distance: distanceTo(to) }, dir, rules);
      return;
    }
    const length = Math.hypot(...to.map((value: number, i: number) => value - from[i]));
    const hit = weapon!.world.trace(from, dir, length + BEYOND, { people: false, start: Math.max(0, length - SHORT_OF) });
    if (hit.surface) weapon!.world.impact({ ...hit, distance: distanceTo(hit.point) }, dir, rules);
  };

  const distanceTo = ([x, , z]: number[]) => Math.hypot(x - game.player.x, z + game.player.y);

  return {
    get kills() {
      return kills;
    },
    begin() {
      kills = 0;
      aimed.clear();
    },
    step: screen.step,
    /** Полицейский упал от пули этого игрока. */
    felled() {
      screen.hit(true);
      onKill({ name: 'Полицейский', officer: true });
    },
    /** Свой полицейский выстрелил: в этого игрока или в другого, rival. */
    replied({ number, from, to, lucky, rival }: PoliceShot) {
      const [x, height, z] = to;
      const ray = { x, y: -z, height, target: lucky ? rival ?? peers.own! : 0, officer: 0 };
      send.reply({ number, ray });
      if (lucky && rival) land(from, to, ray, 'pistol');
    },
    shot(name: WeaponName, hits: Hit[], quiet = false, { caliber = 'own', barrel = 'usual' }: Pick<Weapon, 'caliber' | 'barrel'> = {}) {
      const rays = hits.map((hit) => ({ x: hit.point[0], y: -hit.point[2], height: hit.point[1], ...targetOf(hit) }));
      for (const { target, officer } of rays) {
        if (!officer || target === peers.own) continue;
        officers.hit(target, officer);
        police()?.accuse('wounded');
      }
      remember(hits);
      send.shoot({ weapon: name, caliber, barrel, quiet, rays });
      if (rays.some(({ target, officer }) => target || officer)) screen.hit(false);
    },
    /** Разрыв снаряда самолёта. Первый луч: место разрыва, остальные: кого он задел. */
    blast(rays: Ray[], quiet: boolean) {
      send.shoot({ weapon: 'empty', caliber: 'own', barrel: 'usual', quiet, rays });
      if (rays.some(({ target }) => target)) screen.hit(false);
    },
    receive: {
      fired({ id, weapon: name, caliber, quiet, rays }: Fired) {
        const shooter = peers.place(id);
        if (!weapon || !shooter || !WEAPONS[name as WeaponName]) return;
        const from = figures.muzzle(id) ?? [shooter.x, shooter.height + CHEST, -shooter.y];
        const ends = rays.map(({ x, y, height }) => [x, height, -y]);
        peers.recoil(id);
        showShot!({ name: voiceOf(name as WeaponName, caliber), shooter, distance: Math.hypot(shooter.x - game.player.x, shooter.y - game.player.y), from, ends, quiet });
        ends.forEach((to, i: number) => land(from, to, rays[i], name as WeaponName));
      },
      /** Стреляет полиция другого игрока: в него самого или в кого-то ещё в розыске. */
      replied({ id, number, ray }: Replied) {
        const shooter = officers.place(id, number);
        if (!weapon || !shooter) return;
        const from = officers.muzzle(id, number) ?? [shooter.x, shooter.height + CHEST, -shooter.y];
        const to = [ray.x, ray.height, -ray.y];
        officers.recoil(id, number);
        showShot!({ name: 'pistol', shooter, distance: distanceTo(from), from, ends: [to] });
        land(from, to, ray, 'pistol');
        if (ray.target === peers.own && health.hurt(WOUND, CAUSE)) onStruck({ x: shooter.x, y: shooter.y });
      },
      /** Другой игрок ранил полицейского, который гонится за этим. */
      wounded({ by, number, damage }: Wounded) {
        const from = peers.place(by);
        if (from) police()?.wound(number, damage, from);
      },
      struck({ by, left }: Struck) {
        if (!by) return health.struck(left, 'Снаружи круга', { soft: true });
        health.struck(left, `Убил игрок ${peers.name(by)}`);
        const from = peers.place(by);
        if (from) onStruck(from);
      },
      died({ id, by, weapon: name }: Died) {
        const alone = !by || by === id;
        const own = by === peers.own && !alone;
        if (own) {
          kills++;
          screen.hit(true);
          onKill({ name: peers.name(id), ...(name === 'empty' ? {} : aimed.get(id)) });
        }
        const nameOf = (player: number) => (player === peers.own ? 'Ты' : peers.name(player));
        const mine = own || id === peers.own;
        if (alone) screen.killed({ killer: mine ? 'Ты выбываешь' : `${nameOf(id)} выбывает`, victim: '', weapon: '', own: mine });
        else screen.killed({ killer: nameOf(by), victim: nameOf(id), weapon: name, own: mine });
      },
    },
  };
};
