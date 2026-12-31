const ANYWHERE = null;

/**
 * Что из умений города остаётся в бою и в каких режимах игрока.
 * Чего здесь нет, то не работает ни с клавиатуры, ни с экрана, а кнопок и подсказок у него нет.
 * Имена действий: src/engine/page/ui/controls/actions.ts.
 */
const ALLOWED: Record<string, string[] | null> = {
  grapple: ['walk', 'roof'],
  car: ['walk', 'car'],
  walk: ['car', 'roof'],
  map: ANYWHERE,
  sound: ANYWHERE,
  graphics: ANYWHERE,
  hide: ANYWHERE,
};

/** Можно ли действие в этом режиме игрока. Без режима отвечает, бывает ли оно в бою вообще. */
export const isAllowed = (action: string, mode?: string) =>
  Object.hasOwn(ALLOWED, action) && (ALLOWED[action] === ANYWHERE || mode === undefined || ALLOWED[action]!.includes(mode));
