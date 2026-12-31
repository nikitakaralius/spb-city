import { toClip } from '../../shared/clip.ts';
import type { Game } from '../../engine/page/boot/startup/game-object.ts';
import type { Ballistics } from '../../world/ballistics.ts';
import type { Running } from './slide.ts';

const RANGE = 55;
const LIMIT = 29;
const EYES = 1.72;
/** Стены для пешего бесконечно высокие, поэтому над крышей летят уже в режиме крыш. */
const AHEAD = 1;
const LOWEST_ROOF = 3;
const { hypot, min, max, sin, cos } = Math;

export const recovery = (metres: number, battle = false) =>
  battle ? min(12, 6 + metres * 0.12) : min(5, 1.5 + metres * 0.07);

// Натяжение меняет только радиальную скорость. Поперечная остаётся для дуги.
export function pull(v: number[], delta: number[], reel: number, dt: number) {
  const distance = hypot(...delta);
  if (!distance) return v;
  const n = delta.map(d => d / distance);
  const radial = v.reduce((sum, speed, i) => sum + speed * n[i], 0);
  const impulse = max(0, min(43 * dt, reel - radial));
  const next = v.map((speed, i) => speed + n[i] * impulse);
  const scale = min(1, LIMIT / hypot(...next));
  return next.map(speed => speed * scale);
}

