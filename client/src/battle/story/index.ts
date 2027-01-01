import { awaitUpdate } from '../../app/update.ts';
import { leaveQuietly } from '../../engine/page/boot/leaving.ts';
import { everyFrame } from '../../shared/frame.ts';
import { createLesson } from '../../shared/lesson.ts';
import { createFinish } from './finish.ts';
import { listenKeys } from './keys.ts';
import { describe } from './model.ts';
import { crossOver, enterAtOnce, inviteLink } from './passage.ts';
import { placesAhead } from './places.ts';
import { planeAt } from '../round.ts';
import { campPlace, chooseScreen, FALL, isCard, lookAt, wayBack } from './rules.ts';
import { createScreen } from './screen.ts';
import { createWatch } from './watch.ts';
import type { Game } from '../../engine/page/boot/startup/game-object.ts';
import type { Link } from '../../net/link.ts';
import type { Peers } from '../../net/peers.ts';
import type { Phase, Reason, ServerMessage } from '../../net/protocol.ts';
import type { Health } from '../../player/health.ts';
import type { Point } from '../../shared/point.ts';
import type { BattleRound, PlanePlace } from '../round.ts';
import type { ActionName, Killer } from './model.ts';
import type { ScreenName } from './rules.ts';

interface StoryParts {
  round: BattleRound;
  net: { link?: Pick<Link, 'ready' | 'vote' | 'again' | 'finish'> | null; peers: Pick<Peers, 'marks' | 'name'> };
  now: () => number;
  weapon?: { reset?: () => void } | null;
  health: { state: Pick<Health['state'], 'dead' | 'out' | 'cause'>; reset?: () => void };
}

/** что было с игроком в этом бою; моменты времени по часам страницы */
interface OwnBattle {
  phase: Phase | null;
  voted: boolean;
  jumped: boolean;
  plane: PlanePlace | null;
  kills: number;
  rival: Killer | null;
  cause: string;
  killer: number;
  placedAt: number;
  watching: boolean;
  /** камера уже у того, за кем смотрит */
  riding: boolean;
}

interface StoryState extends OwnBattle {
  seeking: boolean;
  refused: Reason | null;
  silentSince: number;
  invited: string;
  screen: ScreenName | '';
}

const BEHIND_PLANE = { distance: 26, up: 7 };
const INVITED_TIME = 2500;
const SALUTE = 20;

const touch = () => matchMedia('(pointer:coarse)').matches;
const isEntered = () => document.body.classList.contains('play');

