import { room } from '../engine/page/race/mode.ts';
import { addRaceButton } from '../race/panel.ts';
import { addCars } from './menu/cars.ts';
import { listKeys } from './menu/hints.ts';
import { listenKeyboard } from './menu/keyboard.ts';
import { buildLayout, find, renderKeys } from './menu/layout.ts';
import { createPanel } from './menu/panel.ts';
import { listenPointer } from './menu/pointer.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';

const CITY_OFFER = ['Город в твоих руках', 'катер, полёт, шторм, ночь'];
const BATTLE_OFFER = ['Меню', ''];

export const startMenu = (game: Game, { allows = () => true }: { allows?: (action: string) => boolean } = {}) => {
  if (!room && allows('vehicle')) addCars(game);
  addRaceButton(room);
  if (!matchMedia('(pointer:fine)').matches) return;
  const [canvas, search, hint] = [find<HTMLCanvasElement>('#c'), find<HTMLInputElement>('#q'), find('#hint')];
  const { legend, tips, more } = buildLayout(allows('events') ? CITY_OFFER : BATTLE_OFFER);
  const panel = createPanel({ canvas, search, more });

  const update = () => {
    const keys = listKeys(hint.textContent, game.mode, allows);
    renderKeys(legend, keys.legend);
    renderKeys(tips, keys.tips);
  };
  new MutationObserver(update).observe(hint, { childList: true, characterData: true, subtree: true });
  update();

  listenPointer(panel, more);
  listenKeyboard(panel, !room && allows('search') ? search : null);
  const { open, close, isOpen } = panel;
  return { open, close, isOpen };
};
