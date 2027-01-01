import { fedFrom, WEAPONS } from '../catalog.ts';
import { grips, magazines, muzzles, sights } from './options.ts';
import type { WeaponName } from '../catalog.ts';
import type { Caliber } from '../../net/protocol.ts';
import type { Fitted } from '../modules.ts';
import type { ModuleOption, ModuleRow, Rack } from './catalog.ts';

/** насколько ствол сдвигает насадку: короче назад, длиннее вперёд */
const [SHORTER, LONGER] = [0.1, -0.144];
/** у короткого цевья рука и рукоять ближе к себе */
const HAND_BACK = 0.055;
const { grip } = WEAPONS.rifle;

/** каким голосом стреляет чужой патрон */
export const VOICES: Record<Caliber, WeaponName | undefined> = { own: undefined, nine: 'apc9', heavy: 'svch' };

const barrels: ModuleRow = {
  title: 'Ствол', side: 'left', at: [0, 0, -0.2],
  options: [
    { name: 'guard', title: 'Штатный', part: 'guard', good: ['без минусов'], bad: [] },
    { name: 'light', title: 'Классика', part: 'classic', good: ['быстрее вскидывается'], bad: ['сильнее подбрасывает'], factors: { aimTime: 0.88, climb: 1.12 } },
    {
      name: 'compact', title: 'Короткий', part: 'shortBarrel', moves: { muzzle: SHORTER }, good: ['быстрее вскидывается', 'точнее от бедра', 'быстрее бег'], bad: ['слабее вдали', 'сильнее подбрасывает'],
      weapon: { barrel: 'short' },
      factors: { aimTime: 0.75, hip: 0.7, pace: 1.04, reach: 0.6, climb: 1.2, cone: 1.3 },
    },
    {
      name: 'marksman', title: 'Длинный', part: 'longBarrel', moves: { muzzle: LONGER }, good: ['бьёт далеко', 'намного точнее'], bad: ['дольше целиться', 'хуже от бедра'],
      weapon: { barrel: 'long' },
      factors: { aimTime: 1.25, hip: 1.45, reach: 1.9, cone: 0.45, climb: 0.9, pace: 0.96 },
    },
    {
      name: 'pdw', title: 'С глушителем', part: 'pdwBarrel', moves: { grip: HAND_BACK }, hides: ['muzzle'], swaps: { irons: { part: 'flipIrons', view: { sight: [0, 0.062, 0.12], distance: 0.08, zoom: 0.2 } } },
      good: ['тебя не слышно издалека', 'нет вспышки', 'быстрее вскидывается'], bad: ['слабее вдали'],
      weapon: { muzzle: [0, 0, -0.31], quiet: true, barrel: 'short', ...fedFrom([grip[0], grip[1], grip[2] + HAND_BACK], { place: [-0.004, -0.125, 0], bolt: [-0.03, -0.014, 0.065] }) },
      factors: { aimTime: 0.82, hip: 0.75, pace: 1.03, reach: 0.6, flash: 0.1, cone: 1.25 },
    },
  ],
};

const stocks: ModuleRow = {
  title: 'Приклад', side: 'right', at: [0, 0, 0.27],
  options: [
    { name: 'stock', title: 'Штатный', part: 'stock', good: ['без минусов'], bad: [] },
    { name: 'bare', title: 'Без приклада', part: 'noStock', good: ['намного быстрее вскидывается', 'быстрее бег'], bad: ['сильно подбрасывает', 'прицел качает'], factors: { aimTime: 0.68, hip: 0.85, pace: 1.06, climb: 1.4, kick: 1.35, sway: 1.7 } },
    { name: 'pdw', title: 'Складной', part: 'pdwStock', good: ['быстрее вскидывается', 'быстрее бег'], bad: ['сильнее подбрасывает'], factors: { aimTime: 0.84, pace: 1.03, climb: 1.12, kick: 1.1 } },
    { name: 'steady', title: 'Тяжёлый', part: 'steadyStock', good: ['прицел почти не качает', 'меньше отдача'], bad: ['дольше целиться', 'медленнее бег'], factors: { sway: 0.55, climb: 0.8, kick: 0.8, aimTime: 1.18, pace: 0.96 } },
  ],
};

