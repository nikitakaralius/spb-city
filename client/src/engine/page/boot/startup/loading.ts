import { clamp } from '../../../shared/math/scalar.ts';
import { pendingTileJobs } from '../../../shared/tiles/tile-streaming.ts';
import { player } from '../../player/placement.ts';
import { isMobile } from '../../render/renderer.ts';
import { quickReadyRadii, tileStreamingState, tilesAround } from '../../tiles/tile-streaming.ts';
import { qualityLevel } from '../quality-level.ts';
import { quality } from '../quality.ts';
import type { ArrivedTile } from '../../tiles/tile-assembly/kit.ts';
import type { TileWorker } from '../../tiles/tile-streaming.ts';

/** Общее состояние загрузки: воркеры плиток и памятников, их очередь и то, без чего нельзя показать первый кадр. */
/** заказ рисунков фасадов и деревьев воркеру */
export interface TextureRequest {
  foliageAtlasSize: number;
}

/** всё, что собирается, пока город грузится */
export type Loading = ReturnType<typeof createLoading>;

export function createLoading(packedCity: Uint8Array<ArrayBuffer>, workerUrl: string, isUsualStart: boolean) {
  const arrivedTiles: ArrivedTile[] = [];
  tileStreamingState.queuedPayloadCount = () => arrivedTiles.length + pendingTileJobs.size;
  tileStreamingState.queuedPayloadCount.getCount = () => arrivedTiles.length;
  const startWorkerCount = isMobile
    ? navigator.deviceMemory! > 4 && cpuCoreCount() > 5 && !quality.weak
      ? 2
      : 1
    : clamp(cpuCoreCount() - 2, 2, [2, 3, 4][qualityLevel]);
  const readyRadii: [number, number] = quality.weak ? [380, 130] : isMobile ? (quickReadyRadii as [number, number]) : [900, qualityLevel < 1 ? 400 : 500];
  const firstTiles = isUsualStart ? tilesAround(player.x, player.y, ...readyRadii) : [];
  const isMemoryTight = isMobile && isUsualStart && !quality.wait && !(navigator.deviceMemory! > 4);
  return {
    packedCity,
    workerUrl,
    isUsualStart,
    readyRadii,
    firstTiles,
    arrivedTiles,
    tileWorkers: new Set<TileWorker>(),
    startWorkerCount,
    liveWorkerCount: startWorkerCount,
    onWorkerReady: null as (() => void) | null,
    isMemoryTight,
    // 0: памятники ждут первых плиток, 1: строятся памятники, воркеров плиток нет, 2: воркеры плиток возвращаются, 3: обычная работа
    landmarkStage: isMemoryTight ? 0 : 3,
    landmarkWorker: null as Worker | null,
    hasLandmarks: false,
    landmarksStoppedAt: 0,
    landmarksDoneAt: 0,
    landmarkStartX: 0,
    landmarkStartY: 0,
    textureRequest: null as TextureRequest | null,
    treePixels: null as Uint8Array | null,
    canApplyTreePixels: false,
    startupError: undefined as Error | undefined,
  };
}

const cpuCoreCount = () => navigator.hardwareConcurrency || 4;

/** сколько воркеров плиток держать, когда город уже построен */
export const steadyWorkerCount = () =>
  qualityLevel < 1 || (isMobile && !(navigator.deviceMemory! > 4)) ? 1 : cpuCoreCount() > 11 && !isMobile ? 3 : 2;
