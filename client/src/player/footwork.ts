import { createGrapple } from './footwork/grapple.ts';
import type { Ballistics } from '../world/ballistics.ts';
import { crew } from '../engine/page/driving/cabin.ts';
import { createFollower } from '../shared/follower.ts';
import { everyFrame } from '../shared/frame.ts';
import { clamp } from '../shared/math.ts';
import { ENGINE_RUN, RUN } from '../shared/run.ts';
import { LOWERED } from '../shared/stance.ts';
import { createDust } from './footwork/dust.ts';
import { createSlide, FAST_ENOUGH } from './footwork/slide.ts';
import { createSlideSound } from './footwork/sound.ts';
import { createStamina } from './footwork/stamina.ts';
import { createStaminaBar } from './footwork/stamina-bar.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { Stance } from '../net/protocol.ts';
import type { Running } from './footwork/slide.ts';

export type Footwork = ReturnType<typeof createFootwork>;

/** самокат под игроком: go даёт новую скорость [x, y], lean это наклон в повороте, leave сходит */
export interface Ride {
  go: (body: Running, yaw: number, dt: number) => number[];
  readonly lean: number;
  leave: () => void;
}

const KEY = 'KeyC';
const CROUCH_PACE = 0.55;
/** Нажатие в прыжке ждёт приземления столько секунд. */
const PATIENCE = 0.7;
const VIEW = { roll: 0.055, pitch: 0.02, zoom: 0.09 };
/** Как бег виден в бою: обзор шире, взгляд качается в такт шагам. */
const RUSH = { from: 4.5, to: 8.5, zoom: 0.1, roll: 0.007, pitch: 0.004 };
const RIDE_ROLL = 0.35;
const LONGEST_FRAME = 0.05;
/** Медленнее этой доли бега сил не тратит: упёрся в стену или стоит. */
const LEAST_EFFORT = 0.6;
const FASTEST_EFFORT = 1.3;
const MODES = new Set(['walk', 'roof']);

const isTyped = (event: KeyboardEvent) => event.metaKey || event.altKey || event.ctrlKey || (event.target as Element).matches?.('input');

