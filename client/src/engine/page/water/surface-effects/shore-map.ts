import { vectorLength } from '../../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE, tileIndexAt } from '../../../shared/city/grid.ts';
import { sea } from '../waves.ts';
import { clearTarget, makeByteTarget, makeSingleMeshScene } from './pass-targets.ts';
import { flowAt } from './river-flow.ts';
import { SHORE_REACH, SHORE_SPAN, createShoreQuads } from './shore-quads.ts';
import type { Buildings } from '../../../shared/city/decode/buildings.ts';
import type { Camera, RawShaderMaterial, WebGLRenderTarget } from 'three';
import type { City } from '../../../shared/city/decode.ts';
import type { PierIndex } from '../../city/bridge-piers.ts';
import type { Player } from '../../player/placement.ts';
import type { ShoreQuads } from './shore-quads.ts';
import type { WaterObstacleTest } from '../../city/water-obstacles.ts';
import type { WaterUniforms } from './water-uniforms.ts';
import type { Renderer } from '../../gpu/renderer.ts';

const findTilesAround = (centerX: number, centerY: number) => {
  const tileKeys = new Set<number>();
  for (let j = -2; j < 3; j++) {
    for (let i = -2; i < 3; i++) {
      tileKeys.add(tileIndexAt(centerX + i * 260, centerY + j * 260));
    }
  }
  return tileKeys;
};

const isOnTileEdge = (a: number, b: number, edge: number) => Math.abs(a - edge) < 0.35 && Math.abs(b - edge) < 0.35;

/** берега рек и каналов в клетке, без разрезов по её границам */
const addWaterEdges = ({ addShoreSegment }: ShoreQuads, city: City, tileKey: number) => {
  const tileX = CITY_MIN_X + (tileKey % TILE_COLUMNS) * TILE_SIZE;
  const tileY = CITY_MIN_Y + ((tileKey / TILE_COLUMNS) | 0) * TILE_SIZE;
  for (const waterPolygon of city.waterByTile.get(tileKey) || []) {
    const points = waterPolygon.outline;
    const coordCount = points.length;
    for (let i = 0; i < coordCount; i += 2) {
      const next = (i + 2) % coordCount;
      const ax = points[i];
      const ay = points[i + 1];
      const bx = points[next];
      const by = points[next + 1];
      if (!(
        isOnTileEdge(ax, bx, tileX) ||
        isOnTileEdge(ax, bx, tileX + TILE_SIZE) ||
        isOnTileEdge(ay, by, tileY) ||
        isOnTileEdge(ay, by, tileY + TILE_SIZE)
      )) {
        addShoreSegment(ax, ay, bx, by, 0);
      }
    }
  }
};

/** след течения за опорой моста: возвращает его начало, направление и полуширину */
const addPierWake = ({ addQuad }: ShoreQuads, [x, y, axisX, axisY, halfA, halfB]: number[], flow: number[]) => {
  const isBLonger = halfB >= halfA;
  const halfLong = isBLonger ? halfB : halfA;
  const halfShort = isBLonger ? halfA : halfB;
  let dirX = isBLonger ? -axisY : axisX;
  let dirY = isBLonger ? axisX : axisY;
  if (dirX * flow[0] + dirY * flow[1] < 0) {
    dirX = -dirX;
    dirY = -dirY;
  }
  const startX = x - dirX * halfLong;
  const startY = y - dirY * halfLong;
  const toWorld = (along: number, across: number) => [startX + dirX * along - dirY * across, startY + dirY * along + dirX * across];
  const spread = halfShort + 14;
  const tailLength = halfLong * 2 + 46;
  addQuad(
    [2, halfShort + 0.3],
    [toWorld(-4, spread), toWorld(tailLength, spread), toWorld(tailLength, -spread), toWorld(-4, -spread)],
    [startX, startY, dirX, dirY],
  );
  return [startX, startY, dirX, dirY, halfShort];
};

