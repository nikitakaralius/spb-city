import { profile, hull } from '../../driving/garage.ts';
import { pushCircleOut } from './contacts.ts';
import type { CarGame } from '../car-drive.ts';
import type { Contacts } from './contacts.ts';
import type { GatherCollision } from './gather-collision.ts';

/** круги, которыми покрыт кузов: вдоль, поперёк, радиус */
export const bodyProbes: (readonly number[])[] = hull;

export type BodyFit = ReturnType<typeof createBodyFit>;

/** помещается ли кузов: касания препятствий и колёса над обрывом */
export function createBodyFit({ game, contacts, gatherCollision }: { game: CarGame; contacts: Contacts; gatherCollision: GatherCollision }) {
  const isDropOrStep = (x: number, y: number, ground: number) => {
    const height = game.ground(x, y, ground + 0.35);
    return height === null || height < ground - 0.8 || height > ground + 0.78;
  };
  const isWheelOverEdge = (x: number, y: number, heading: number, ground: number) => {
    const sinHeading = Math.sin(heading);
    const cosHeading = Math.cos(heading);
    return profile.wheels.some(([across, along]) =>
      isDropOrStep(x + sinHeading * along + cosHeading * across, y + cosHeading * along - sinHeading * across, ground));
  };
  const canPlaceCar = (x: number, y: number, heading: number, ground: number) => {
    gatherCollision(x, y, ground, 4);
    for (const [along, across, radius] of bodyProbes) {
      if (
        pushCircleOut(
          contacts,
          x + Math.sin(heading) * along + Math.cos(heading) * across,
          y + Math.cos(heading) * along - Math.sin(heading) * across,
          radius + 0.12,
        )
      ) {
        return false;
      }
    }
    return !isWheelOverEdge(x, y, heading, ground);
  };
  const hitAt = (x: number, y: number, heading: number, ground: number) => {
    gatherCollision(x, y, ground, 4);
    let worstHit = 0;
    for (const [along, across, radius] of bodyProbes) {
      worstHit = Math.max(
        worstHit,
        pushCircleOut(
          contacts,
          x + Math.sin(heading) * along + Math.cos(heading) * across,
          y + Math.cos(heading) * along - Math.sin(heading) * across,
          radius - 0.03,
        ),
      );
    }
    return worstHit || (isWheelOverEdge(x, y, heading, ground) ? 1 : 0);
  };
  return { isDropOrStep, isWheelOverEdge, canPlaceCar, hitAt };
}
