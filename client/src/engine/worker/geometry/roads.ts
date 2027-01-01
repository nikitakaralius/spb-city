import { addCarriageway } from './roads/carriageway.ts';
import { addRoadsides } from './roads/roadsides.ts';
import { addBarriers } from './roads/barriers.ts';
import { addBridgeUnderside } from './roads/bridge-underside.ts';
import { describeRoadDeck } from './roads/road-deck.ts';
import { createRoadSegment } from './roads/road-segment.ts';
import { createRoadNodes } from './roads/road-nodes.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { buildBridgeCeiling } from '../../shared/city/road-fixes.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE } from '../../shared/city/grid.ts';
import { releaseBuffer } from '../../shared/geometry/mesh-unpack.ts';
import { workerCityState } from '../tiles/worker-city.ts';
import { collectNearbySegments, probeCrossingRoads } from './roads/crossing-roads.ts';
import type { Road } from '../../shared/city/decode/roads-and-water.ts';
import type { TileMeshBuilder } from '../tiles/tile-geometry.ts';
import type { TramTrack } from '../../shared/driving/road-render.ts';

export { collectNearbySegments, probeCrossingRoads };

/** есть ли ломаная плитки ближе заданного радиуса */
export const isNearPath = (tile: number, x: number, y: number, radius: number) => {
  for (const line of workerCityState.tramTracksByTile.get(tile) || []) {
    for (let i = 0; i < line.length - 2; i += 2) {
      const ax = line[i] - x;
      const ay = line[i + 1] - y;
      const dx = line[i + 2] - line[i];
      const dy = line[i + 3] - line[i + 1];
      if (
        Math.min(ax, ax + dx) > radius ||
        Math.max(ax, ax + dx) < -radius ||
        Math.min(ay, ay + dy) > radius ||
        Math.max(ay, ay + dy) < -radius
      ) {
        continue;
      }
      let t = -(ax * dx + ay * dy) / (dx * dx + dy * dy + 1e-9);
      t = t < 0 ? 0 : t > 1 ? 1 : t;
      if (vectorLength(ax + dx * t, ay + dy * t) < radius) {
        return true;
      }
    }
  }
  return false;
};

/** поднимает линии плитки на высоту мостовых дорог */
export const liftLinesOntoBridges = (tile: number, roads: Road[], source = workerCityState.tramTracksByTile): TramTrack[] => {
  const decks: number[][] = [];
  for (const road of roads) {
    if (road.z && (road.roadClass <= 4 || road.trackLift) && road.roadClass > 0) {
      for (let i = 0, trackLift = road.trackLift || 0; i < road.points.length / 2 - 1; i++) {
        if (road.z[i] > 0.05 || road.z[i + 1] > 0.05) {
          decks.push([
            road.points[i * 2],
            road.points[i * 2 + 1],
            road.points[i * 2 + 2] - road.points[i * 2],
            road.points[i * 2 + 3] - road.points[i * 2 + 1],
            road.z[i] + trackLift,
            road.z[i + 1] + trackLift,
            road.w / 2 + 3,
          ]);
        }
      }
    }
  }
  return (source.get(tile) || []).map((line) => {
    if (!decks.length) {
      return [line, null];
    }
    const points: number[] = [];
    const heights: number[] = [];
    let isRaised = false;
    for (let i = 0; i < line.length - 2; i += 2) {
      const dx = line[i + 2] - line[i];
      const dy = line[i + 3] - line[i + 1];
      const segmentLength = vectorLength(dx, dy) || 0.01;
      const candidates = decks.filter(
        (deck) =>
          Math.abs(deck[2] * dx + deck[3] * dy) > 0.85 * segmentLength * vectorLength(deck[2], deck[3]) &&
          Math.max(deck[0], deck[0] + deck[2]) + deck[6] > Math.min(line[i], line[i + 2]) &&
          Math.min(deck[0], deck[0] + deck[2]) - deck[6] < Math.max(line[i], line[i + 2]) &&
          Math.max(deck[1], deck[1] + deck[3]) + deck[6] > Math.min(line[i + 1], line[i + 3]) &&
          Math.min(deck[1], deck[1] + deck[3]) - deck[6] < Math.max(line[i + 1], line[i + 3]),
      );
      const pieces = candidates.length ? Math.ceil(segmentLength / 3) : 1;
      for (let k = 0; k < pieces + (i == line.length - 4 ? 1 : 0); k++) {
        const x = line[i] + (dx * k) / pieces;
        const y = line[i + 1] + (dy * k) / pieces;
        let bestDistance = 1000000000;
        let height = 0;
        const underHeights: number[] = [];
        for (const deck of candidates) {
          const lengthSq = deck[2] * deck[2] + deck[3] * deck[3] + 1e-9;
          let t = ((x - deck[0]) * deck[2] + (y - deck[1]) * deck[3]) / lengthSq;
          if (t < -0.02 || t > 1.02) {
            continue;
          }
          t = t < 0 ? 0 : t > 1 ? 1 : t;
          const distance = vectorLength(deck[0] + deck[2] * t - x, deck[1] + deck[3] * t - y);
          const deckZ = deck[4] + (deck[5] - deck[4]) * t;
          if (distance < deck[6] - 1.5) {
            underHeights.push(deckZ);
          }
          if (distance < deck[6] && distance < bestDistance) {
            bestDistance = distance;
            height = deckZ;
          }
        }
        const nearestHeight = height;
        for (const other of underHeights) {
          if (other > height && other < nearestHeight + 0.12) {
            height = other;
          }
        }
        if (height > 0.02) {
          isRaised = true;
          height += 0.05;
        }
        points.push(x, y);
        heights.push(height);
      }
    }
    return isRaised ? [points, heights] : [line, null];
  });
};

