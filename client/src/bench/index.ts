import { everyFrame } from '../shared/frame.ts';
import { createReport } from './report.ts';
import { ROUTE_SECONDS, shotAt } from './route.ts';
import { createScreen } from './screen.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { Frame } from './report.ts';

/** Сколько ждать, пока город на месте старта достроится, мс. */
const SETTLE = { least: 3000, most: 25_000 };

const browserOf = ({ userAgent }: Navigator) => userAgent.match(/(YaBrowser|OPR|Edg|Firefox|Chrome|Version)\/[\d]+/g)?.at(-1) ?? userAgent;

/** Зовёт done, когда браузер закончил кадр: вместе со стилями и отрисовкой страницы. */
const createFrameEnd = () => {
  const { port1, port2 } = new MessageChannel();
  let waiting: (() => void) | null = null;
  port1.onmessage = () => waiting?.();
  return (done: () => void) => {
    waiting = done;
    port2.postMessage(0);
  };
};

/** Минутный пролёт по одному и тому же пути: в конце видно, сколько кадров в секунду тянет этот компьютер. */
export const startBench = (game: Game) => {
  const screen = createScreen();
  const start = document.getElementById('start')!;
  const atFrameEnd = createFrameEnd();
  const frames: Frame[] = [];
  let step: (now: number) => void;
  let loading = 0;
  let last = 0;

  const show = (seconds: number) => {
    const { leg, x, y, height, yaw, pitch } = shotAt(seconds);
    const eyeHeight = (game.ground(x, y, 30) ?? 0) + height;
    Object.assign(game.player, { x, y, yaw, pitch, eyeHeight, cameraHeight: eyeHeight, verticalSpeed: 0 });
    return leg;
  };

  const finish = () => {
    const { qual, scale } = game.qualityState;
    step = () => {};
    screen.finish(createReport(frames, {
      build: document.documentElement.dataset.build ?? '',
      gpu: game.renderer.gpuName,
      screen: `${innerWidth} на ${innerHeight}, плотность ${devicePixelRatio}`,
      browser: browserOf(navigator),
      quality: qual, sharpness: scale, loading,
    }));
  };

  const fly = (from: number) => (now: number) => {
    const seconds = (now - from) / 1000;
    if (seconds > ROUTE_SECONDS) return finish();
    const leg = show(seconds);
    screen.say(`Меряю, осталось ${Math.ceil(ROUTE_SECONDS - seconds)} с. Не трогай и не сворачивай`);
    const time = now - last;
    last = now;
    if (time > 0) atFrameEnd(() => frames.push({ leg, time, work: performance.now() - now }));
  };

  const settle = (from: number) => (now: number) => {
    show(0);
    screen.say('Готовлю город к замеру');
    const waited = now - from;
    if (waited < SETTLE.least || (game.left && waited < SETTLE.most)) return;
    last = now;
    step = fly(now);
  };

  const enter = (now: number) => {
    if (start.classList.contains('ready') && !start.classList.contains('off')) {
      loading = now / 1000;
      document.getElementById('go')!.click();
    }
    if (game.mode === 'intro' || game.JP) return;
    const { x, y, height } = shotAt(0);
    game.placePlayer(x, y, 0, height);
    step = settle(now);
  };

  step = enter;
  everyFrame((now) => step(now));
};
