import { tileIndexAt } from '../../../shared/city/grid.ts';
import { groundHeightAt } from '../../city/ground-height.ts';
import { walkersState } from '../../people/walkers/kit.ts';
import { isInsideLandmark, prepareWallSegments } from '../../player/collision.ts';
import { movementState } from '../../player/movement.ts';
import { player } from '../../player/placement.ts';
import { renderFrame, renderFrameState } from '../../render/render-frame.ts';
import { compileScheduler } from '../../render/shader-queue.ts';
import { sharedUniforms } from '../../render/shared-uniforms.ts';
import { tileStreamingState } from '../../tiles/tile-streaming.ts';
import { trafficLightState } from '../../traffic/signals.ts';
import { stepStreet, streetTrafficState } from '../../traffic/street-traffic.ts';
import { drawMinimap } from '../../ui/city-map.ts';
import { hudState } from '../../ui/hud.ts';
import { createWarmupRunner } from '../frame-scheduler.ts';
import { quality } from '../quality.ts';
import type { LoopState } from './frame-loop.ts';

/** Пока город закрыт заставкой, прогоняет по одному разу всё, что иначе дёрнуло бы первые кадры. */
export function createVeilWarmup(startSpot: LoopState['startSpot']) {
  const runWarmup = createWarmupRunner([
    () => {
      if (tileStreamingState.city.tram.length) {
        streetTrafficState.trams.signals ??= streetTrafficState.trafficSignals.list;
        streetTrafficState.trams.lightStateOf ??= (signal: number) => trafficLightState(sharedUniforms.uTime.value, signal);
        streetTrafficState.trams.step(0.05, player, false, groundHeightAt, () => {});
      }
      stepStreet(0.05);
    },
    () => hudState.placeScenes.warm(),
    () => quality.weak || void movementState.looseProps!.step(0.05, 1),
    () => {
      streetTrafficState.ships!.step(0.05, player);
    },
    () => renderFrameState.waterEffects.prepareShore(),
    () => {
      drawMinimap();
      return true;
    },
    () => quality.weak || void hudState.parkAnimals!.step(0.05),
  ]);
  let wallWarmupStep = 0;
  let isTextWarm = false;
  let veilFrameCount = 0;
  let androidVeilFrames = 0;
  const isAndroid = /Android/.test(navigator.userAgent);

  const warmText = () => {
    const textContext = document.createElement('canvas').getContext('2d')!;
    for (const fontWeight of [800, 700]) {
      textContext.font = fontWeight + ' 40px "Arial Narrow",Arial,sans-serif';
      textContext.fillText('Жщ «8»', 0, 40);
    }
  };

  return () => {
    veilFrameCount++;
    if (compileScheduler && isAndroid && androidVeilFrames < 70 && veilFrameCount % 2 && !compileScheduler.tapped) {
      androidVeilFrames++;
      renderFrame(0);
    } else if (veilFrameCount % 6 == 5 && walkersState.crowd) {
      walkersState.crowd.warm();
    } else if (
      veilFrameCount & 1 &&
      prepareWallSegments(tileIndexAt(startSpot[1] + (wallWarmupStep & 1 ? 40 : -40), startSpot[2] + (wallWarmupStep & 2 ? 40 : -40)), 1.5)
    ) {
      wallWarmupStep++;
    }
    tileStreamingState.treeField.warm();
    runWarmup();
    if (!isTextWarm) {
      isTextWarm = true;
      isInsideLandmark(startSpot[1], startSpot[2]);
      warmText();
    }
  };
}
