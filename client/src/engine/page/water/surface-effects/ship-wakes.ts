import { vectorLength } from '../../../shared/math/vector-length.ts';
import { sea } from '../waves.ts';
import { clearTarget, makeByteTarget, makeSingleMeshScene } from './pass-targets.ts';
import { WAKE_POINTS, createWakeMesh } from './wake-mesh.ts';
import type { Camera, RawShaderMaterial, WebGLRenderTarget } from 'three';
import type { Player } from '../../player/placement.ts';
import type { WaterUniforms } from './water-uniforms.ts';
import type { Renderer } from '../../gpu/renderer.ts';

/** сторона карты следов в метрах */
const WAKE_SPAN = 300;

/** след нового корабля: первые три точки за кормой */
/** след судна: где был нос в последние секунды */
export interface WakeTrail {
  pointsX: Float32Array;
  pointsY: Float32Array;
  pointTimes: Float32Array;
  pointCount: number;
  halfWidth: number;
  shipLength: number;
  speed: number;
  lastSeenFrame?: number;
  bowX?: number;
  by?: number;
  heading?: number;
}

/** место, время начала и сила */
export type SplashRing = [x: number, y: number, startTime: number, strength: number];

const startTrail = (bowX: number, bowY: number, heading: number, halfWidth: number, shipLength: number) => {
  const trail: WakeTrail = {
    pointsX: new Float32Array(WAKE_POINTS),
    pointsY: new Float32Array(WAKE_POINTS),
    pointTimes: new Float32Array(WAKE_POINTS),
    pointCount: 0,
    halfWidth,
    shipLength,
    speed: 0,
  };
  for (let i = 0; i < 3; i++) {
    trail.pointsX[i] = bowX - Math.sin(heading) * i * shipLength * 0.5;
    trail.pointsY[i] = bowY - Math.cos(heading) * i * shipLength * 0.5;
    trail.pointTimes[i] = sea.time - i;
    trail.pointCount++;
  }
  return trail;
};

/** кильватер кораблей и круги от всплесков, нарисованные в текстуру вокруг игрока */
interface ShipWakesParts {
  isMobile: boolean;
  player: Player;
  renderer: Renderer;
  uniforms: WaterUniforms;
  wakeMaterial: RawShaderMaterial;
  passCamera: Camera;
}

export function createShipWakes({ isMobile, player, renderer, uniforms, wakeMaterial, passCamera }: ShipWakesParts) {
  const [wakeScene, wakeMesh] = makeSingleMeshScene(wakeMaterial);
  const wakeStrips = createWakeMesh(wakeMesh.geometry);
  const wakeTrails = new Map<unknown, WakeTrail>();
  const splashRings: SplashRing[] = [];
  let wakeTarget: WebGLRenderTarget | null = null;
  let wakeFrame = 0;
  let frameCounter = 0;
  function trackShip(shipId: unknown, x: number, y: number, heading: number, halfWidth: number, shipLength: number, speed: number) {
    if (Math.abs(x - player.x) > 190 || Math.abs(y - player.y) > 190) {
      return;
    }
    let trail = wakeTrails.get(shipId);
    const bowX = x + Math.sin(heading) * shipLength * 0.46;
    const bowY = y + Math.cos(heading) * shipLength * 0.46;
    if (!trail) {
      if (wakeTrails.size > 13) {
        return;
      }
      trail = startTrail(bowX, bowY, heading, halfWidth, shipLength);
      wakeTrails.set(shipId, trail);
    }
    trail.lastSeenFrame = wakeFrame;
    trail.speed += (Math.abs(speed) - trail.speed) * 0.1;
    trail.bowX = bowX;
    trail.by = bowY;
    trail.heading = heading;
    if (vectorLength(bowX - trail.pointsX[0], bowY - trail.pointsY[0]) > 1.4 + shipLength * 0.05) {
      trail.pointsX.copyWithin(1, 0);
      trail.pointsY.copyWithin(1, 0);
      trail.pointTimes.copyWithin(1, 0);
      trail.pointsX[0] = bowX;
      trail.pointsY[0] = bowY;
      trail.pointTimes[0] = sea.time;
      trail.pointCount = Math.min(WAKE_POINTS, trail.pointCount + 1);
    }
  }
  function addSplashRing(x: number, y: number, strength = 1) {
    if (splashRings.length > 47) {
      splashRings.shift();
    }
    splashRings.push([x, y, sea.time, strength]);
  }
  const forgetOldWakes = () => {
    for (const [shipId, trail] of wakeTrails) {
      if (trail.lastSeenFrame! < wakeFrame - 1) {
        trail.speed *= 0.97;
        if (trail.lastSeenFrame! < wakeFrame - 400) {
          wakeTrails.delete(shipId);
        }
      }
    }
    for (let i = splashRings.length; i--;) {
      if (sea.time - splashRings[i][2] > 3.5 || sea.time < splashRings[i][2]) {
        splashRings.splice(i, 1);
      }
    }
  };
  function renderWakes() {
    if (isMobile && ++frameCounter % (player.eyeHeight > 30 ? 4 : 2)) {
      return;
    }
    wakeFrame++;
    forgetOldWakes();
    wakeStrips.reset();
    for (const trail of wakeTrails.values()) {
      wakeStrips.addTrail(trail);
    }
    for (const ring of splashRings) {
      wakeStrips.addSplashRing(ring);
    }
    if (!wakeStrips.upload()) {
      uniforms.uWkO.value.w = 0;
      return;
    }
    wakeTarget ??= makeByteTarget(512, 512);
    const texelSize = WAKE_SPAN / 512;
    uniforms.uWkO.value.set(
      Math.round(player.x / texelSize) * texelSize,
      Math.round(player.y / texelSize) * texelSize,
      1 / WAKE_SPAN,
      1 / 512,
    );
    clearTarget(renderer, wakeTarget);
    renderer.render(wakeScene, passCamera);
    uniforms.uWk.value = wakeTarget.texture;
  }
  return { trackShip, addSplashRing, renderWakes };
}
