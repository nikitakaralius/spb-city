import { BufferAttribute, BufferGeometry } from 'three';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { quayLampPoints } from './night-lights.ts';
import { mastWarningLights } from '../../shared/landmarks/southern-details.ts';
import { currentSky } from '../weather/day-state.ts';
import { sharedUniforms } from './shared-uniforms.ts';
import { renderer } from './renderer.ts';
import { detailTiles, tiles } from '../tiles/tile-streaming.ts';
import { player } from '../player/placement.ts';
import { collisionState } from '../player/collision.ts';
import { groundHeightState } from '../city/ground-height.ts';
import { hudState } from '../ui/hud.ts';
import { postPipeline } from './post-processing.ts';
import { clamp } from '../../shared/math/scalar.ts';
import type { Camera, Points, Scene, WebGLRenderTarget } from 'three';
import type { NewYearLights } from './new-year-lights.ts';
import type { NightLights } from './night-lights/create-night-lights.ts';

export const streetLightsState = {
  nightLights: null as NightLights | null,
  newYearLights: null as NewYearLights | null,
  newYearLampPoints: null as number[][] | null | undefined,
  lampMapTarget: undefined! as WebGLRenderTarget,
  lampMapScene: undefined! as Scene,
  lampMapCamera: undefined! as Camera,
  lampMapPoints: undefined! as Points,
  isLampMapDirty: true,
  isWaterOnMask: null! as (x: number, y: number) => boolean,
};

let lampData: Float32Array = null!;

let lampCount = 0;

let lampFrameCounter = 0;

let lampMapCenter = [1000000000, 0];

let isLampMapWinter = false;

const nearestLampScores = new Float64Array(10);

/** выбирает десять фонарей для отражений на мокрой земле */
export function updateNearestLamps() {
  if (currentSky.wet < 0.05 || currentSky.night < 0.05 || lampFrameCounter++ % 12) {
    return;
  }
  const lampUniforms = sharedUniforms.uLs.value;
  const yawSin = Math.sin(player.yaw);
  const yawCos = Math.cos(player.yaw);
  for (let slot = 0; slot < 10; slot++) {
    nearestLampScores[slot] = 1000000000;
    lampUniforms[slot].set(100000, 100000, 5, 0);
  }
  for (let lampIndex = 0; lampIndex < lampCount; lampIndex++) {
    const offset = lampIndex * 5;
    const dx = lampData[offset] - player.x;
    const dy = lampData[offset + 1] - player.y;
    const distance = vectorLength(dx, dy);
    const score = distance - (yawCos * dy + yawSin * dx) * 0.6;
    if (distance > 130 || score >= nearestLampScores[9]) {
      continue;
    }
    let slot = 9;
    for (; slot > 0 && nearestLampScores[slot - 1] > score;) {
      nearestLampScores[slot] = nearestLampScores[slot - 1];
      lampUniforms[slot].copy(lampUniforms[slot - 1]);
      slot--;
    }
    nearestLampScores[slot] = score;
    lampUniforms[slot].set(lampData[offset], -lampData[offset + 1], lampData[offset + 2], lampData[offset + 3] > 0.5 ? 0 : 1);
  }
}