const ordinary = magazines([0, -0.1, 0.015], { standard: 30, long: 45, short: 20 });
/** Барабан и другой патрон: после них это уже другое оружие. */
const unusual: ModuleOption[] = [
  {
    name: 'drum', title: 'Барабан на 60', replaces: 'magazine', part: 'drumMagazine', good: ['стреляешь без остановки', 'меньше подбрасывает'], bad: ['намного медленнее бег', 'очень долго перезаряжать', 'дольше целиться'],
    weapon: { capacity: 60 }, factors: { reload: 1.85, aimTime: 1.45, pace: 0.85, climb: 0.85, kick: 0.85 },
  },
  {
    name: 'nine', title: '9 мм, 32 патрона', replaces: 'magazine', part: 'nineMagazine', good: ['стреляет намного чаще', 'почти нет отдачи'], bad: ['слабый патрон', 'бьёт недалеко'],
    weapon: { capacity: 32, damage: 15, interval: 0.064, range: 200, falloff: [18, 60, 0.45], caliber: 'nine', voice: VOICES.nine, punch: 5, force: 2.2 }, factors: { climb: 0.55, kick: 0.55, reload: 0.85, aimTime: 0.92 },
  },
  {
    name: 'heavy', title: '.50, 10 патронов', replaces: 'magazine', part: 'heavyMagazine', good: ['убивает за два выстрела'], bad: ['только одиночные', 'сильная отдача', 'мало патронов'],
    weapon: { capacity: 10, damage: 55, interval: 0.36, automatic: false, falloff: [60, 200, 0.6], caliber: 'heavy', voice: VOICES.heavy, punch: 18, force: 6, toss: 1.5, smoke: { heat: 0.6, puffs: 5 } }, factors: { climb: 3.2, kick: 1.9, flash: 1.7, reload: 1.1 },
  },
];

/** M4 собирают из частей заново: ствол, приклад и магазин делают из неё другое оружие. */
export const M4: Rack = {
  sight: sights('rifle', { native: 'holographic', irons: { sight: [0, 0.063, 0.125], distance: 0.055, zoom: 0.2, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier', 'scope'] }),
  guard: barrels,
  muzzle: { ...muzzles('rifle', { standard: 'Пламегаситель', own: { hider: 'hider', suppressor: 'ownSuppressor', tip: -0.545 } }), title: 'Насадка' },
  grip: grips('rifle'),
  magazine: { ...ordinary, options: [...ordinary.options, ...unusual] },
  stock: stocks,
};

interface Recipe {
  title: string;
  /** какие модули должны стоять, любой из перечисленных */
  needs: Record<string, string[]>;
}

/** Что получилось из модулей. Подходит первая сборка сверху. */
const RECIPES: Partial<Record<WeaponName, Recipe[]>> = {
  rifle: [
    { title: 'Honey Badger', needs: { guard: ['pdw'], stock: ['pdw'], magazine: ['short', 'standard', 'long'] } },
    { title: 'Colt 9 мм', needs: { magazine: ['nine'] } },
    { title: 'Beowulf .50', needs: { magazine: ['heavy'] } },
    { title: 'M4 LSW', needs: { magazine: ['drum'], guard: ['marksman'] } },
    { title: 'Mk12 SPR', needs: { guard: ['marksman'], sight: ['scope', 'magnifier'] } },
    { title: 'Mk18', needs: { guard: ['compact'] } },
  ],
};

export const buildTitle = (name: WeaponName, fitted: Fitted) =>
  RECIPES[name]?.find(({ needs }) => Object.entries(needs).every(([slot, wanted]) => wanted.includes(fitted[slot])))?.title ?? WEAPONS[name].title;
