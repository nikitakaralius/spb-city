import type { Game } from '../../src/engine/page/boot/startup/game-object.ts';

/** вызов звука, частиц и смены режима: имя и что передали */
export type LogEntry = [name: string, ...args: unknown[]];

/** игра, которой тест может подменить любое поле */
export type GameDouble = { -readonly [Field in keyof Game]: Game[Field] } & { log: LogEntry[] };

/** Поддельная игра: ровная земля без домов и машин. Лишнее переопределяется через overrides, вызовы звука и частиц пишутся в журнал. */
export const createGame = (overrides: object = {}): GameDouble => {
  const log: LogEntry[] = [];
  const record = (name: string) => (...args: unknown[]) => void log.push([name, ...args]);
  const uniform = (value: unknown) => ({ value });
  const [near, far, fov, aspect] = [0.1, 1000, (60 * Math.PI) / 180, 16 / 9];
  const zoom = 1 / Math.tan(fov / 2);
  const game: GameDouble = {
    log,
    mode: 'walk',
    player: { x: 0, y: 0, eyeHeight: 1.72, g: 0, yaw: 0, pitch: 0, bobPhase: 0, air: false },
    camera: {
      fov: 60,
      matrixWorld: { elements: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1.72, 0, 1] },
      projectionMatrix: { elements: [zoom / aspect, 0, 0, 0, 0, zoom, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0] },
    },
    sharedUniforms: { uTime: uniform(100), uWet: uniform(0), uWinter: uniform(0), uSun: uniform({ x: 0.4, y: 0.8, z: 0.45 }) },
    getConditions: { sun: [3, 2.8, 2.4], top: [0.3, 0.45, 0.7], bottom: [0.25, 0.22, 0.2] },
    waterLevel: -1.5,
    cars: [],
    still: [],
    people: [],
    keys: {},
    looseProps: { physics: { bodies: [] } },
    carTraffic: { kill: record('TF.kill') },
    roofWalker: { H: () => -1, surfaceHeight: () => -1 },
    citySound: { on: true, audioContext: null, out: null, hit: record('SN.hit') },
    particles: { emit: record('DB.emit'), splash: record('DB.splash') },
    ground: () => 0,
    water: () => false,
    isInsideBuilding: () => false,
    inSol: () => false,
    collideWithParkedCars: (fromX: number, fromY: number, x: number, y: number) => [x, y],
    freeAt: (x: number, y: number) => [x, y],
    streetAt: () => 'Невский проспект',
    placePlayer: record('tp'),
    keepPlaces: record('keepPlaces'),
    setMode(mode: GameDouble['mode']) {
      log.push(['setMode', mode]);
      game.mode = mode;
    },
    ...overrides,
  } as unknown as GameDouble;
  return game;
};