/** в наводнение берегом становятся и стены домов */
const addFloodedBuildings = ({ addShoreSegment }: ShoreQuads, buildings: Buildings, tileKeys: Set<number>, centerX: number, centerY: number) => {
  const BUILDING_RADIUS = 330;
  for (const tileKey of tileKeys) {
    const firstBuilding = buildings.firstInTile[tileKey];
    if (firstBuilding >= 0) {
      for (let b = firstBuilding; b < firstBuilding + buildings.countInTile[tileKey]; b++) {
        if (!(buildings.baseHeightQuarters[b] > 8)) {
          for (let r = buildings.firstRing[b]; r < buildings.firstRing[b + 1]; r++) {
            const ringStart = buildings.ring[r];
            const ringEnd = buildings.ring[r + 1];
            if (!(
              Math.abs(buildings.pointX[ringStart] - centerX) > BUILDING_RADIUS ||
              Math.abs(buildings.pointY[ringStart] - centerY) > BUILDING_RADIUS
            )) {
              for (let i = ringStart, j = ringEnd - 1; i < ringEnd; j = i++) {
                addShoreSegment(buildings.pointX[j], buildings.pointY[j], buildings.pointX[i], buildings.pointY[i], 1);
              }
            }
          }
        }
      }
    }
  }
};

/** карта расстояний до берега вокруг игрока */
interface ShoreMapParts {
  city: City;
  player: Player;
  renderer: Renderer;
  uniforms: WaterUniforms;
  shoreMaterial: RawShaderMaterial;
  passCamera: Camera;
  waterObstacles: PierIndex;
  floatingBoxes: WaterObstacleTest;
}

export function createShoreMap({
  city,
  player,
  renderer,
  uniforms,
  shoreMaterial,
  passCamera,
  waterObstacles,
  floatingBoxes,
}: ShoreMapParts) {
  const [shoreScene, shoreMesh] = makeSingleMeshScene(shoreMaterial);
  /** следы за опорами мостов: начало, направление, полуширина */
  const pierWakes: number[][] = [];
  let shoreTarget: WebGLRenderTarget | null = null;
  let shoreCenter: [x: number, y: number, isFlooded: boolean] | null = null;
  const addPiers = (quads: ShoreQuads, centerX: number, centerY: number) => {
    pierWakes.length = 0;
    for (const pier of waterObstacles.all) {
      const [x, y] = pier;
      if (Math.abs(x - centerX) > SHORE_REACH || Math.abs(y - centerY) > SHORE_REACH) {
        continue;
      }
      quads.addBoxOutline(pier);
      const flow = flowAt(x, y);
      if (flow) {
        pierWakes.push(addPierWake(quads, pier, flow));
      }
    }
  };
  const collectShores = (centerX: number, centerY: number, isFlooded: boolean) => {
    const quads = createShoreQuads(centerX, centerY);
    const tileKeys = findTilesAround(centerX, centerY);
    for (const tileKey of tileKeys) {
      addWaterEdges(quads, city, tileKey);
      for (const box of floatingBoxes.list!(tileKey)) {
        if (!box[6]) {
          quads.addBoxOutline(box);
        }
      }
    }
    addPiers(quads, centerX, centerY);
    if (isFlooded) {
      addFloodedBuildings(quads, city.buildings, tileKeys, centerX, centerY);
    }
    return quads;
  };
  function updateShoreMap() {
    const isFlooded = sea.floodAmount > 0.02;
    if (
      ((shoreCenter ? vectorLength(player.x - shoreCenter[0], player.y - shoreCenter[1]) : 1000000000) < (isFlooded ? 90 : 180) &&
        shoreCenter![2] == isFlooded) ||
      player.eyeHeight > 900
    ) {
      return;
    }
    shoreTarget ??= makeByteTarget(1024, 1024);
    const centerX = Math.round(player.x);
    const centerY = Math.round(player.y);
    shoreCenter = [centerX, centerY, isFlooded];
    const quads = collectShores(centerX, centerY, isFlooded);
    const geometry = quads.buildGeometry();
    shoreMesh.geometry.dispose();
    shoreMesh.geometry = geometry;
    uniforms.uShO.value.set(centerX, centerY, 1 / SHORE_SPAN, 1 / 1024);
    clearTarget(renderer, shoreTarget);
    if (quads.indices.length) {
      renderer.render(shoreScene, passCamera);
    }
    geometry.dispose();
    uniforms.uShr.value = shoreTarget.texture;
  }
  return { pierWakes, updateShoreMap };
}
