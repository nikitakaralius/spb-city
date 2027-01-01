import { fedFrom, WEAPONS } from '../catalog.ts';
import { MOUNTS } from './mounts.ts';
import { roundsOf } from './options.ts';
import type { Weapon, WeaponName } from '../catalog.ts';
import type { Caliber } from '../../net/protocol.ts';
import type { Factors, Fitted } from '../modules.ts';
import type { ModuleOption, ModuleRow } from './catalog.ts';

/** у короткого цевья рука и рукоять ближе к себе */
const HAND_BACK = 0.055;
const { grip } = WEAPONS.rifle;

/** Во сколько раз дальше или ближе бьёт ствол другой длины: те же числа в server/src/weapons.rs. */
const REACH = { short: 0.6, long: 1.9, longPellets: 1.4 };

const usualBarrel = (title = 'Штатный'): ModuleOption => ({ name: 'guard', title, part: 'guard', good: ['без минусов'], bad: [] });

/** by: на сколько метров ближе кончается ствол и всё, что на нём стоит */
const shortBarrel = (by: number, more: Record<string, number> = {}): ModuleOption => ({
  name: 'compact', title: 'Короткий', part: 'shortBarrel', moves: { muzzle: by, ...more }, good: ['быстрее вскидывается', 'точнее от бедра', 'быстрее бег'], bad: ['слабее вдали', 'сильнее подбрасывает'],
  weapon: { barrel: 'short' },
  factors: { aimTime: 0.75, hip: 0.7, pace: 1.04, reach: REACH.short, climb: 1.2, cone: 1.3 },
});

/** by: на сколько метров дальше кончается ствол */
const longBarrel = (by: number, pellets?: number, more: Record<string, number> = {}): ModuleOption => ({
  name: 'marksman', title: 'Длинный', part: 'longBarrel', moves: { muzzle: -by, ...more }, good: ['бьёт далеко', 'намного точнее'], bad: ['дольше целиться', 'хуже от бедра'],
  weapon: { barrel: 'long' },
  factors: { aimTime: 1.25, hip: 1.45, reach: pellets ? REACH.longPellets : REACH.long, cone: pellets ? 0.75 : 0.45, climb: 0.9, pace: 0.96 },
});

const lightGuard = (title: string, part: string): ModuleOption => ({ name: 'light', title, part, good: ['быстрее вскидывается'], bad: ['сильнее подбрасывает'], factors: { aimTime: 0.88, climb: 1.12 } });

interface Lengths {
  short?: number;
  long: number;
  /** лёгкое цевьё: название */
  light?: string;
  /** что ещё сидит на конце ствола: деталь едет вместе с ним */
  rides?: string;
  /** где на оружии место ствола */
  at?: number;
}

/** Стволы: штатный, лёгкое цевьё, короткий и длинный. */
export const barrels = (name: WeaponName, { short, long, light, rides, at = -0.2 }: Lengths): ModuleRow => {
  const along = (by: number) => (rides ? { [rides]: by } : {});
  return {
    title: 'Ствол', side: 'left', at: [0, MOUNTS[name].bore[1], at],
    options: [
      usualBarrel(),
      ...(light ? [lightGuard(light, 'hexagon')] : []),
      ...(short ? [shortBarrel(short, along(short))] : []),
      longBarrel(long, WEAPONS[name].pellets, along(-long)),
    ],
  };
};

/** У M4 ещё и ствол с глушителем от Honey Badger: у него своё цевьё, рука ближе. */
export const rifleBarrels: ModuleRow = {
  title: 'Ствол', side: 'left', at: [0, 0, -0.2],
  options: [
    usualBarrel(),
    lightGuard('Классика', 'classic'),
    shortBarrel(0.1),
    longBarrel(0.144),
    {
      name: 'silent', title: 'С глушителем', part: 'pdwBarrel', moves: { grip: HAND_BACK }, hides: ['muzzle'], swaps: { irons: { part: 'flipIrons', view: { sight: [0, 0.062, 0.12], distance: 0.08, zoom: 0.2 } } },
      good: ['тебя не слышно издалека', 'нет вспышки', 'быстрее вскидывается'], bad: ['слабее вдали'],
      weapon: { muzzle: [0, 0, -0.31], quiet: true, barrel: 'short', ...fedFrom([grip[0], grip[1], grip[2] + HAND_BACK], { place: [-0.004, -0.125, 0], bolt: [-0.03, -0.014, 0.065] }) },
      factors: { aimTime: 0.82, hip: 0.75, pace: 1.03, reach: REACH.short, flash: 0.1, cone: 1.25 },
    },
  ],
};

