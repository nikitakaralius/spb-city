import { add } from '../../shared/vectors.ts';
import { MOUNTS } from './mounts.ts';
import { IRONS_PACE, SIGHTS } from './sights.ts';
import type { AimView } from '../aim.ts';
import type { WeaponName } from '../catalog.ts';
import type { ModuleOption, ModuleRow } from './catalog.ts';
import type { SightName } from './sights.ts';

/** открытый прицел: где он, сколько до глаза, как приближает; about: чем нарисован значок */
interface Irons {
  sight: number[];
  distance: number;
  zoom: number;
  about: Pick<ModuleOption, 'part' | 'icon'>;
}

interface SightRow {
  /** с каким прицелом оружие описано в catalog.ts и aim.ts */
  native: SightName;
  irons: Irons;
  others: SightName[];
  /** прицел сидит на затворе и ездит с ним */
  rides?: 'slide';
}

const SUPPRESSOR = { reach: -0.15, good: ['тебя не слышно издалека', 'нет вспышки'], bad: ['дольше целиться', 'сильнее качает'] };
const COMPENSATOR_REACH = -0.075;
const CHOKE_REACH = -0.085;

const muzzleAt = (name: WeaponName, reach: number) => {
  const { bore, girth } = MOUNTS[name];
  return { muzzle: add(bore, [0, 0, reach * girth]) };
};

export const sights = (name: WeaponName, { native, irons: { sight, distance, zoom, about }, others, rides }: SightRow): ModuleRow => {
  const { rail } = MOUNTS[name];
  const against = (pace: number) => (pace === SIGHTS[native].pace ? {} : { factors: { aimTime: pace / SIGHTS[native].pace } });
  const quick = IRONS_PACE < SIGHTS[native].pace;
  const irons: ModuleOption = {
    name: 'irons', title: 'Мушка и целик', ...about, behind: true, at: sight, good: quick ? ['быстрее вскидывается'] : [], bad: quick ? ['слабо приближает'] : ['слабо приближает', 'дольше целиться'],
    view: { sight, distance, zoom, reticle: null, lens: undefined }, ...against(IRONS_PACE),
  };
  const options = others.map((kind): ModuleOption => {
    const { title, back, eye, pace, view, good, bad } = SIGHTS[kind];
    const seen: Partial<AimView> = { lens: undefined, ...view, sight: add(rail, add(eye, [0, 0, back])) };
    return { name: kind, title, part: kind, rides, good, bad, ...(kind !== native && { view: seen }), ...against(pace) };
  });
  return { title: 'Прицел', side: 'up', at: add(rail, [0, 0.029, 0]), options: [irons, ...options] };
};

/** Детали самого оружия вместо общих: насадка и глушитель. tip: где кончается этот глушитель. */
interface OwnMuzzle {
  hider?: string;
  suppressor?: string;
  tip?: number;
}

/** tip: где кончается цевьё, на значке виден только ствол впереди него. choke: сужение дроби вместо компенсатора. brake: тормоз уже стоит. */
export const muzzles = (name: WeaponName, { standard, tip, choke, brake, own }: { standard: string; tip?: number; choke?: boolean; brake?: boolean; own?: OwnMuzzle }): ModuleRow => {
  const quiet = own?.tip ? { muzzle: add([0, MOUNTS[name].bore[1], 0], [0, 0, own.tip]) } : muzzleAt(name, SUPPRESSOR.reach);
  const options: ModuleOption[] = [
    { name: 'hider', title: standard, tip, part: own?.hider, good: ['без минусов'], bad: [] },
    { name: 'suppressor', title: 'Глушитель', part: own?.suppressor ?? 'suppressor', good: SUPPRESSOR.good, bad: SUPPRESSOR.bad, weapon: { ...quiet, quiet: true }, factors: { flash: 0.12, aimTime: 1.15, sway: 1.25 } },
  ];
  if (choke) options.push({ name: 'choke', title: 'Чок', part: 'choke', good: ['дробь летит кучнее'], bad: ['дольше целиться'], weapon: muzzleAt(name, CHOKE_REACH), factors: { cone: 0.68, hip: 0.8, aimTime: 1.12 } });
  else if (!brake) options.push({ name: 'compensator', title: 'Компенсатор', part: 'compensator', good: ['меньше подбрасывает'], bad: ['больше разброс', 'ярче вспышка'], weapon: muzzleAt(name, COMPENSATOR_REACH), factors: { climb: 0.6, kick: 0.75, cone: 1.35, flash: 1.45 } });
  return { title: 'Ствол', side: 'left', at: add(MOUNTS[name].bore, [0, 0, -0.04]), options };
};

/** Цевьё: родное и лёгкое с окнами. */
export const guards = (at: number[], { part, title }: { part: string; title: string }): ModuleRow => ({
  title: 'Цевьё', side: 'corner', at,
  options: [
    { name: 'guard', title: 'Родное', part: 'guard', good: ['без минусов'], bad: [] },
    { name: 'light', title, part, good: ['быстрее вскидывается'], bad: ['сильнее подбрасывает'], factors: { aimTime: 0.88, climb: 1.12 } },
  ],
});