export function createGrapple(game: Game, world: Pick<Ballistics, 'trace'>, enabled: () => boolean, battle = false, tell: (anchor: number[] | null) => void = () => {}) {
  const p = game.player;
  let anchor: number[] | null = null;
  let age = 0, path = 0, ready = 0, coast = false, zoom = 0, lean = 0;
  let checkAt = 0;
  let movable = false;
  let groundLaunch = false, closing = false;
  let aimX = 0, aimY = 0;
  let last = [0, 0, 0];
  const position = () => [p.x, p.y, p.eyeHeight];
  const usable = () => enabled() && !document.body.matches('.out');
  const airborne = () => game.mode === 'roof' ? game.roofWalker.air : !!p.air;
  let roofVelocity: number[] | null = null;
  let velocity = [0, 0];
  /** Движок при выходе на крышу отпускает клавиши и опускает взгляд, а игрок в полёте этого не просил. */
  const enterRoof = (x: number, y: number, roof: number) => {
    const { pitch } = p;
    const keys = { ...game.keys };
    game.roofIn(x, y, [x, y, roof]);
    Object.assign(game.keys, keys);
    p.pitch = pitch;
  };
  const flyOverRoof = () => {
    const speed = hypot(...velocity);
    if (speed < 0.2) return;
    const roof = game.roofWalker.surfaceHeight(p.x + (velocity[0] / speed) * AHEAD, p.y + (velocity[1] / speed) * AHEAD, 1);
    if (roof < LOWEST_ROOF || p.eyeHeight - EYES < roof) return;
    const { x, y, eyeHeight, verticalSpeed } = p;
    p.air = false;
    enterRoof(x, y, roof);
    Object.assign(p, { eyeHeight, verticalSpeed, cameraHeight: eyeHeight });
    game.roofWalker.air = game.roofWalker.isJumping = true;
    roofVelocity = velocity;
  };
  const release = () => {
    if (!anchor) return;
    ready = performance.now() + recovery(path, battle) * 1000;
    anchor = null;
    tell(null);
    coast = airborne();
  };
  const cancel = () => {
    release();
    coast = false;
    roofVelocity = null;
  };
  const fire = () => {
    if (anchor) return release();
    if (performance.now() < ready) return;
    const m = game.camera.matrixWorld.elements;
    const hit = world.trace(m.slice(12, 15), [-m[8], -m[9], -m[10]], RANGE);
    if (!hit.surface || (hit.surface !== 'ground' && hit.distance < 3)) {
      game.say('Наведи на поверхность в пределах 55 м');
      return;
    }
    movable = hit.surface === 'metal' || hit.surface === 'prop' || hit.surface === 'person';
    anchor = hit.point;
    tell(anchor);
    aimX = anchor[0] - p.x;
    aimY = -anchor[2] - p.y;
    closing = false;
    groundLaunch = !airborne() && hit.surface === 'ground' && anchor[1] <= p.eyeHeight;
    age = path = 0;
    checkAt = 0.1;
    last = position();
    coast = false;
  };
  addEventListener('keydown', e => {
    if (e.repeat || e.ctrlKey || e.metaKey || e.altKey || !usable() ||
        (e.target as Element).closest?.('input,textarea,[contenteditable]')) return;
    if (e.code === 'KeyQ') fire();
    if (e.code === 'Space' && anchor) {
      e.preventDefault();
      e.stopImmediatePropagation();
      release();
    }
  }, true);
  addEventListener('blur', cancel);

  const rope = document.createElement('div');
  const meter = document.createElement('div');
  rope.style.cssText = 'position:fixed;left:65%;top:100%;height:3px;background:#ffc56b;box-shadow:0 0 0 1px #201709;transform-origin:left center';
  meter.style.cssText = 'position:fixed;left:50%;top:55%;transform:translateX(-50%);color:#fff;font:bold 12px system-ui;text-shadow:0 1px 3px #000;background:#132030aa;padding:3px 7px;border-radius:6px';
  for (const el of [rope, meter]) {
    el.style.pointerEvents = 'none';
    el.hidden = true;
    document.body.append(el);
  }
  return {
    landed() {
      if (anchor && anchor[1] <= p.g + 1.72) cancel();
    },
    cancel,
    frame(dt: number) {
      if (!usable()) cancel();
      // На карнизе передаём управление штатному режиму крыш между кадрами ходьбы.
      if (game.mode === 'walk' && anchor && p.verticalSpeed > 0 && hypot(anchor[0] - p.x, anchor[2] + p.y) < 1.4) {
        const x = anchor[0] + (anchor[0] - p.x) * 0.6;
        const y = -anchor[2] + (-anchor[2] - p.y) * 0.6;
        const roof = game.roofWalker.surfaceHeight(x, y, 1);
        if (roof > 3 && roof >= p.eyeHeight - 1.8 && roof <= p.eyeHeight + 1.2) {
          cancel();
          p.air = false;
          enterRoof(x, y, roof);
        }
      }
      if (game.mode === 'walk' && p.air && (anchor || coast)) flyOverRoof();
      const remaining = (ready - performance.now()) / 1000;
      meter.hidden = !usable() || (!anchor && remaining <= 0);
      rope.hidden = true;
      if (anchor) {
        const [x, y, , w] = toClip(game.camera, anchor);
        if (w > 0.1) {
          const dx = (x / w - 0.3) * innerWidth / 2;
          const dy = -(1 + y / w) * innerHeight / 2;
          rope.hidden = false;
          rope.style.width = hypot(dx, dy) + 'px';
          rope.style.transform = 'rotate(' + Math.atan2(dy, dx) + 'rad)';
        }
        meter.textContent = 'Q · ' + Math.round(hypot(anchor[0]-p.x, anchor[1]-p.eyeHeight, anchor[2]+p.y)) + ' м';
      } else if (!meter.hidden) meter.textContent = 'Q · ' + remaining.toFixed(1) + ' с';
      if (!anchor && !coast) {
        zoom *= Math.exp(-7 * dt);
        lean *= Math.exp(-7 * dt);
      }
    },
    get zoom() { return zoom; },
    get lean() { return lean; },
    step(dt: number, body: Running) {
      if (!anchor && !coast) return null;
      const roof = game.mode === 'roof';
      const here = position();
      const moved = hypot(...here.map((v, i) => v - last[i]));
      last = here;
      if (!usable() || moved > 5 || (!anchor && !airborne())) {
        cancel();
        return null;
      }
      const side = body.sideInput, forward = body.forwardInput ?? 0;
      const s = sin(p.yaw), c = cos(p.yaw);
      let [vx, vy] = roofVelocity ?? [body.velocityX, body.velocityY];
      roofVelocity = null;
      if (anchor) {
        path += moved;
        const delta = [anchor[0] - p.x, -anchor[2] - p.y, anchor[1] - p.eyeHeight];
        const distance = hypot(...delta);
        // На земле лебёдка разгоняет вдоль улицы, не тянет ноги обратно вниз.
        if (age === 0 && groundLaunch) {
          const range = hypot(aimX, aimY);
          const nx = range > 0.1 ? aimX / range : s;
          const ny = range > 0.1 ? aimY / range : c;
          const boost = max(0, 17 - vx * nx - vy * ny);
          vx += nx * boost;
          vy += ny * boost;
          // Ниже порога урона при возвращении на ту же высоту.
          p.verticalSpeed = 10.4;
        } else if (age === 0 && !airborne()) p.verticalSpeed = 6;
        // Отпускаем до следующего импульса, даже если пролетели сбоку или под точкой.
        const along = delta[0] * aimX + delta[1] * aimY;
        const approach = delta[0] * vx + delta[1] * vy + delta[2] * p.verticalSpeed;
        const passed = (hypot(aimX, aimY) > 0.5 && along <= 0) || (closing && approach <= 0);
        if (approach > distance) closing = true;
        if (roof) game.roofWalker.air = game.roofWalker.isJumping = true;
        else p.air = true;
        age += dt;
        let blocked = false;
        if (age >= checkAt && distance > 2) {
          checkAt = age + 0.1;
          const dir = [delta[0] / distance, delta[2] / distance, -delta[1] / distance];
          const hit = world.trace([p.x, p.eyeHeight, -p.y], dir, distance + (movable ? 0.5 : -0.5), { people: movable });
          blocked = movable ? !hit.surface || Math.abs(hit.distance - distance) > 0.5 : !!hit.surface;
        }
        if (passed || distance < 1.1 || age > (groundLaunch ? 0.35 : 2.6) || blocked) release();
        else {
          // Частично разгружаем трос на пологой траектории. При S действует полная гравитация.
          if (forward >= 0 && delta[2] > 0) p.verticalSpeed += 12 * dt;
          vx += c * side * 23 * dt;
          vy -= s * side * 23 * dt;
          // Лебёдка набирает скорость постепенно. S оставляет свободный маятник.
          const reel = min(1, age * 4) * (forward < 0 ? 0 : forward > 0 ? 25 : 15);
          if (groundLaunch) delta[2] = 0;
          [vx, vy, p.verticalSpeed] = pull([vx, vy, p.verticalSpeed], delta, reel, dt);
        }
      } else {
        const drag = Math.exp(-0.32 * dt);
        vx = vx * drag + (s * forward + c * side) * 5 * dt;
        vy = vy * drag + (c * forward - s * side) * 5 * dt;
      }
      const blend = 1 - Math.exp(-7 * dt);
      zoom += (min(0.11, hypot(vx, vy) * 0.004) - zoom) * blend;
      lean += (side * 0.045 - lean) * blend;
      velocity = [vx, vy];
      if (roof) roofVelocity = velocity;
      return [vx, vy];
    },
  };
}