/** Присед и подкат. Движок каждый кадр спрашивает step, куда и как быстро двигать игрока. */
export const createFootwork = (game: Game, { battle = false } = {}) => {
  const [low, sliding, rush] = [createFollower(), createFollower(), createFollower()];
  const slide = createSlide({ battle });
  const raiseDust = createDust(game);
  const sound = createSlideSound(game);
  const stamina = createStamina();
  const bar = createStaminaBar({ battle });
  const runSpeed = RUN[battle ? 'battle' : 'city'].run * ENGINE_RUN;
  let runs = false;
  let agility = 1;
  let from: { x: number; y: number } | null = null;
  let hush: () => void = () => {};
  let stance: Stance = 'stand';
  let ride: Ride | null = null;
  let [asked, wantsRun, speed, side] = [0, false, 0, 1];

  let landingWindow = 0;
  let slideVelocity: number[] | null = null;
  const stand = () => {
    landingWindow = 0;
    slideVelocity = null;
    if (stance === 'slide') hush();
    stance = 'stand';
    ride = null;
  };
  const able = () => MODES.has(game.mode) && !game.player.swim && !document.body.matches('.menu, .dead');

  /** Меню с самоката не сбрасывает, а вода, смерть и чужой транспорт сбрасывают. */
  const canRide = () => game.mode === 'walk' && !game.player.swim && !document.body.matches('.dead, .out');

  /** Пассажир машины тоже числится пешим, но с сиденья крюком не стреляют. */
  const canGrapple = () => able() && !crew.riding && stance === 'stand' && (!battle || document.body.matches('.br-fight'));

  const press = () => {
    if (!able()) return;
    if (ride) return ride.leave();
    if (stance !== 'stand') stand();
    else if (canGrapple() && (game.mode === 'roof' ? game.roofWalker.air : game.player.air)) landingWindow = PATIENCE;
    else if (game.mode === 'walk' && speed > FAST_ENOUGH) asked = PATIENCE;
    else stance = 'crouch';
  };

  addEventListener('keydown', (event) => {
    if (event.code === KEY && !event.repeat && !isTyped(event)) press();
  });

  const begin = (body: Running) => {
    stance = 'slide';
    asked = 0;
    stamina.spend('slide');
    side = body.sideInput > 0 ? -1 : 1;
    hush = sound.play();
    return slide.start(body);
  };

  const settle = () => {
    slideVelocity = null;
    hush();
    stance = wantsRun ? 'stand' : 'crouch';
    return null;
  };

  /** Как быстро игрок бежит, в долях обычного бега. Считается по пути, поэтому годится и для крыш. */
  const effortOf = (dt: number) => {
    const { x, y } = game.player;
    const pace = from && dt ? Math.hypot(x - from.x, y - from.y) / dt / (runSpeed * agility) : 0;
    from = { x, y };
    return runs && pace > LEAST_EFFORT ? Math.min(pace, FASTEST_EFFORT) : 0;
  };

  const tire = (dt: number) => {
    const effort = effortOf(dt);
    if (document.body.matches('.dead, .out') || game.mode === 'car') stamina.reset();
    else stamina.step(effort, dt);
    runs = false;
    bar.show(stamina, able());
  };

  let grapple: ReturnType<typeof createGrapple> | undefined;
  const frame = (dt: number) => {
    grapple?.frame(dt);
    tire(dt);
    if (ride ? !canRide() : !able()) {
      stand();
      [asked, speed] = [0, 0];
    }
    sound.prepare();
    low.step(LOWERED[stance], dt);
    sliding.step(Number(stance === 'slide'), dt);
    rush.step(battle && (stance === 'stand' || ride) && !game.player.air ? clamp((speed - RUSH.from) / (RUSH.to - RUSH.from), 0, 1) : 0, dt);
    Object.assign(game.player, { stance, lowered: low.value });
  };

  let previous = performance.now();
  everyFrame((now: number) => {
    frame(Math.min(LONGEST_FRAME, Math.max(0, now - previous) / 1000));
    previous = now;
  });

  return {
    press,
    // Решаем до начисления урона, уже после столкновений со стенами.
    land(impact: number, vx: number, vy: number) {
      grapple?.landed();
      const requested = landingWindow > 0;
      landingWindow = 0;
      if (!requested || !canGrapple()) return false;
      const horizontal = Math.hypot(vx, vy);
      if (horizontal <= FAST_ENOUGH && impact < 8) {
        stance = 'crouch';
        return false;
      }
      grapple?.cancel();
      // При отвесном падении часть импульса уходит в движение по взгляду.
      const pace = Math.min(12, impact * 0.8);
      slideVelocity = begin({
        velocityX: horizontal > FAST_ENOUGH ? vx : Math.sin(game.player.yaw) * pace,
        velocityY: horizontal > FAST_ENOUGH ? vy : Math.cos(game.player.yaw) * pace,
        sideInput: 0,
      });
      return true;
    },
    roofCarry(dt: number, forwardInput: number, sideInput: number) {
      landingWindow = Math.max(0, landingWindow - dt);
      if (stance === 'slide' && slideVelocity) {
        const [velocityX, velocityY] = slideVelocity;
        slideVelocity = slide.glide({ velocityX, velocityY, sideInput, air: game.roofWalker.air }, dt);
        return slideVelocity ?? settle();
      }
      return grapple?.step(dt, { velocityX: 0, velocityY: 0, forwardInput, sideInput }) ?? null;
    },
    connectGrapple(world: Pick<Ballistics, 'trace'>, tell?: (anchor: number[] | null) => void) {
      grapple = createGrapple(game, world, canGrapple, battle, tell);
    },
    /** Звук чужого подката. */
    scrape: sound.play,
    /** Есть ли сейчас чем приседать: пешком на ногах, жив, меню закрыто. */
    get able() {
      return able();
    },
    get stance() {
      return stance;
    },
    /** Насколько присел и насколько скользит, от 0 до 1. */
    get crouched() {
      return clamp(low.value / LOWERED.crouch, 0, 1);
    },
    get sliding() {
      return sliding.value;
    },
    get lowered() {
      return low.value;
    },
    /** Встаёт на самокат: дальше скоростью управляет он. Отвечает, получилось ли. */
    mount(next: Ride) {
      if (!able() || !canRide()) return false;
      stand();
      [stance, ride, asked] = ['ride', next, 0];
      return true;
    },
    dismount() {
      if (ride) stand();
    },
    /** Можно ли бежать. Нажатый бег поднимает из приседа. load: скорость бега с этим оружием, силы тратятся одинаково с любым. */
    run(wanted: unknown, load = 1) {
      agility = load;
      const pressed = wanted && !wantsRun;
      wantsRun = Boolean(wanted);
      if (pressed && stance === 'crouch') stand();
      runs = wantsRun && stance === 'stand' && !stamina.tired;
      return runs;
    },
    /** Прыжок: из приседа игрок сначала встаёт, из подката прыгает, не теряя скорости. */
    jump() {
      if (ride) return true;
      const free = stance !== 'crouch';
      stand();
      if (free) stamina.spend('jump');
      return free;
    },
    /** Новая скорость [x, y] в подкате и на самокате, иначе null. */
    step(dt: number, body: Running) {
      landingWindow = Math.max(0, landingWindow - dt);
      if (slideVelocity && stance === 'slide') {
        const velocity = slideVelocity;
        slideVelocity = null;
        return velocity;
      }
      speed = Math.hypot(body.velocityX, body.velocityY);
      const swing = grapple?.step(dt, body);
      if (swing) return swing;
      if (ride) return ride.go(body, game.player.yaw, dt);
      asked = Math.max(0, asked - dt);
      if (stance === 'slide') {
        const velocity = slide.glide(body, dt);
        if (velocity && !body.air) raiseDust(dt, velocity);
        return velocity ?? settle();
      }
      slide.rest(dt);
      if (!asked || body.air) return null;
      if (speed > FAST_ENOUGH) return begin(body);
      asked = 0;
      stance = 'crouch';
      return null;
    },
    get pace() {
      return stance === 'crouch' ? CROUCH_PACE : 1;
    },
    view([pitch, yaw, roll]: number[], camera: { fov: number }) {
      const phase = game.player.bobPhase || 0;
      camera.fov *= (1 + (grapple?.zoom ?? 0)) * (1 + VIEW.zoom * sliding.value) * (1 + RUSH.zoom * rush.value);
      return [
        pitch + VIEW.pitch * sliding.value + RUSH.pitch * Math.cos(phase * 2) * rush.value,
        yaw,
        roll + (grapple?.lean ?? 0) + VIEW.roll * side * sliding.value + RUSH.roll * Math.sin(phase) * rush.value - RIDE_ROLL * (ride?.lean ?? 0),
      ];
    },
  };
};
