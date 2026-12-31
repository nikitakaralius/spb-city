import { crew } from '../engine/page/driving/cabin.ts';
import { createCrew } from './crew.ts';
import { planeTarget } from './plane-target.ts';
import { everyFrame } from '../shared/frame.ts';
import { createCars } from './cars.ts';
import { createCity } from './city.ts';
import { createClock } from './clock.ts';
import { createFight } from './fight.ts';
import { createForce } from './force.ts';
import { createFigures } from './figures.ts';
import { createLabels } from './labels.ts';
import { createLink } from './link.ts';
import { drawPeers } from './map.ts';
import { askNickname } from './nickname.ts';
import { createOfficers } from './officers.ts';
import { createPeers } from './peers.ts';
import { createPilot } from './pilot.ts';
import { createRams } from './rams.ts';
import { createRopes } from './ropes.ts';
import { createRoster } from './roster.ts';
import { createRosterPanel } from './roster-panel.ts';
import { createSecrecy } from './secrecy.ts';
import { createSelf } from './self.ts';
import { isInAir } from '../shared/air-mode.ts';
import { createSlides } from './slides.ts';
import { createStatus } from './status.ts';
import { STYLE } from './style.ts';
import type { Crash } from '../car/crash.ts';
import type { Wreck } from '../car/wrecks.ts';
import type { Kill } from '../kill/reward.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { People } from '../people/index.ts';
import type { Footwork } from '../player/footwork.ts';
import type { Health } from '../player/health.ts';
import type { StandingFigure } from '../shared/stage.ts';
import type { Gun } from '../weapon/index.ts';
import type { Police, PoliceShot } from './fight.ts';
import type { Link } from './link.ts';
import type { Peer } from './peers.ts';
import type { Game as GameKind, Reason, Reply, ServerMessage, Shot, Take, Taken } from './protocol.ts';

export type Net = ReturnType<typeof startNet>;

interface NetState {
  once: boolean;
  refused: Reason | null;
  pings: number;
  pinged: number;
  stars: number;
}

interface NetParts {
  url: string;
  weapon?: Gun | null;
  footwork?: Footwork | null;
  health: Health;
  people: People;
  police: () => Police | null | undefined;
  crash: Crash;
  onStruck: (from: { x: number; y: number }) => void;
  onKill?: (kill: Kill) => void;
  mode?: GameKind;
  onMessage?: (message: ServerMessage) => void;
}

const WHOLE = 100;
const PING_EVERY = 2000;
const QUICK_PINGS = 5;
const QUICK_PAUSE = 250;
const BATTLE_FIGURES = 24;

