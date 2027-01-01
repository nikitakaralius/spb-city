/** действия города, которые можно запретить целиком: какой клавишей и какими кнопками они вызываются */
const KEYS: Record<string, string> = {
  KeyF: 'car',
  KeyG: 'walk',
  KeyJ: 'fly',
  KeyZ: 'jet',
  KeyB: 'boat',
  KeyM: 'map',
  KeyT: 'time',
  KeyR: 'weather',
  KeyU: 'flood',
  KeyN: 'bridge',
  KeyY: 'salute',
  KeyL: 'labels',
  KeyV: 'sound',
  Minus: 'sound',
  Equal: 'sound',
  NumpadSubtract: 'sound',
  NumpadAdd: 'sound',
  KeyH: 'hide',
  KeyO: 'graphics',
  Backspace: 'road',
  Slash: 'search',
  Enter: 'search',
};

const BUTTONS: Record<string, string> = {
  '#mm [data-m=car]': 'car',
  '#mm [data-m=walk]': 'walk',
  '#mm [data-m=fly]': 'fly',
  '#mm [data-m=boat]': 'boat',
  '#mt': 'time',
  '#mw': 'weather',
  '#mv': 'events',
  '#s': 'search',
  '#gr': 'return',
  '#edge': 'jump',
  '#road': 'road',
  '#metro': 'metro',
  '#note': 'finds',
};

/** какое действие вызывает клавиша; в машине L меняет вид, а не подписи */
export const actionOfKey = (keyCode: string, mode: string) => (keyCode == 'KeyL' && mode == 'car' ? undefined : KEYS[keyCode]);

/** прячет кнопки запрещённых действий, что бы их ни пыталось показать */
export function hideForbiddenButtons(isAllowed: (action: string) => boolean) {
  const forbidden = Object.keys(BUTTONS).filter((selector) => !isAllowed(BUTTONS[selector]));
  if (!forbidden.length) {
    return;
  }
  const style = document.createElement('style');
  style.textContent = `:is(${forbidden.join()}){display:none!important}`;
  document.head.append(style);
}

/** убирает из подсказки клавиши запрещённых действий */
export const keepAllowedHints = (hint: string, mode: string, isAllowed: (action: string, mode: string) => boolean) =>
  hint
    .split(/,\s+(?=[^,]*—)/)
    .filter((part: string) => {
      const action = actionOfKey('Key' + part.split(/\s/)[0], mode);
      return !action || isAllowed(action, mode);
    })
    .join(', ');
