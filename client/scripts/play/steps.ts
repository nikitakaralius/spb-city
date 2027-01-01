/** один шаг проверки: что сделать и с чем */
export interface Step {
  name: string;
  value: string;
}

export interface Plan {
  steps: Step[];
  options: { battle: boolean; phone: boolean; build: boolean; url: string | null; query: string; limit: number };
}

/** Шаги и пример значения. Пустая строка значит, что значения нет. */
export const STEPS: Record<string, { sample: string; about: string }> = {
  at: { sample: '-443,265,320', about: 'встать в точку: x, y, курс в градусах' },
  look: { sample: '90,-10', about: 'повернуть взгляд: курс и наклон в градусах' },
  time: { sample: 'night', about: 'время суток: dawn, day, dusk, night…' },
  weather: { sample: 'rain', about: 'погода' },
  car: { sample: 'bmw330i', about: 'сесть за руль, марка по желанию' },
  gun: { sample: 'ak12', about: 'взять оружие в руки' },
  fit: { sample: 'sight=scope', about: 'поставить модуль на оружие в руках' },
  key: { sample: 'KeyR', about: 'нажать клавишу' },
  hold: { sample: 'KeyW+KeyD,2000', about: 'держать клавиши столько миллисекунд' },
  down: { sample: 'KeyW', about: 'нажать и не отпускать, сочетания через +' },
  up: { sample: 'KeyW', about: 'отпустить' },
  fire: { sample: '300', about: 'держать левую кнопку мыши' },
  aim: { sample: 'on', about: 'целиться: on или off' },
  click: { sample: '#bmap', about: 'нажать на элемент страницы, на телефоне коснуться' },
  until: { sample: 'body.br-plane', about: 'ждать, пока на странице появится элемент' },
  wait: { sample: '1000', about: 'подождать, в миллисекундах' },
  snap: { sample: 'имя', about: 'снимок экрана в client/.shots' },
  state: { sample: '', about: 'напечатать, где игрок и что с ним' },
  js: { sample: '__spb.cars.length', about: 'вычислить выражение на странице и напечатать' },
};

/** Эти шаги понятны и без значения. */
const OPTIONAL = new Set(['car', 'state']);
const DEFAULT_LIMIT = 120;

export const parseStep = (text: string): Step => {
  const [, name, value = ''] = /^([a-z]+)(?::([\s\S]*))?$/.exec(text) ?? [];
  if (!name || !(name in STEPS)) throw Error(`Нет такого шага: ${text}. Есть: ${Object.keys(STEPS).join(', ')}`);
  if (!value && !OPTIONAL.has(name)) throw Error(`Шагу ${name} нужно значение, например ${name}:${STEPS[name].sample}`);
  return { name, value };
};

/** Разбирает командную строку: настройки начинаются с --, остальное шаги по порядку. */
export const parsePlan = (words: string[]): Plan => {
  const options: Plan['options'] = { battle: false, phone: false, build: true, url: null, query: '', limit: DEFAULT_LIMIT };
  const steps: Step[] = [];
  for (const word of words) {
    const [, flag, value] = /^--([a-z-]+)(?:=(.*))?$/.exec(word) ?? [];
    if (!flag) steps.push(parseStep(word));
    else if (flag === 'battle' || flag === 'phone') options[flag] = true;
    else if (flag === 'no-build') options.build = false;
    else if (flag === 'url' && value) options.url = value;
    else if (flag === 'query' && value) options.query = value;
    else if (flag === 'limit' && Number(value) > 0) options.limit = Number(value);
    else throw Error(`Нет такой настройки: ${word}`);
  }
  if (options.battle && options.url) throw Error('Бой проверяется только на своём сервере, без --url: на сайте играют люди');
  return { steps, options };
};

/** Клавиши и длительность из «KeyW+KeyD,2000». */
export const parseHold = (value: string) => {
  const [keys, time] = value.split(',');
  const duration = Number(time);
  if (!keys || !(duration > 0)) throw Error(`Нужны клавиши и время, например ${STEPS.hold.sample}`);
  return { keys: keys.split('+'), duration };
};