const STOCKS = {
  bare: { title: 'Без приклада', good: ['намного быстрее вскидывается', 'быстрее бег'], bad: ['сильно подбрасывает', 'прицел качает'], factors: { aimTime: 0.68, hip: 0.85, pace: 1.06, climb: 1.4, kick: 1.35, sway: 1.7 } },
  pdw: { title: 'Складной', good: ['быстрее вскидывается', 'быстрее бег'], bad: ['сильнее подбрасывает'], factors: { aimTime: 0.84, pace: 1.03, climb: 1.12, kick: 1.1 } },
  steady: { title: 'Тяжёлый', good: ['прицел почти не качает', 'меньше отдача'], bad: ['дольше целиться', 'медленнее бег'], factors: { sway: 0.55, climb: 0.8, kick: 0.8, aimTime: 1.18, pace: 0.96 } },
};

/** Приклады: штатный и какие ещё подходят. Без приклада деталь есть не у всех: от коробки просто ничего не торчит. */
export const stocks = (name: WeaponName, parts: Partial<Record<keyof typeof STOCKS, string | null>>): ModuleRow => ({
  title: 'Приклад', side: 'right', at: [0, MOUNTS[name].bore[1], 0.27],
  options: [
    { name: 'stock', title: 'Штатный', part: 'stock', good: ['без минусов'], bad: [] },
    ...Object.entries(parts).map(([kind, part]): ModuleOption => ({ name: kind, part, ...STOCKS[kind as keyof typeof STOCKS] })),
  ],
});

/** Пистолет находят без приклада, а с ним он почти карабин. */
export const pistolStocks: ModuleRow = {
  title: 'Приклад', side: 'right', at: [0, 0.01, 0.12],
  options: [
    { name: 'none', title: 'Без приклада', part: null, good: ['без минусов'], bad: [] },
    { name: 'steady', title: 'Складной', part: 'steadyStock', good: ['прицел почти не качает', 'намного меньше отдача'], bad: ['дольше целиться', 'медленнее бег'], factors: { sway: 0.5, climb: 0.55, kick: 0.6, cone: 0.7, aimTime: 1.35, pace: 0.95 } },
  ],
};

export const drum = (count: number, title = 'Барабан'): ModuleOption => ({
  name: 'drum', title: `${title} на ${count}`, replaces: 'magazine', part: 'drumMagazine', good: ['стреляешь без остановки', 'меньше подбрасывает'], bad: ['намного медленнее бег', 'очень долго перезаряжать', 'дольше целиться'],
  weapon: { capacity: count }, factors: { reload: 1.85, aimTime: 1.45, pace: 0.85, climb: 0.85, kick: 0.85 },
});

interface Rounds {
  title: string;
  count: number;
  part?: string;
  /** урон, скорострельность и дальность проверяет сервер: server/src/weapons.rs */
  weapon: Partial<Weapon> & Pick<Weapon, 'damage' | 'interval' | 'falloff'>;
  factors: Partial<Factors>;
  good: string[];
  bad: string[];
}

const KINDS = { small: 'light', heavy: 'heavy', slug: 'slug', auto: 'auto' } satisfies Record<string, Caliber>;

/** Чужой патрон: после него это уже другое оружие. */
const rounds = (name: keyof typeof KINDS, { title, count, part, weapon, factors, good, bad }: Rounds): ModuleOption => ({
  name, title: `${title}, ${name === 'slug' ? count : roundsOf(count)}`, ...(part ? { replaces: 'magazine', part } : { part: null }), good, bad,
  weapon: { ...weapon, capacity: count, caliber: KINDS[name] }, factors,
});

const FAST = { good: ['стреляет намного чаще', 'почти нет отдачи'], bad: ['слабее патрон'] };
const STRONG = { good: ['намного сильнее патрон'], bad: ['сильнее отдача', 'стреляет реже'] };
const SINGLE = { good: ['одна тяжёлая пуля', 'бьёт намного дальше'], bad: ['надо попасть', 'сильнее отдача'] };
const AUTOMATIC = { good: ['стреляет очередью'], bad: ['сильно уводит', 'слабее вдали'] };
/** Пуля летит точно, а не снопом. */
const SLUG = { cone: 0.1, hip: 0.5, climb: 1.25, kick: 1.15, reload: 1.05 };

