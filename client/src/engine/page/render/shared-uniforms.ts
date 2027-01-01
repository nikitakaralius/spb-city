import { Matrix4, Vector2, Vector3, Vector4 } from 'three';
import type { Texture } from 'three';

export interface Uniform<Value> {
  value: Value;
  needsUpdate?: boolean;
}

export const makeUniform = <Value>(initial: Value): Uniform<Value> => ({
  value: initial,
});

/** Значения, общие для всех шейдеров игры. */
export type SharedUniforms = {
  uFa: Uniform<Texture | null>;
  /** эти четыре добавляет inline-grade: цвет кадра прямо в шейдерах города */
  uPhX: Uniform<Vector4>;
  uPhV: Uniform<Vector4>;
  uGhi: Uniform<Vector3>;
  uGsh: Uniform<Vector3>;
  uSun: Uniform<Vector3>;
  uSunC: Uniform<Vector3>;
  uAmbT: Uniform<Vector3>;
  uAmbB: Uniform<Vector3>;
  uZen: Uniform<Vector3>;
  uHor: Uniform<Vector3>;
  uGlow: Uniform<Vector3>;
  uHr2: Uniform<Vector3>;
  uCt: Uniform<Texture | null>;
  uCtO: Uniform<Vector4>;
  uGi: Uniform<number>;
  uShm: Uniform<number>;
  uCam: Uniform<Vector3>;
  uNight: Uniform<number>;
  uWinter: Uniform<number>;
  uAut: Uniform<number>;
  uWet: Uniform<number>;
  uPud: Uniform<number>;
  uCar: Uniform<Vector4>;
  uSir: Uniform<Vector4>;
  uTime: Uniform<number>;
  uWl: Uniform<number>;
  uCab: Uniform<Vector4>;
  uClip: Uniform<number>;
  uLit: Uniform<number>;
  uS0: Uniform<Texture | null>;
  uS1: Uniform<Texture | null>;
  uS2: Uniform<Texture | null>;
  uM0: Uniform<Matrix4>;
  uM1: Uniform<Matrix4>;
  uM2: Uniform<Matrix4>;
  uTx: Uniform<Vector3>;
  uLamp: Uniform<Texture | null>;
  uLampO: Uniform<Vector3>;
  uLampF: Uniform<Texture | null>;
  uFwC: Uniform<Vector3>;
  uFwP: Uniform<Vector3>;
  uLampG: Uniform<Vector3>;
  uMt: Uniform<Texture | null>;
  uMq: Uniform<number>;
  uVP: Uniform<Matrix4>;
  uIVP: Uniform<Matrix4>;
  uCloud: Uniform<number>;
  uFast: Uniform<number>;
  uFr: Uniform<number>;
  uRefl: Uniform<Texture | null>;
  uRes: Uniform<Vector2>;
  uRon: Uniform<number>;
  uSsr: Uniform<number>;
  uLs: Uniform<Vector4[]>;
  uRas: Uniform<Texture | null>;
  uRasS: Uniform<Vector2>;
  uHole: Uniform<Vector2>;
  uSea: Uniform<Texture | null>;
  uRip: Uniform<Texture | null>;
  uPx: Uniform<number>;
  uSt: Uniform<Vector4>;
  uClA: Uniform<Texture | null>;
  uClB: Uniform<Texture | null>;
  uCa: Uniform<Vector3>;
  uCb: Uniform<Vector3>;
  uCx: Uniform<Vector2>;
  uWx: Uniform<Vector4>;
  uWind: Uniform<Vector3>;
  uWsh: Uniform<Vector2>;
  uPour: Uniform<number>;
  uSnow: Uniform<number>;
  uGy: Uniform<number>;
  uBolt: Uniform<Vector4>;
  uClS: Uniform<Texture | null>;
  uClP: Uniform<Vector4>;
  uDrop: Uniform<number>;
  tDrop: Uniform<Texture | null>;
};

export let sharedUniforms: SharedUniforms;

export function startSharedUniforms() {
  sharedUniforms = {
    uFa: makeUniform(null),
    uSun: makeUniform(new Vector3()),
    uSunC: makeUniform(new Vector3()),
    uAmbT: makeUniform(new Vector3()),
    uAmbB: makeUniform(new Vector3()),
    uZen: makeUniform(new Vector3()),
    uHor: makeUniform(new Vector3()),
    uGlow: makeUniform(new Vector3()),
    uHr2: makeUniform(new Vector3()),
    uCt: makeUniform(null),
    uCtO: makeUniform(new Vector4(0, 0, 1, 0)),
    uGi: makeUniform(1),
    uShm: makeUniform(1),
    uCam: makeUniform(new Vector3()),
    uNight: makeUniform(0),
    uWinter: makeUniform(0),
    uAut: makeUniform(0),
    uWet: makeUniform(0),
    uPud: makeUniform(0.1),
    uCar: makeUniform(new Vector4(0, 0, 0, 0)),
    uSir: makeUniform(new Vector4(0, 1000000, 0, 1000000)),
    uTime: makeUniform(0),
    uWl: makeUniform(-2.2),
    uCab: makeUniform(new Vector4(0, 0, 0, 0)),
    uClip: makeUniform(0),
    uLit: makeUniform(0),
    uS0: makeUniform(null),
    uS1: makeUniform(null),
    uS2: makeUniform(null),
    uM0: makeUniform(new Matrix4()),
    uM1: makeUniform(new Matrix4()),
    uM2: makeUniform(new Matrix4()),
    uTx: makeUniform(new Vector3()),
    uLamp: makeUniform(null),
    uLampO: makeUniform(new Vector3(0, 0, 1024)),
    uLampF: makeUniform(null),
    uFwC: makeUniform(new Vector3()),
    uFwP: makeUniform(new Vector3(-330, 130, -600)),
    uLampG: makeUniform(new Vector3(0, 0, 12288)),
    uMt: makeUniform(null),
    uMq: makeUniform(0),
    uVP: makeUniform(new Matrix4()),
    uIVP: makeUniform(new Matrix4()),
    uCloud: makeUniform(0.5),
    uFast: makeUniform(0),
    uFr: makeUniform(0),
    uRefl: makeUniform(null),
    uRes: makeUniform(new Vector2()),
    uRon: makeUniform(1),
    uSsr: makeUniform(0),
    uLs: makeUniform(
      Array.from(
        {
          length: 10,
        },
        () => new Vector4(100000, 100000, 5, 0),
      ),
    ),
    uRas: makeUniform(null),
    uRasS: makeUniform(new Vector2(1, 1)),
    uHole: makeUniform(new Vector2(3000, 0)),
    uSea: makeUniform(null),
    uRip: makeUniform(null),
    uPx: makeUniform(0.001),
    uSt: makeUniform(new Vector4(1, 0, 0, 0)),
  } as SharedUniforms;
  Object.assign(sharedUniforms, {
    uClA: makeUniform(null),
    uClB: makeUniform(null),
    uCa: makeUniform(new Vector3()),
    uCb: makeUniform(new Vector3()),
    uCx: makeUniform(new Vector2()),
    uWx: makeUniform(new Vector4()),
    uWind: makeUniform(new Vector3()),
    uWsh: makeUniform(new Vector2()),
    uPour: makeUniform(0),
    uSnow: makeUniform(0),
    uGy: makeUniform(0),
    uBolt: makeUniform(new Vector4(0, 0, 1, 0)),
    uClS: makeUniform(null),
    uClP: makeUniform(new Vector4(0, 0, 1, 0)),
    uDrop: makeUniform(0),
    tDrop: makeUniform(null),
  });
}
