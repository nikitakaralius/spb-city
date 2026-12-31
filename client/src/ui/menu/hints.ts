/** клавиши и что они делают; action: действие, без которого подсказка не нужна */
export interface MenuKey {
  names: string[];
  label: string;
  action?: string;
}

const TIP_KEYS = 5;
const KEY_NAMES: Record<string, string> = { Space: 'Пробел', Backspace: '⌫' };
const MODE_KEYS = new Set(['J', 'K', 'B', 'G', 'M', 'O']);
/** Ходьбу и мышь знает каждый, а у E своя кнопка на экране. */
const MENU_ONLY_KEYS = new Set(['H', 'Q', 'WASD', 'мышь', 'E']);
const ARMED_MODES = new Set(['walk', 'roof', 'top', 'boat']);

const AIM_KEY = { names: ['ПКМ'], label: 'целиться' };
const LOW_KEY = { names: ['C'], label: 'присесть, подкат' };
const DASH_KEY = { names: ['Shift', 'Shift'], label: 'рывок' };
const WEAPON_KEYS = [
  { names: ['ЛКМ'], label: 'стрелять' },
  AIM_KEY,
  { names: ['ПКМ', 'Shift'], label: 'задержать дыхание' },
  { names: ['R'], label: 'перезарядить' },
  { names: ['X'], label: 'обвес' },
  { names: ['1', '2'], label: 'оружие' },
  { names: ['E'], label: 'открыть ящик' },
];
/** Короткие слова: подсказка на экране занимает один ряд. */
const WALK_TIPS = [
  { names: ['Shift'], label: 'бег' },
  { names: ['Пробел'], label: 'прыжок' },
  { names: ['C'], label: 'подкат' },
  { names: ['ПКМ'], label: 'прицел' },
  { names: ['F'], label: 'машина' },
];
const COMMON_KEYS: MenuKey[] = [
  { names: ['T'], label: 'сменить время', action: 'time' },
  { names: ['P'], label: 'кто в игре' },
  { names: ['V'], label: 'звук' },
  { names: ['−', '+'], label: 'громкость' },
  { names: ['O'], label: 'графика' },
  { names: ['/'], label: 'поиск', action: 'search' },
];

export const parseHint = (text: string) => text.split(/,\s+(?=[^,]*—)/).flatMap((part) => {
  const [keys, label] = part.split(/\s+—\s+/);
  if (!label) return [];
  const names = keys.split(/\s+(?:и|или|\+)\s+/).map((name) => KEY_NAMES[name] ?? name);
  return [{ names, label: label.split(/\.\s/)[0] }];
});

/** Подсказка движка одной строкой превращается в полный список клавиш для меню и короткий для экрана. */
export const listKeys = (hint: string, mode: string, allows: (action: string) => boolean = () => true) => {
  const walking = mode === 'walk';
  const own = parseHint(hint).filter(({ names }) => names.length > 1 || !MODE_KEYS.has(names[0]));
  const grapple = (walking || mode === 'roof') && allows('grapple') && !own.some(key => key.names.includes('Q'));
  const main = own.filter(({ names }) => !MENU_ONLY_KEYS.has(names[0])).slice(0, TIP_KEYS);
  return {
    legend: [...own, ...(walking ? [DASH_KEY, LOW_KEY] : []), ...(grapple ? [{ names: ['Q'], label: 'крюк · W тянуть, S качаться, пробел отпустить, C перед посадкой гасит падение' }] : []), ...(ARMED_MODES.has(mode) ? WEAPON_KEYS : []), ...COMMON_KEYS.filter(({ action }) => !action || allows(action))],
    tips: walking ? WALK_TIPS : main,
  };
};