/** Мультиплеер: рассказывает серверу о своём движении и рисует остальных. Без сервера игра идёт как одиночная. */
export const startNet = (game: Game, { url, weapon, footwork, health, people, police, crash, onStruck, onKill, mode = 'city', onMessage = () => {} }: NetParts) => {
  document.head.append(Object.assign(document.createElement('style'), { textContent: STYLE }));
  const bleed = ({ x, y, height, yaw }: StandingFigure) =>
    people.pools.add({ x: x - Math.sin(yaw) * 1.1, y: height, z: -y + Math.cos(yaw) * 1.1, size: 1.1, delay: 0, grow: 5 });
  const nickname = askNickname();
  const battle = mode === 'battle';
  const [clock, peers, self, status] = [createClock(), createPeers(), createSelf(game, () => (weapon?.usable() && weapon.state.name) || 'empty'), createStatus({ battle })];
  const ropes = createRopes();
  const secrecy = createSecrecy({ battle, peers });
  const [roster, rosterPanel] = [createRoster({ battle, nickname }), createRosterPanel(status.line)];
  const [figures, cars, labels] = [createFigures(game, { onFall: bleed, slots: battle ? BATTLE_FIGURES : undefined }), createCars(game), createLabels(game)];
  const state: NetState = { once: false, refused: null, pings: 0, pinged: 0, stars: 0 };
  let link: Link | null = null;
  const cabin=createCrew(game,(driver,seat,model)=>link?.seat(driver,seat,model));
  let around: Peer[] = [];
  const watchPilot = createPilot(game, () => peers.own);
  let pilot = watchPilot.step(0);
  const send = { shoot: (shot: Shot) => link?.shoot(shot), harm: (left: number) => link?.harm(Math.ceil(left)), reply: (shot: Reply) => link?.reply(shot) };
  const city = createCity({ game, clock, peers, send: (change) => link!.change(change), tell: status.tell });
  const felled = () => {
    fight.felled();
    police()?.accuse('police');
  };
  const officers = createOfficers(game, { onFall: bleed, onKill: felled });
  const force = createForce({ police, send: (list) => link!.police(list) });
  const fight = createFight({ game, weapon, health, peers, figures, cars, officers, police, send, onStruck, onKill });

  const rams = createRams({
    game, crash, health,
    numberOf: (body) => police()?.chase.units.find((unit: { body: Wreck }) => unit.body === body)?.number,
    bodyOf: (number) => police()?.chase.units.find((unit: { number: number }) => unit.number === number)?.body,
    nudge: ({ target, officer }, push) => (officer ? officers.nudge(target, officer, push) : peers.nudge(target, push)),
    send: (blow) => link!.ram(blow),
  });

  const openCrate = ({ column, row, by, until }: Taken, fresh = true) =>
    weapon?.openCrate({ column, row }, until - clock.now(), fresh && by === peers.own);

  const receive = (message: ServerMessage) => {
    if(message.type==='seats'){cabin.update(message.rows);return;}
    if(message.type==='welcome')cabin.welcome(message.id);
    onMessage(message);
    secrecy.receive(message);
    ropes.receive(message, performance.now());
    roster.receive(message);
    if (message.type === 'fired' && !message.quiet) secrecy.heard(message.id, clock.now());
    if (message.type === 'taken') openCrate(message);
    if (message.type === 'pong') clock.learn(message);
    else if (message.type === 'refused') state.refused = message.reason;
    else if (message.type === 'welcome') {
      clock.start(message.time);
      Object.assign(state, { once: true, refused: null, pings: 0, pinged: 0, stars: 0 });
      self.forget();
      if (!message.back) fight.begin();
      const { value } = health.state;
      if (message.back ? !value : value < WHOLE) send.harm(value);
    }
    if (message.type === 'police') officers.receive(message);
    else if (message.type === 'rammed' && message.target === peers.own) rams.receive(message);
    else if (message.type === 'left') officers.forget(message.id);
    (fight.receive as Partial<Record<string, (message: ServerMessage) => void>>)[message.type]?.(message);
    status.tell(peers.receive(message));
    if (message.type === 'welcome') {
      city.enter(message.city);
      message.crates.forEach((crate) => openCrate(crate, false));
    } else if (message.type === 'city') city.receive(message);
  };

  const drop = () => {
    cabin.drop();
    peers.clear();
    roster.clear();
    officers.clear();
    ropes.clear();
  };

  const checkClock = (now: number) => {
    if (now - state.pinged < (state.pings < QUICK_PINGS ? QUICK_PAUSE : PING_EVERY)) return;
    Object.assign(state, { pinged: now, pings: state.pings + 1 });
    link!.ping();
  };

  const report = (now: number) => {
    const motion = self.report(now, clock.now());
    if (motion) link!.move(motion);
  };

  const tellStars = () => {
    const stars = police()?.state.level ?? 0;
    if (stars === state.stars) return;
    state.stars = stars;
    link!.wanted(stars);
  };

  const hearSlides = createSlides(game, (...sound: [number, number]) => footwork?.scrape(...sound));
  const draw = (dt: number) => {
    pilot = watchPilot.step(dt);
    around = peers.step(clock.now(), dt);
    const shown = cabin.visible(around);
    cabin.frame(shown.filter(p=>p.mode==='car'),performance.now());
    const seen = isInAir(pilot.mode) ? [...shown, pilot] : shown;
    figures.show(seen.filter(({ mode }) => mode !== 'car' && mode !== 'jet'), peers.online > 0);
    cars.show(shown.filter(({ mode }) => mode === 'car'));
    hearSlides(shown);
    labels.show(secrecy.open ? shown : []);
    officers.step(clock.now(), dt);
  };

  let previous = performance.now();
  everyFrame((now: number) => {
    const dt = Math.min(0.1, Math.max(0, now - previous) / 1000);
    previous = now;
    if (!link) {
      if (game.mode === 'intro' || !document.body.classList.contains('play')) return;
      link = createLink({ url, name: nickname(), game: mode, onMessage: receive, onClose: drop });
    }
    if (link.ready) {
      checkClock(now);
      if(!crew.riding)report(now);
      tellStars();
      rams.step();
      if (peers.online) force.step(now, clock.now());
      if (mode === 'city') city.step(now);
    }
    draw(dt);
    fight.step(dt);
    status.show({ ...state, kills: fight.kills, people: roster.people, ready: link.ready });
    rosterPanel.show(roster.table, link.ready);
  });

  return {
    peers,
    clock,
    figures,
    /** Связь с сервером или null, пока игрок не вошёл в город. */
    get link() {
      return link;
    },
    targets: () => [
      ...figures.targets().filter(({ id }) => id !== peers.own),
      ...cars.occupants(),
      ...officers.targets(),
      ...around.filter(({ mode, health }) => mode === 'jet' && health).map(planeTarget),
    ],
    rams,
    shot: fight.shot,
    blast: fight.blast,
    /** Просит сервер отдать ящик. Без связи отвечает false. */
    takeCrate(cell: Take) {
      if (!link?.ready) return false;
      link.take(cell);
      return true;
    },
    /** Рассказывает, за что зацепился крюк, null: трос отпущен. */
    rope: (anchor: number[] | null) => link?.rope(anchor ? { held: true, x: anchor[0], y: -anchor[2], height: anchor[1] } : { held: false, x: 0, y: 0, height: 0 }),
    /** Тросы остальных в этом кадре. */
    ropes: () => ropes.lines(around, performance.now()),
    felled: fight.felled,
    replied: (shot: PoliceShot) => peers.online && fight.replied(shot),
    officers: officers.all,
    lights: officers.lights,
    /** Все, кто рядом, в этом кадре, даже те, кто ещё в самолёте. */
    around: () => around,
    /** Игрок уже сдвинулся, а кадр ещё не нарисован: фигура летит ровно там, куда смотрит камера. */
    catchUp() {
      if (!isInAir(pilot.mode)) return;
      Object.assign(pilot, watchPilot.placeNow());
      figures.move(pilot);
    },
    /** Сам игрок в том же виде, что и остальные. */
    pilot: () => pilot,
    hurt: send.harm,
    drawMap: (canvas: CanvasRenderingContext2D, scale: number, edge: number) => drawPeers(canvas, game.player, secrecy.marks(game.player, clock.now()), scale, edge, battle),
  };
};