export const cityBridgeCeiling = () => {
  const city = workerCityState.workerCity;
  if (!('ceiling' in city)) city.ceiling = buildBridgeCeiling(city.roads);
  return city.ceiling;
};

/** проезжая часть, тротуары, бордюры, перила и опоры моста */
export function addRoad(mesh: TileMeshBuilder, road: Road, originX: number, originY: number, tile: number) {
  if (road.own) {
    return;
  }
  const { nodeCount, nodes, roadLength } = createRoadNodes(road);
  const deck = describeRoadDeck(road, roadLength);
  const { outerHalf } = deck;
  const bridgeCeiling = road.isBridge && road.isOverWater && road.roadClass && !(road.peakHeight! > 2.7) ? cityBridgeCeiling() : null;
  const tileCenterX = CITY_MIN_X + ((tile % TILE_COLUMNS) + 0.5) * TILE_SIZE;
  const tileCenterY = CITY_MIN_Y + (((tile / TILE_COLUMNS) | 0) + 0.5) * TILE_SIZE;
  for (let i = 0; i < nodeCount - 1; i++) {
    const startNode = nodes[i];
    const endNode = nodes[i + 1];
    const midX = (startNode.x + endNode.x) / 2;
    const midY = (startNode.y + endNode.y) / 2;
    if (
      Math.abs(midX - tileCenterX) > TILE_SIZE / 2 ||
      Math.abs(midY - tileCenterY) > TILE_SIZE / 2 ||
      (!road.isBridge && ((!startNode.z && !endNode.z) || (deck.isFootway && startNode.z < 0.31 && endNode.z < 0.31)))
    ) {
      continue;
    }
    const segment = createRoadSegment({ startNode, endNode, mesh, originX, bridgeCeiling, originY, outerHalf, road, tile });

    if (!road.isBridge && startNode.z < .31 && endNode.z < .31) {
      segment.addStrip(startNode, endNode, -deck.halfWidth, deck.halfWidth, .05, 0, [70, 71, 74]);
      continue;
    }
    addCarriageway({ deck, segment, road, i, nodeCount, midX, midY });
    addRoadsides({ deck, segment, road, i, nodeCount, mesh });
    addBarriers({ deck, segment, road, i, mesh });
    addBridgeUnderside({ deck, segment, road, midX, midY, mesh, roadLength, i, nodeCount, originX, originY });
  }
}

/** проверка, является ли точка перекрёстком дорог */
export const makeJunctionTest = () => {
  const pointKey = (x: number, y: number) => Math.round(x * 4) * 200003 + Math.round(y * 4);
  const keys = new Float64Array(524288);
  const counts = new Uint8Array(524288);
  const slotOf = (key: number) => {
    let slot = ((Math.imul(key | 0, -1640531527) ^ (key / 65536)) >>> 13) & 524287;
    for (; counts[slot] && keys[slot] != key;) {
      slot = (slot + 1) & 524287;
    }
    return slot;
  };
  for (const road of workerCityState.workerCity.roads) {
    if (road.roadClass == 6) {
      continue;
    }
    const nodeCount = road.points.length / 2;
    for (let i = 0; i < nodeCount; i++) {
      const key = pointKey(road.points[i * 2], road.points[i * 2 + 1]);
      const slot = slotOf(key);
      keys[slot] = key;
      counts[slot] = Math.min(9, counts[slot] + (i == 0 || i == nodeCount - 1 ? 1 : 2));
    }
  }
  let junctionCount = 0;
  for (let i = 0; i < 524288; i++) {
    if (counts[i] > 2) {
      junctionCount++;
    }
  }
  const junctions = new Float64Array(junctionCount);
  junctionCount = 0;
  for (let i = 0; i < 524288; i++) {
    if (counts[i] > 2) {
      junctions[junctionCount++] = keys[i];
    }
  }
  junctions.sort();
  releaseBuffer(keys.buffer);
  releaseBuffer(counts.buffer);
  return (x: number, y: number) => {
    const key = pointKey(x, y);
    let low = 0;
    let high = junctions.length;
    for (; low < high;) {
      const mid = (low + high) >> 1;
      if (junctions[mid] < key) {
        low = mid + 1;
      } else {
        high = mid;
      }
    }
    return junctions[low] === key;
  };
};
