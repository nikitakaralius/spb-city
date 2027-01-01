import { planeAt } from '../round.ts';
import type { KeptPlace } from '../../engine/page/tiles/tile-streaming.ts';
import type { Round } from '../../net/protocol.ts';

/**
 * Где скоро окажется игрок. Весь бой это первый круг, а пока все собираются, ещё и путь самолёта:
 * маршрут сервер присылает сразу.
 */
export const placesAhead = ({ phase, flight, zone }: Round): KeptPlace[] => {
  if (phase === 'over') return [];
  const { x, y } = zone.from;
  const field = { x, y, height: 0 };
  if (phase === 'fight') return [field];
  return [field, planeAt(flight, flight.since), planeAt(flight, flight.until)].map(({ x, y, height }) => ({ x, y, height }));
};
