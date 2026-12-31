import type { Line } from '../world/rope-layer.ts';
import type { Peer } from './peers.ts';
import type { Rope, ServerMessage } from './protocol.ts';

type Holder = Pick<Peer, 'id' | 'x' | 'y' | 'height' | 'yaw' | 'mode' | 'health'>;

/** Дольше трос не держит. Весть о том, что его отпустили, может и не дойти. */
const LONGEST = 3000;
const HAND = { side: 0.28, height: 1.25 };

/** Тросы крюков других игроков. */
export const createRopes = () => {
  const held = new Map<number, Rope & { until: number }>();
  return {
    receive(message: ServerMessage, now: number) {
      if (message.type === 'left') held.delete(message.id);
      if (message.type !== 'roped') return;
      if (message.rope.held) held.set(message.id, { ...message.rope, until: now + LONGEST });
      else held.delete(message.id);
    },
    clear: () => held.clear(),
    lines: (peers: Holder[], now: number): Line[] =>
      peers.flatMap(({ id, x, y, height, yaw, mode, health }) => {
        const rope = held.get(id);
        if (!rope || rope.until < now || mode !== 'walk' || !health) return [];
        const hand = [x + Math.cos(yaw) * HAND.side, height + HAND.height, -(y - Math.sin(yaw) * HAND.side)];
        return [{ from: hand, to: [rope.x, rope.height, -rope.y] }];
      }),
  };
};
