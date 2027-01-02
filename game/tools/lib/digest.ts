/** Одинаковые случайные числа и отпечатки здесь и в ящике shared (`shared::digest`): эталон хранит отпечаток, входы обе стороны строят сами. */
export const createDice = (seed: number) => {
  let state = seed >>> 0;
  const next32 = () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t = (t ^ (t + Math.imul(t ^ (t >>> 7), t | 61))) >>> 0;
    return (t ^ (t >>> 14)) >>> 0;
  };
  const view = new DataView(new ArrayBuffer(8));
  const unit = () => ((next32() >>> 5) * 67108864 + (next32() >>> 6)) / 9007199254740992;
  return {
    next32,
    unit,
    between: (low: number, high: number) => low + unit() * (high - low),
    below: (count: number) => next32() % count,
    anyBits: () => {
      view.setUint32(0, next32());
      view.setUint32(4, next32());
      return view.getFloat64(0);
    },
  };
};

const view = new DataView(new ArrayBuffer(8));

/** Отпечаток чисел бит в бит. Любой NaN считается одинаковым, -0 и 0 разные. */
export const createDigest = () => {
  let a = 0x811c9dc5;
  let b = 0x9e3779b9;
  const word = (value: number) => {
    a = Math.imul(a ^ value, 0x01000193) >>> 0;
    a = (a ^ (a >>> 15)) >>> 0;
    b = Math.imul(b ^ value, 0x85ebca6b) >>> 0;
    b = (b ^ (b >>> 13)) >>> 0;
  };
  const digest = {
    number: (value: number) => {
      view.setFloat64(0, Number.isNaN(value) ? NaN : value);
      word(view.getUint32(0) & (Number.isNaN(value) ? 0xfff80000 : 0xffffffff));
      word(view.getUint32(4));
      return digest;
    },
    numbers: (values: ArrayLike<number>) => {
      word(values.length);
      for (let i = 0; i < values.length; i++) digest.number(values[i]);
      return digest;
    },
    text: (value: string) => {
      const bytes = new TextEncoder().encode(value);
      word(bytes.length);
      for (const byte of bytes) word(byte);
      return digest;
    },
    get hex() {
      return a.toString(16).padStart(8, '0') + b.toString(16).padStart(8, '0');
    },
  };
  return digest;
};