export const ROUNDS = {
  rifle: [
    rounds('small', { title: '9 мм', count: 32, part: 'swiftMagazine', ...FAST, bad: ['слабый патрон', 'бьёт недалеко'], weapon: { damage: 15, interval: 0.064, range: 200, falloff: [18, 60, 0.45], voice: 'apc9', punch: 5, force: 2.2 }, factors: { climb: 0.55, kick: 0.55, reload: 0.85, aimTime: 0.92 } }),
    rounds('heavy', {
      title: '.50', count: 10, part: 'heavyMagazine', good: ['убивает за два выстрела'], bad: ['только одиночные', 'сильная отдача', 'мало патронов'],
      weapon: { damage: 55, interval: 0.36, automatic: false, falloff: [60, 200, 0.6], voice: 'svch', punch: 18, force: 6, toss: 1.5, smoke: { heat: 0.6, puffs: 5 } }, factors: { climb: 3.2, kick: 1.9, flash: 1.7, reload: 1.1 },
    }),
  ],
  ak12: [rounds('heavy', { title: '7,62', count: 30, part: 'heavyMagazine', ...STRONG, weapon: { damage: 30, interval: 0.13, falloff: [55, 160, 0.55], voice: 'akm', punch: 15, force: 4.6, smoke: { heat: 0.32, puffs: 4 } }, factors: { climb: 1.9, kick: 1.45, flash: 1.4, reload: 1.15, aimTime: 1.1 } })],
  akm: [rounds('small', { title: '5,45', count: 30, part: 'swiftMagazine', good: ['стреляет намного чаще', 'намного меньше отдача'], bad: FAST.bad, weapon: { damage: 20, interval: 0.1, falloff: [40, 130, 0.5], voice: 'ak12', punch: 10, force: 3.2, smoke: { heat: 0.2, puffs: 2 } }, factors: { climb: 0.48, kick: 0.65, flash: 0.7, cone: 0.75 } })],
  scar: [rounds('small', { title: '5,56', count: 30, part: 'swiftMagazine', good: ['стреляет чаще', 'намного меньше отдача'], bad: FAST.bad, weapon: { damage: 18, interval: 0.09, range: 350, falloff: [40, 130, 0.5], voice: 'rifle', punch: 8, force: 3, smoke: { heat: 0.16, puffs: 2 } }, factors: { climb: 0.55, kick: 0.65, flash: 0.8, reload: 0.9 } })],
  apc9: [rounds('heavy', { title: '.45', count: 25, part: 'heavyMagazine', ...STRONG, weapon: { damage: 24, interval: 0.095, range: 150, falloff: [12, 40, 0.35], voice: 'vityaz', punch: 9, force: 3.2 }, factors: { climb: 1.8, kick: 1.4, flash: 1.2, reload: 1.1 } })],
  shotgun: [rounds('slug', { title: 'Пули', count: 7, ...SINGLE, weapon: { damage: 90, interval: 0.8, pellets: undefined, range: 150, falloff: [30, 90, 0.5], punch: 16, force: 6 }, factors: SLUG })],
  aa12: [rounds('slug', { title: 'Пули', count: 8, part: 'shortMagazine', ...SINGLE, weapon: { damage: 45, interval: 0.26, pellets: undefined, range: 150, falloff: [20, 70, 0.4], punch: 13, force: 5 }, factors: { ...SLUG, climb: 1.6 } })],
  saiga: [rounds('slug', { title: 'Пули', count: 5, part: 'shortMagazine', ...SINGLE, weapon: { damage: 60, interval: 0.34, pellets: undefined, range: 150, falloff: [25, 80, 0.45], punch: 15, force: 5.6 }, factors: SLUG })],
  mrad: [rounds('small', { title: '.308', count: 10, part: 'swiftMagazine', good: ['быстрее передёргивается', 'меньше отдача', 'быстрее вскидывается'], bad: ['не убивает с одного попадания'], weapon: { damage: 85, interval: 0.8, falloff: [200, 500, 0.7], cycle: { time: 0.6, delay: 0.12, eject: 0.42, push: 0.5 }, voice: 'svch', punch: 15, force: 5 }, factors: { climb: 0.65, kick: 0.7, aimTime: 0.85, pace: 1.04, reload: 0.9 } })],
  svch: [rounds('heavy', { title: '.338', count: 8, part: 'heavyMagazine', good: ['почти убивает с одного попадания', 'бьёт намного дальше'], bad: ['сильная отдача', 'стреляет реже'], weapon: { damage: 95, interval: 0.75, falloff: [350, 600, 0.8], voice: 'mrad', punch: 22, force: 7.5 }, factors: { climb: 1.6, kick: 1.4, flash: 1.3, aimTime: 1.2, reload: 1.1, pace: 0.95 } })],
  pistol: [rounds('auto', { title: 'Авто', count: 33, part: 'autoMagazine', ...AUTOMATIC, weapon: { damage: 16, interval: 0.06, automatic: true, falloff: [10, 35, 0.3], voice: 'mp9', smoke: { heat: 0.14, puffs: 2 } }, factors: { climb: 0.75, kick: 0.6, cone: 1.3, hip: 1.25, reload: 1.3, aimTime: 1.1 } })],
  beretta: [rounds('auto', { title: 'Авто', count: 20, part: 'longMagazine', ...AUTOMATIC, weapon: { damage: 18, interval: 0.07, automatic: true, falloff: [12, 40, 0.35], smoke: { heat: 0.16, puffs: 2 } }, factors: { climb: 0.6, kick: 0.6, cone: 1.25, hip: 1.2, reload: 1.2, aimTime: 1.08 } })],
} satisfies Partial<Record<WeaponName, ModuleOption[]>>;