export const grips = (name: WeaponName): ModuleRow => ({
  title: 'Рукоять', side: 'down', at: add(MOUNTS[name].grip!, [0, -0.026, 0]),
  options: [
    { name: 'none', title: 'Без рукояти', part: null, hand: 'openHand', good: [], bad: ['сильнее подбрасывает', 'сильнее качает'], factors: { climb: 1.25, kick: 1.15, sway: 1.2 } },
    { name: 'vertical', title: 'Вертикальная', part: 'vertical', good: ['меньше подбрасывает', 'меньше качает'], bad: [] },
    { name: 'angled', title: 'Угловая', part: 'angled', good: ['быстрее вскидывается'], bad: ['сильнее подбрасывает'], factors: { aimTime: 0.78, climb: 1.2 } },
    { name: 'pointer', title: 'Лазер', part: 'pointer', hand: 'openHand', good: ['точнее от бедра'], bad: ['сильнее подбрасывает'], factors: { hip: 0.6, climb: 1.25 } },
  ],
});

/** Под стволом пистолета место только для лазера. */
export const lasers = (name: WeaponName): ModuleRow => ({
  title: 'Под стволом', side: 'down', at: add(MOUNTS[name].laser!, [0, -0.012, 0]),
  options: [
    { name: 'none', title: 'Пусто', part: null, good: ['без минусов'], bad: [] },
    { name: 'pointer', title: 'Лазер', part: 'pointer', good: ['точнее от бедра'], bad: ['дольше целиться'], factors: { hip: 0.65, aimTime: 1.1 } },
  ],
});

export const bipods = (name: WeaponName): ModuleRow => ({
  title: 'Под стволом', side: 'down', at: MOUNTS[name].grip!,
  options: [
    { name: 'none', title: 'Пусто', part: null, good: ['без минусов'], bad: [] },
    { name: 'bipod', title: 'Сошки', part: 'bipod', good: ['прицел почти не качает', 'меньше отдача'], bad: ['дольше целиться'], factors: { sway: 0.55, climb: 0.8, kick: 0.85, aimTime: 1.15 } },
  ],
});

const roundsOf = (count: number) => `${count} ${count % 10 > 1 && count % 10 < 5 && Math.floor(count / 10) !== 1 ? 'патрона' : 'патронов'}`;

/** Маленький магазин лёгкий, большой тянет оружие вниз: с ним дольше всё. С большим магазином пистолета бежать легче, чем с автоматным. */
const LIGHT = { reload: 0.75, aimTime: 0.92, pace: 1.04 };
const HEAVY = { reload: 1.5, aimTime: 1.3, pace: 0.9 };
const HEAVY_PISTOL = { ...HEAVY, pace: 0.95 };
const HEAVY_TUBE = { aimTime: 1.25, pace: 0.95 };

/** Сколько патронов входит в обычный магазин, в большой и, если он есть, в маленький. Оружие находят с самым маленьким. */
export const magazines = (at: number[], { standard, long, short, pistol }: { standard: number; long: number; short?: number; pistol?: boolean }): ModuleRow => ({
  title: 'Магазин', side: 'right', at,
  options: [
    ...(short ? [{ name: 'short', title: roundsOf(short), replaces: 'magazine', part: 'shortMagazine', good: ['быстрее бег', 'быстрее перезарядка', 'быстрее вскидывается'], bad: ['мало патронов'], weapon: { capacity: short }, factors: LIGHT }] : []),
    { name: 'standard', title: roundsOf(standard), replaces: 'magazine', part: 'magazine', good: short ? ['больше патронов'] : ['без минусов'], bad: short ? ['дольше перезаряжать'] : [] },
    { name: 'long', title: roundsOf(long), replaces: 'magazine', part: 'longMagazine', good: [short ? 'больше всего патронов' : 'больше патронов'], bad: ['медленнее бег', 'дольше перезаряжать', 'дольше целиться'], weapon: { capacity: long }, factors: pistol ? HEAVY_PISTOL : HEAVY },
  ],
});

/** Помповое ружьё заряжают по патрону: у него меняют трубку и вешают патронташ. */
export const shells: ModuleRow = {
  title: 'Патроны', side: 'right', at: [0, 0.01, 0.13],
  options: [
    { name: 'standard', title: '7 патронов', part: null, good: ['без минусов'], bad: [] },
    { name: 'long', title: '10 патронов', part: 'longTube', good: ['больше патронов'], bad: ['медленнее бег', 'дольше целиться'], weapon: { capacity: 10 }, factors: HEAVY_TUBE },
    { name: 'carrier', title: 'Патронташ', part: 'carrier', good: ['быстрая перезарядка'], bad: ['сильнее качает'], factors: { reload: 0.72, sway: 1.15 } },
  ],
};
