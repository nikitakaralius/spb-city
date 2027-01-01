import type { BuildingParts } from '../buildings.ts';
/** стена от точки до точки: низ, верх, флаги, вид и часть фасада */
export type AddWall = ReturnType<typeof createWallWriter>;

/** дописывает стену: шестнадцать чисел на отрезок */
export function createWallWriter({ building, wallData, originX, originY }: Pick<BuildingParts, 'building' | 'wallData' | 'originX' | 'originY'>) {
  const { facadeKind, buildingIndex, color, baseStyle, roll } = building;
  return (fromX: number, fromY: number, toX: number, toY: number, lowY: number, highY: number, wallFlags: number, kind = facadeKind, part = 2) =>
    wallData.push(
      fromX - originX,
      -(fromY - originY),
      toX - originX,
      -(toY - originY),
      lowY,
      highY,
      0,
      buildingIndex & 65535,
      color[0] & 255,
      color[1] & 255,
      color[2] & 255,
      baseStyle,
      wallFlags,
      (roll * 255) | 0,
      kind,
      part,
    );
}

/** стена на всё ребро */
export function addMainWall({ edge, building, ringIndex, wallData, originX, originY }: Pick<BuildingParts, 'edge' | 'building' | 'ringIndex' | 'wallData' | 'originX' | 'originY'>) {
  const { wallStyle, baseStyle, eaveY, color, wallFrom, wallTo, buildingIndex, roll, facadeKind, variant } = building;
  const { normalY, ay, by, ax, bx, archCode, flags, leftJoint, rightJoint, isEndWall } = edge;
  const isHistoricStyle = wallStyle < 2 || wallStyle == 6 || wallStyle == 10;
  const wallColor =
    baseStyle == 11 &&
    !ringIndex &&
    ((normalY < -0.25 && (ay + by) / 2 < 1230) ||
      (eaveY < 10 && ax < 0 && ay < 1500) ||
      (Math.max(ay, by) < 1120 && (ax > 100 || ax < -140)))
      ? [138, 127, 118]
      : color;
  wallData.push(
    ax - originX,
    -(ay - originY),
    bx - originX,
    -(by - originY),
    wallFrom,
    wallTo,
    archCode,
    buildingIndex & 65535,
    wallColor[0] & 255,
    wallColor[1] & 255,
    wallColor[2] & 255,
    wallStyle,
    flags,
    (roll * 255) | 0,
    isHistoricStyle ? leftJoint : facadeKind || variant,
    isHistoricStyle ? rightJoint : isEndWall,
  );
}

/** стена, разрезанная соседними домами: закрытые куски помечены флагом */
export function addSplitWall({ edge, building, spans, addWall }: Pick<BuildingParts, 'edge' | 'building' | 'spans' | 'addWall'>) {
  const { baseY, eaveY } = building;
  const { ax, bx, ay, by, flags, leftJoint, rightJoint } = edge;
  spans.forEach(([from, to, covered], spanIndex) =>
    addWall(
      ax + (bx - ax) * from,
      ay + (by - ay) * from,
      ax + (bx - ax) * to,
      ay + (by - ay) * to,
      baseY,
      eaveY,
      covered ? flags | 128 : flags & 127,
      spanIndex || covered ? 0 : leftJoint,
      spanIndex < spans.length - 1 || covered ? 0 : rightJoint,
    ),
  );
}