/** Каким голосом стреляет собранное оружие. */
export const voiceOf = (name: WeaponName, caliber: Caliber): WeaponName =>
  (ROUNDS as Partial<Record<WeaponName, ModuleOption[]>>)[name]?.find(({ weapon }) => weapon?.caliber === caliber)?.weapon?.voice ?? name;

/** К обычным магазинам добавляет барабан и чужой патрон. */
export const withMore = (row: ModuleRow, ...more: ModuleOption[]): ModuleRow => ({ ...row, options: [...row.options, ...more] });

interface Recipe {
  title: string;
  /** какие модули должны стоять, любой из перечисленных */
  needs: Record<string, string[]>;
}

const [SHORT, LONG, DRUM, SMALL, BIG, AUTO] = [{ guard: ['compact'] }, { guard: ['marksman'] }, { magazine: ['drum'] }, { magazine: ['small'] }, { magazine: ['heavy'] }, { magazine: ['auto'] }];

/** Что получилось из модулей. Подходит первая сборка сверху. */
const RECIPES: Partial<Record<WeaponName, Recipe[]>> = {
  rifle: [
    { title: 'Honey Badger', needs: { guard: ['silent'], stock: ['pdw'], magazine: ['short', 'standard', 'long'] } },
    { title: 'Colt 9 мм', needs: SMALL },
    { title: 'Beowulf .50', needs: BIG },
    { title: 'M4 LSW', needs: { ...DRUM, ...LONG } },
    { title: 'Mk12 SPR', needs: { ...LONG, sight: ['scope', 'magnifier'] } },
    { title: 'Mk18', needs: SHORT },
  ],
  ak12: [
    { title: 'АК-15К', needs: { ...BIG, ...SHORT } },
    { title: 'АК-15', needs: BIG },
    { title: 'РПК-16', needs: LONG },
    { title: 'АК-12К', needs: SHORT },
  ],
  akm: [
    { title: 'АКС-74У', needs: { ...SMALL, ...SHORT } },
    { title: 'РПК-74', needs: { ...SMALL, ...LONG } },
    { title: 'АКС-74', needs: { ...SMALL, stock: ['pdw'] } },
    { title: 'АК-74', needs: SMALL },
    { title: 'РПК', needs: LONG },
    { title: 'АКМСУ', needs: SHORT },
    { title: 'АКМС', needs: { stock: ['pdw'] } },
  ],
  vityaz: [
    { title: 'Бизон', needs: DRUM },
    { title: 'Сайга-9', needs: LONG },
  ],
  scar: [
    { title: 'SCAR-L CQC', needs: { ...SMALL, ...SHORT } },
    { title: 'SCAR-L', needs: SMALL },
    { title: 'Mk20 SSR', needs: { ...LONG, stock: ['steady'] } },
    { title: 'SCAR-H PR', needs: LONG },
    { title: 'SCAR-H CQC', needs: SHORT },
  ],
  mp9: [
    { title: 'MP9 карабин', needs: LONG },
  ],
  apc9: [
    { title: 'APC45', needs: BIG },
    { title: 'APC9K', needs: SHORT },
    { title: 'APC9 карабин', needs: LONG },
  ],
  pp2000: [
    { title: 'ПП-2000 карабин', needs: LONG },
  ],
  shotgun: [
    { title: 'Обрез', needs: { ...SHORT, stock: ['bare'] } },
  ],
  saiga: [
    { title: 'Сайга-12К', needs: SHORT },
  ],
  aa12: [
    { title: 'AA-12 CQB', needs: SHORT },
  ],
  mrad: [
    { title: 'MRAD .308', needs: SMALL },
    { title: 'MRADELR', needs: LONG },
  ],
  barrett: [
    { title: 'M82CQ', needs: SHORT },
  ],
  svch: [
    { title: 'СВЧ .338', needs: BIG },
    { title: 'СВЧ карабин', needs: SHORT },
  ],
  pistol: [
    { title: 'Glock 18', needs: AUTO },
    { title: 'Glock карабин', needs: { stock: ['steady'] } },
  ],
  beretta: [
    { title: 'Beretta 93R', needs: AUTO },
    { title: 'Beretta карабин', needs: { stock: ['steady'] } },
  ],
};

export const buildTitle = (name: WeaponName, fitted: Fitted) =>
  RECIPES[name]?.find(({ needs }) => Object.entries(needs).every(([slot, wanted]) => wanted.includes(fitted[slot])))?.title ?? WEAPONS[name].title;