/** рисует карту света: фонари, витрины, памятники, мост, сценки */
export function redrawLampMap() {
  if (currentSky.night < 0.02) {
    return;
  }
  const isWinter = currentSky.win > 0.4;
  if (
    !streetLightsState.isLampMapDirty &&
    isWinter == isLampMapWinter &&
    vectorLength(player.x - lampMapCenter[0], player.y - lampMapCenter[1]) < 60
  ) {
    return;
  }
  streetLightsState.isLampMapDirty = false;
  lampMapCenter = [player.x, player.y];
  isLampMapWinter = isWinter;
  const lightPoints = [];
  const pointSizes: number[] = [];
  const beamPoints = [];
  const lamps = (lampData ||= new Float32Array(15000));
  let lampTotal = 0;
  for (const tile of tiles.values()) {
    if (Math.abs(tile.originX + 250 - player.x) > 800 || Math.abs(tile.originY + 250 - player.y) > 800) {
      continue;
    }
    const tileLamps = tile.lamps;
    for (let i = 0; i < tileLamps.length; i += 5) {
      const isRoadLamp = tileLamps[i + 4] == 1 ? 1 : 0;
      const lampX = tile.originX + tileLamps[i] + Math.sin(tileLamps[i + 3]) * isRoadLamp * 1.7;
      const lampY = tile.originY - tileLamps[i + 2] - Math.cos(tileLamps[i + 3]) * isRoadLamp * 1.7;
      const mapX = (lampX - player.x) / 512;
      const mapY = (-lampY + player.y) / 512;
      if (lampTotal < 3000 && mapX * mapX + mapY * mapY < 0.95) {
        const offset = lampTotal++ * 5;
        lamps[offset] = lampX;
        lamps[offset + 1] = lampY;
        lamps[offset + 2] = tileLamps[i + 1] + (tileLamps[i + 4] > 0.5 ? 8.15 : 5.2);
        lamps[offset + 3] = isRoadLamp;
        lamps[offset + 4] = tileLamps[i + 1];
      }
      if (Math.abs(mapX) < 1.05 && Math.abs(mapY) < 1.05) {
        lightPoints.push(mapX, mapY, isRoadLamp);
        const beamCode = Math.floor((tileLamps[i + 3] + 3.15) / 6.28318);
        const beamShift = beamCode > 6 ? (beamCode * (beamCode > 13 ? 0.3 : 0.5)) / 512 : 0.02;
        const beamX = mapX + Math.sin(tileLamps[i + 3]) * beamShift;
        const beamY = mapY + Math.cos(tileLamps[i + 3]) * beamShift;
        if (beamCode > 6) {
          beamPoints.push(beamX, beamY);
        } else if (!isRoadLamp) {
          lightPoints.push(beamX, beamY, 2.3);
        }
      }
    }
  }
  {
    const signLights = [];
    for (const tile of detailTiles.values()) {
      if (tile.facadeLights) {
        for (let i = 0, facadeLights = tile.facadeLights; i < facadeLights.length; i += 7) {
          const mapX = (facadeLights[i] + facadeLights[i + 2] * 1.6 - player.x) / 512;
          const mapY = (player.y - facadeLights[i + 1] - facadeLights[i + 3] * 1.6) / 512;
          if (!(Math.abs(mapX) > 1 || Math.abs(mapY) > 1)) {
            if (!facadeLights[i + 6]) {
              pointSizes[lightPoints.length / 3] =
                ((Math.max(2.6, Math.min(facadeLights[i + 5], 7)) * 4) | 0) * 8 +
                Math.atan2(facadeLights[i + 3], facadeLights[i + 2]) +
                Math.PI;
            }
            lightPoints.push(
              mapX,
              mapY,
              -1 -
                (facadeLights[i + 6] < 0
                  ? 7
                  : facadeLights[i + 6] < 1
                    ? 0
                    : facadeLights[i + 6] < 2
                      ? 1
                      : 2 + (((facadeLights[i + 6] - 2) / 5) | 0)),
            );
            if (facadeLights[i + 6] && Math.abs(mapX) + Math.abs(mapY) < 0.7) {
              signLights.push(facadeLights.subarray(i, i + 7));
            }
          }
        }
      }
    }
    if (streetLightsState.nightLights) {
      streetLightsState.nightLights.neon(signLights);
    }
  }
  if (collisionState.landmarkOutlines) {
    for (const wallSegment of collisionState.landmarkOutlines) {
      const wallLength = vectorLength(wallSegment[2] - wallSegment[0], wallSegment[3] - wallSegment[1]);
      if (
        wallLength < 4 ||
        lightPoints.length > 24000 ||
        Math.abs(wallSegment[0] - player.x) > 520 ||
        Math.abs(wallSegment[1] - player.y) > 520
      ) {
        continue;
      }
      const pieceCount = Math.ceil(wallLength / 9);
      for (let pieceIndex = 0; pieceIndex < pieceCount; pieceIndex++) {
        const t = (pieceIndex + 0.5) / pieceCount;
        lightPoints.push(
          (wallSegment[0] + (wallSegment[2] - wallSegment[0]) * t - player.x) / 512,
          (player.y - wallSegment[1] - (wallSegment[3] - wallSegment[1]) * t) / 512,
          -8,
        );
      }
    }
  }
  if (vectorLength(player.x + 1400, player.y + 1190) < 600) {
    for (const [x, y] of quayLampPoints) {
      lightPoints.push((x - player.x) / 512, (player.y - y) / 512, -8);
    }
  }
  if (groundHeightState.palaceBridge) {
    for (let along = 4; along < groundHeightState.palaceBridge.bridgeLength; along += 24) {
      for (const side of [1, -1]) {
        const [worldX, worldZ] = groundHeightState.palaceBridge.fixedSpan!.w(along, side * 13);
        lightPoints.push((worldX - player.x) / 512, (worldZ + player.y) / 512, 0);
      }
    }
  }
  if (streetLightsState.newYearLampPoints) {
    for (const [x, y] of streetLightsState.newYearLampPoints) {
      if (lightPoints.length < 27000) {
        lightPoints.push((x - player.x) / 512, (player.y - y) / 512, -8);
      }
    }
  }
  if (hudState.placeScenes) {
    for (const { description: place } of hudState.placeScenes.entries) {
      const mapX = (place.x - player.x) / 512;
      const mapY = (player.y - place.y) / 512;
      const brightness = place.lit ?? 1;
      if (!brightness || !place.clear || place.z || place.roof || Math.abs(mapX) > 1 || Math.abs(mapY) > 1) {
        continue;
      }
      let nearestLamp = 1000000000;
      for (let i = 0; i < lightPoints.length; i += 3) {
        if (lightPoints[i + 2] < 2) {
          nearestLamp = Math.min(nearestLamp, vectorLength(lightPoints[i] - mapX, lightPoints[i + 1] - mapY) * 512);
        }
      }
      const glow = 0.75 * brightness * clamp((nearestLamp - 5) / 9, 0, 1);
      if (glow > 0.05) {
        lightPoints.push(mapX, mapY, 2 + glow);
      }
    }
  }
  for (let i = 0; i < beamPoints.length; i += 2) {
    pointSizes[lightPoints.length / 3] = isWinter ? 32 : 64;
    lightPoints.push(beamPoints[i], beamPoints[i + 1], -9);
  }
  lampCount = lampTotal;
  if (streetLightsState.nightLights) {
    streetLightsState.nightLights.near(lamps, lampTotal, player.x, player.y, 500);
  }
  postPipeline.lamps(lamps, lampTotal);
  streetLightsState.lampMapPoints.geometry.dispose();
  streetLightsState.lampMapPoints.geometry = new BufferGeometry()
    .setAttribute('position', new BufferAttribute(new Float32Array(lightPoints), 3))
    .setAttribute(
      'w',
      new BufferAttribute(
        Float32Array.from(
          {
            length: lightPoints.length / 3,
          },
          (unusedValue, pointIndex) => pointSizes[pointIndex] || 0,
        ),
        1,
      ),
    );
  streetLightsState.lampMapPoints.frustumCulled = false;
  sharedUniforms.uLampO.value.set(player.x - 512, -player.y - 512, 1024);
  renderer.setRenderTarget(streetLightsState.lampMapTarget);
  renderer.setClearColor(0, 1);
  renderer.clear();
  renderer.render(streetLightsState.lampMapScene, streetLightsState.lampMapCamera);
}

export const towerLightSpots: number[][] = [...mastWarningLights];