/** Ход боя для игрока: сбор, прыжок, выбывание, наблюдение и победа. */
export const startStory = (game: Game, { round, net, now, weapon, health }: StoryParts) => {
  const { peers } = net;
  const watch = createWatch({ peers, isOut: round.isOut, ground: (x, y) => game.ground(x, y, 0) });
  const jumping = createLesson('jump');
  const lives = new Map<number, number>();
  const fresh = (): OwnBattle => ({ phase: null, voted: false, jumped: false, plane: null, kills: 0, rival: null, cause: '', killer: 0, placedAt: 0, watching: false, riding: false });
  const state: StoryState = { ...fresh(), seeking: true, refused: null, silentSince: 0, invited: '', screen: '' };

  const lock = () => touch() || document.getElementById('c')!.requestPointerLock?.()?.catch?.(() => {});
  const freeCursor = () => {
    document.body.classList.remove('menu');
    document.getElementById('top')!.classList.remove('m');
    if (document.querySelector('#map.on')) game.toggleMap(false);
    if (document.pointerLockElement) document.exitPointerLock();
  };

  const isBlocked = ({ x, y }: Point) => game.isInsideBuilding(x, y) || game.water(x, y);

  const gather = () => {
    weapon?.reset?.();
    health.reset?.();
    const { camp } = round.data!;
    const wanted = campPlace(camp, round.own, isBlocked);
    game.jump(wanted.x, wanted.y, () => {
      if (round.phase !== 'gathering') return;
      if (game.mode !== 'walk') game.setMode('walk');
      game.placePlayer(wanted.x, wanted.y, lookAt(wanted, camp));
    });
  };

  const boardPlane = () => {
    Object.assign(state, { jumped: false, plane: round.plane(now()) });
    game.ride(() => (state.plane ? { ...state.plane, ...BEHIND_PLANE } : null));
  };

  const leap = () => {
    if (state.jumped || !state.plane) return;
    state.jumped = true;
    game.keys.Space = false;
    game.glideFrom({ ...state.plane, yaw: game.player.yaw, isOpen: false });
  };

  /** Кто проспал весь полёт в свёрнутой вкладке, прыгает в его конце. */
  const leapLate = () => {
    if (round.phase !== 'fight' || round.result || game.mode !== 'plane') return;
    state.plane = planeAt(round.data!.flight, now());
    leap();
  };

  const begin: Record<Phase, () => unknown> = {
    gathering: gather,
    flight: boardPlane,
    fight: () => leapLate(),
    over: () => round.winner && game.playSalute(SALUTE),
  };

  const receive = (message: ServerMessage) => {
    if (message.type === 'refused') {
      state.refused = message.reason;
      if (message.reason === 'version') awaitUpdate(actions.reload);
    } else if (message.type === 'welcome' && message.back) Object.assign(state, { seeking: false, refused: null });
    else if (message.type === 'welcome') {
      Object.assign(state, fresh(), { seeking: false, refused: null });
      lives.clear();
      watch.forget();
    } else if (message.type === 'round' && message.phase !== state.phase) {
      state.phase = message.phase;
      game.keepPlaces(placesAhead(message));
      begin[message.phase]();
    } else if (message.type === 'snapshot') for (const { id, health: left } of message.neighbors) lives.set(id, left);
    else if (message.type === 'died') {
      const alone = !message.by || message.by === message.id;
      watch.note({ id: message.id, by: alone ? 0 : message.by });
      if (!alone && message.by === round.own) state.kills++;
      if (message.id === round.own && !alone) Object.assign(state, { killer: message.by, rival: { name: peers.name(message.by), weapon: message.weapon } });
    } else if (message.type === 'placed' && message.id === round.own) state.placedAt = performance.now();
  };

  const rideAlong = () => {
    state.riding = true;
    game.ride(watch.place);
  };
  const turnWatch = (side: number) => {
    const { target } = watch;
    watch.turn(side);
    if (watch.target !== target) rideAlong();
  };

  const actions: Record<ActionName, () => unknown> = {
    vote() {
      state.voted = !state.voted;
      net.link!.vote(state.voted);
    },
    async invite() {
      const url = inviteLink(location.href);
      try {
        if (touch() && navigator.share) return void (await navigator.share({ title: document.title, url }));
        await navigator.clipboard.writeText(url);
        state.invited = 'Ссылка скопирована';
      } catch (error) {
        if ((error as Error).name === 'AbortError') return;
        state.invited = 'Скопируй адрес страницы';
      }
      setTimeout(() => (state.invited = ''), INVITED_TIME);
    },
    again() {
      Object.assign(state, { seeking: true, silentSince: 0 });
      net.link!.again();
      lock();
    },
    watch() {
      state.watching = true;
      lock();
    },
    previous: () => turnWatch(-1),
    next: () => turnWatch(1),
    leave: crossOver,
    reload() {
      enterAtOnce();
      leaveQuietly(() => location.reload());
    },
  };
  const page = createScreen(actions);
  const finish = createFinish(() => net.link?.finish());

  const keys: Record<string, Record<string, () => unknown>> = {
    gathering: { Enter: actions.vote, KeyI: actions.invite },
    plane: { Space: () => {
      jumping.learn();
      leap();
    } },
    air: { Space: () => game.toggleGlider() },
    fight: { Space: () => game.openGlider() },
    victory: { Enter: actions.again },
    over: { Enter: actions.again },
    defeat: { Enter: actions.again, Space: actions.watch },
    watch: { Enter: actions.again, KeyA: actions.previous, KeyD: actions.next, ArrowLeft: actions.previous, ArrowRight: actions.next },
    outdated: { Enter: actions.reload },
  };
  const SILENT = new Set(['Enter', 'Slash']);
  listenKeys((code: string, repeat: boolean) => {
    if (!isEntered() || document.body.matches('.menu,.gpon')) return false;
    const action = keys[state.screen]?.[code];
    const passed = action && !repeat && action() === false;
    return (Boolean(action) && !passed) || SILENT.has(code);
  });
  document.getElementById('jump')!.addEventListener('pointerdown', () => {
    if (state.screen === 'plane') leap();
    else if (state.screen === 'air') game.toggleGlider();
    else if (state.screen === 'fight') game.openGlider();
  });

  const spectate = (time: number) => {
    const { target } = watch;
    if (target) watch.step(time);
    else watch.begin(state.killer, game.player);
    if (watch.target !== target || !state.riding) rideAlong();
  };

  const flyAlong = () => {
    if (round.phase !== 'flight') return leapLate();
    state.plane = round.plane(now());
    if (now() >= round.data!.flight.until) leap();
  };

  const change = (screen: ScreenName) => {
    if (isCard(screen) && !isCard(state.screen)) freeCursor();
    state.screen = screen;
    page.enter(screen);
  };

  everyFrame((time: number) => {
    if (!isEntered()) return;
    const ready = Boolean(net.link?.ready);
    if (ready || !net.link) state.silentSince = time;
    else state.silentSince ||= time;
    if (ready) flyAlong();
    const { phase, result, data } = round;
    const falling = health.state.dead > 0 || (!health.state.out && performance.now() - state.placedAt < FALL);
    const screen = chooseScreen({ ...state, ready, phase, result, falling, waited: time - state.silentSince, mode: game.mode });
    if (screen !== state.screen) change(screen);
    finish.show(ready && (phase === 'flight' || phase === 'fight'));
    if (ready && result && result.place > 1 && screen !== 'fall') spectate(time);
    const { target } = watch;
    page.show(describe(screen, {
      data, result, now: now(),
      kills: result?.kills ?? state.kills,
      winner: round.winner ? peers.name(round.winner) || 'другой игрок' : '',
      rival: state.rival,
      cause: health.state.cause,
      voted: state.voted,
      invited: state.invited,
      touch: touch(),
      above: game.glider?.above,
      isOpen: game.glider?.isOpen ?? true,
      canGlide: screen === 'fight' && game.canOpenGlider,
      canJump: jumping.learned,
      back: !result && round.isOutside(game.player, now()) && wayBack(game.player, round.circle(now())!),
      watched: target ? { name: peers.name(target), health: lives.get(target) ?? 100, many: watch.count > 1 } : null,
    }));
  });

  return { receive };
};
