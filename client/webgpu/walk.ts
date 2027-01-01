import type { Pose } from './game.ts';

const SPEED = { walk: 8, fast: 40 };
const TURN = 0.0025;
const LIMITS = { low: 2, high: 400, pitch: 1.5 };
const MOVES: Record<string, [forward: number, right: number, up: number]> = {
  KeyW: [1, 0, 0], ArrowUp: [1, 0, 0], KeyS: [-1, 0, 0], ArrowDown: [-1, 0, 0],
  KeyA: [0, -1, 0], ArrowLeft: [0, -1, 0], KeyD: [0, 1, 0], ArrowRight: [0, 1, 0],
  Space: [0, 0, 1], KeyC: [0, 0, -1],
};

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** Сдвигает камеру за прошедшие секунды по нажатым клавишам. */
export const moveBy = (pose: Pose, pressed: Set<string>, seconds: number): Pose => {
  const distance = (pressed.has('ShiftLeft') || pressed.has('ShiftRight') ? SPEED.fast : SPEED.walk) * seconds;
  const moves = [...pressed].map((key) => MOVES[key] ?? [0, 0, 0]);
  const [forward, right, up] = [0, 1, 2].map((axis) => moves.reduce((sum, move) => sum + move[axis]!, 0)) as [number, number, number];
  const [sin, cos] = [Math.sin(pose.yaw), Math.cos(pose.yaw)];
  return {
    ...pose,
    x: pose.x + (sin * forward + cos * right) * distance,
    y: pose.y + (cos * forward - sin * right) * distance,
    height: clamp(pose.height + up * distance, LIMITS.low, LIMITS.high),
  };
};

/** Свободная камера: клавиши двигают, зажатая мышь или палец поворачивает. */
export const createWalk = (canvas: HTMLCanvasElement, start: Pose) => {
  let pose = start;
  const pressed = new Set<string>();
  addEventListener('keydown', (event) => {
    if (event.code in MOVES && event.target === canvas) event.preventDefault();
    pressed.add(event.code);
  });
  addEventListener('keyup', ({ code }) => pressed.delete(code));
  addEventListener('blur', () => pressed.clear());
  canvas.addEventListener('pointerdown', ({ pointerId }) => canvas.setPointerCapture(pointerId));
  canvas.addEventListener('pointermove', ({ buttons, movementX, movementY }) => {
    if (!buttons) return;
    pose = { ...pose, yaw: pose.yaw - movementX * TURN, pitch: clamp(pose.pitch + movementY * TURN, -LIMITS.pitch, LIMITS.pitch) };
  });
  return (seconds: number) => (pose = moveBy(pose, pressed, seconds));
};
