import { voLayer, voFit } from '../../facades/layer.ts';
import { facadeKindOf } from '../../geometry/buildings/add-building-roof.ts';
import { buildingRings } from '../tile-geometry.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import { buildingSeed } from '../../geometry/buildings/kit.ts';
import { isRareFacade, wallColorOf, facadeGrid, isStreetFacade, pickBayWindows } from '../../geometry/facades.ts';
import { makeNeighbourHeightProbe, findTurretCorner, isEdgeBlocked, shopfrontKind, streetFrontKind } from '../../geometry/buildings.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { addWindowTrim, noShopfrontZones } from '../../props/shop-windows.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** наличники, карнизы и прочая лепнина уличных фасадов */
export function placeWindowTrim({ busy, first, buildings, tile, segments, addInstance }: Pick<StreetTileParts, 'busy' | 'first' | 'buildings' | 'tile' | 'segments' | 'addInstance'>) {
  if (first >= 0) {
    for (let buildingIndex = first; buildingIndex < first + buildings.countInTile[tile]; buildingIndex++) {
      const style = buildings.style[buildingIndex];
      const baseY = buildings.baseHeightQuarters[buildingIndex] / 4;
      const height = buildings.heightQuarters[buildingIndex] / 4 - baseY;
      if (
        style > 1 ||
        baseY >= 1 ||
        buildings.flags[buildingIndex] & 1 ||
        buildings.flags[buildingIndex] & 2 ||
        height < 6 ||
        facadeKindOf(buildingIndex)
      ) {
        continue;
      }
      const outline = buildingRings(buildingIndex)[0];
      const pointCount = outline.length;
      const roll = hash01(buildingSeed(buildingIndex), 1);
      if (isRareFacade(style, height, roll)) {
        continue;
      }
      const isWallBlocked = makeNeighbourHeightProbe(buildingIndex);
      const turretEdge = findTurretCorner(buildingIndex, outline, height, segments, isWallBlocked);
      const arches = buildings.arch.get(buildingIndex) || [];
      const wallColor = wallColorOf(buildingIndex, style, roll, 0);
      const outShift = (((buildingIndex & 65535) * 0.618) % 1) * 0.05;
      for (let i = 0; i < pointCount; i += 2) {
        const next = (i + 2) % pointCount;
        const ax = outline[i];
        const ay = outline[i + 1];
        const edgeLength = vectorLength(outline[next] - ax, outline[next + 1] - ay);
        const owned = voLayer && voLayer.owner(buildings, buildingIndex, outline, i);
        if (edgeLength < 4 || (owned && !owned.house.fit) || isEdgeBlocked(isWallBlocked, outline, i)) {
          continue;
        }
        const frontKind = shopfrontKind(buildingIndex, style, streetFrontKind(outline, i, segments));
        if (!(frontKind & 4) && style != 1) {
          continue;
        }
        const dirX = (outline[next] - ax) / edgeLength;
        const dirY = (outline[next + 1] - ay) / edgeLength;
        const nx = dirY;
        const ny = -dirX;
        const grid = facadeGrid(edgeLength, height, style, roll);
        const bayWindows =
          frontKind || (style == 1 && isStreetFacade(outline, i, segments))
            ? pickBayWindows(buildingIndex, i, edgeLength, height, style, outline, isWallBlocked)
            : [];
        const angle = Math.atan2(nx, -ny);
        const from = turretEdge >= 0 && i == (turretEdge + 2) % pointCount ? 3.4 : 0;
        const to = edgeLength - (i == turretEdge ? 3.4 : 0);
        const edgeArches = arches.filter((arch: number[]) => arch[0] == i / 2);
        addWindowTrim(
          (kind: string, along: number, y: number, scaleX: number, extra: number, scaleY = 1, scaleZ = 1) =>
            owned ? voFit(busy, owned, [ax, ay], along, Math.floor((y - grid.firstFloorY - .25) / grid.floorHeight), kind, scaleX,
              (x: number, y: number, h: number, width: number, scale: number) => addInstance(kind, x, y, h, angle, width, scaleY * scale, scaleZ, extra)) :
            addInstance(
              kind,
              ax + dirX * along + nx * outShift,
              ay + dirY * along + ny * outShift,
              y,
              angle,
              scaleX,
              scaleY,
              scaleZ,
              extra,
            ),
          {
            facadeLength: edgeLength,
            style,
            baseY,
            houseSeed: grid.seed,
            g: grid,
            col: wallColor,
            shop: frontKind & 8 && !buildings.noShops[buildingIndex],
            ok: (along: number, isOnWall: number, halfWidth: number) =>
              !noShopfrontZones.some((circle) => vectorLength(ax + dirX * along - circle[0], ay + dirY * along - circle[1]) < circle[2]) &&
              (isOnWall
                ? along - halfWidth > from &&
                  along + halfWidth < to &&
                  !bayWindows.some(
                    (bayWindow) => along + halfWidth > bayWindow[0] - 0.3 && along - halfWidth < bayWindow[0] + bayWindow[1] + 0.3,
                  )
                : !edgeArches.some((arch: number[]) => Math.abs(arch[1] - along) < halfWidth + 2.4)),
          },
        );
      }
    }
  }
}
