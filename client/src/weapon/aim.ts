import { clamp, mix } from '../shared/math.ts';
import { smooth } from '../shared/smoothing.ts';
import type { WeaponName } from './catalog.ts';

/** светящаяся метка: размер, доля точки, есть ли кольцо */
export interface Reticle {
  size: number;
  dot: number;
  ring: number;
}

/** окуляр оптики, etched: сетка с делениями */
export interface Lens {
  radius: number;
  etched: boolean;
}

/** прицеливание: где мушка, окно прицела, расстояние до глаза, секунд на вскидку, приближение */
export interface AimView {
  sight: number[];
  window: number[];
  distance: number;
  time: number;
  zoom: number;
  kick: number;
  reticle?: Reticle | null;
  lens?: Lens;
}

export { mix };

export const VIEWS: Record<WeaponName, AimView> = {
  pistol: { sight: [0, 0.0465, 0.028], window: [0.0062, 0.0042], distance: 0.14, time: 0.16, zoom: 0.18, kick: 0.24, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  rifle: { sight: [0, 0.068, 0.059], window: [0.0105, 0.0095], distance: 0.15, time: 0.2, zoom: 0.32, kick: 0.4, reticle: { size: 0.0044, dot: 0.12, ring: 1 } },
  shotgun: { sight: [0, 0.0565, 0.082], window: [0.0062, 0.0042], distance: 0.14, time: 0.22, zoom: 0.18, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  beretta: { sight: [0, 0.0465, 0.022], window: [0.0062, 0.0042], distance: 0.14, time: 0.17, zoom: 0.2, kick: 0.24, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  mp9: { sight: [0, 0.0649, 0.009], window: [0.0068, 0.0068], distance: 0.13, time: 0.16, zoom: 0.24, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  apc9: { sight: [0, 0.1, 0.039], window: [0.0105, 0.0095], distance: 0.15, time: 0.18, zoom: 0.28, kick: 0.4, reticle: { size: 0.0044, dot: 0.12, ring: 1 } },
  scar: { sight: [0, 0.1046, 0.0987], window: [0.0095, 0.0095], distance: 0.055, time: 0.27, zoom: 0.6, kick: 0.3, lens: { radius: 0.0147, etched: false } },
  aa12: { sight: [0, 0.0959, 0.059], window: [0.0068, 0.0068], distance: 0.15, time: 0.27, zoom: 0.18, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  mrad: { sight: [0, 0.0921, 0.2115], window: [0.011, 0.011], distance: 0.055, time: 0.34, zoom: 0.82, kick: 0.3, lens: { radius: 0.0185, etched: true } },
  barrett: { sight: [0, 0.1029, 0.2745], window: [0.012, 0.012], distance: 0.065, time: 0.42, zoom: 0.8, kick: 0.3, lens: { radius: 0.0225, etched: true } },
  ak12: { sight: [0, 0.0821, 0.029], window: [0.0105, 0.0095], distance: 0.15, time: 0.21, zoom: 0.32, kick: 0.4, reticle: { size: 0.0044, dot: 0.12, ring: 1 } },
  akm: { sight: [0, 0.0864, 0.039], window: [0.0068, 0.0068], distance: 0.13, time: 0.22, zoom: 0.24, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  vityaz: { sight: [0, 0.0819, 0.029], window: [0.0068, 0.0068], distance: 0.13, time: 0.17, zoom: 0.24, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  pp2000: { sight: [0, 0.0849, 0.049], window: [0.0068, 0.0068], distance: 0.13, time: 0.14, zoom: 0.24, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  saiga: { sight: [0, 0.1009, 0.054], window: [0.0068, 0.0068], distance: 0.15, time: 0.24, zoom: 0.18, kick: 0.4, reticle: { size: 0.0022, dot: 0.3, ring: 0 } },
  svch: { sight: [0, 0.0981, 0.2215], window: [0.011, 0.011], distance: 0.055, time: 0.31, zoom: 0.8, kick: 0.3, lens: { radius: 0.0185, etched: true } },
};
export const WALK = 0.6;

export const createAim = () => {
  let progress = 0;
  return {
    step: (view: Pick<AimView, 'time'>, wanted: boolean, dt: number) => (progress = clamp(progress + (wanted ? dt : -dt) / view.time, 0, 1)),
    reset: () => (progress = 0),
    get value() {
      return smooth(progress);
    },
  };
};

export const eyePlace = ({ sight: [x, y, z], distance }: Pick<AimView, 'sight' | 'distance'>) => [-x, -y, -distance - z];

export const reticleAt = ({ window: [width, height] }: Pick<AimView, 'window'>, center: number[], forward: number[], aim: number) => {
  if (forward[2] > -0.5) return null;
  const far = center[2] / forward[2];
  const shiftOn = (axis: number, limit: number) => clamp((forward[axis] * far - center[axis]) * aim, -limit, limit);
  return [center[0] + shiftOn(0, width), center[1] + shiftOn(1, height), center[2]];
};
