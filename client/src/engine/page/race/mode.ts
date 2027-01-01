import { cityEnabled } from '../../shared/driving/enabled.ts';

export interface GridSlot { x: number; y: number; yaw: number; height: number }
export interface RaceTraffic {
  x: number; y: number; yaw: number; seed: number; round: number;
  goal: {x:number; y:number; radius:number};
  pilots: { x:number; y:number; g:number; a:number; speed:number; sideSpeed:number }[];
  elapsed(): number;
}

export function roomCode(search = '') {
  const params = new URLSearchParams(search);
  const value = params.get('race');
  // Existing game modes own their URLs, even if a stale race code is present.
  return !params.has('battle') && /^[A-Z0-9]{3,8}$/.test(value ?? '') ? value : null;
}

type Painter = (context: CanvasRenderingContext2D, a:number, b:number, c:number, d:number) => void;

export const room = cityEnabled ? roomCode(globalThis.location?.search) : null;
export const race: {
  enabled: boolean;
  driving: boolean;
  traffic: RaceTraffic | null;
  map?: {readonly active:boolean; mini(paint: Painter, options: CanvasRenderingContext2DSettings): void};
} = {enabled: !!room, driving: false, traffic: null};

export const gridJump = Symbol('server grid');

export function allowMotion(mode: string) {
  return !race.enabled || (race.driving && mode === 'car');
}

export function raceUrl(href: string, code: string | null) {
  const url = new URL(href);
  for (const key of ['at','m','n','fl','b','car','race','battle','hurry']) url.searchParams.delete(key);
  if (code) url.searchParams.set('race', code);
  return url.href;
}

export const blockedHotkey = (code: string) => /^(Key[MZFGBKNUYTRH]|Slash|Enter|Backspace)$/.test(code);
