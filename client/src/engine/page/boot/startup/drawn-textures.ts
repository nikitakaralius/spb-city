import { DataTexture, LinearFilter, LinearMipmapLinearFilter, RGBAFormat } from 'three';
import { releaseBuffer } from '../../../shared/geometry/mesh-unpack.ts';
import { sharedUniforms } from '../../render/shared-uniforms.ts';
import { isMobile } from '../../render/renderer.ts';
import { tileStreamingState } from '../../tiles/tile-streaming.ts';
import { qualityLevel } from '../quality-level.ts';
import { reportStage } from '../telemetry.ts';
import type { Loading } from './loading.ts';

/** картинка деревьев из воркера попадает в поле деревьев */
export function applyTreePixels(loading: Loading) {
  tileStreamingState.treeField.setTreeTexture(loading.treePixels as Uint8Array<ArrayBuffer>);
  loading.treePixels = null;
}

/** принимает нарисованные воркером фасады и деревья */
export function applyDrawnTextures(loading: Loading, messageEvent: MessageEvent<Uint8Array[]>) {
  const facadeTexture = new DataTexture(messageEvent.data[0], 1024, 1536, RGBAFormat);
  facadeTexture.magFilter = LinearFilter;
  facadeTexture.minFilter = LinearMipmapLinearFilter;
  facadeTexture.generateMipmaps = true;
  facadeTexture.needsUpdate = true;
  facadeTexture.onUpdate = () => {
    releaseBuffer(facadeTexture.image.data?.buffer);
    facadeTexture.image.data = null;
  };
  sharedUniforms.uFa.value?.dispose?.();
  sharedUniforms.uFa.value = facadeTexture;
  loading.treePixels = messageEvent.data[1];
  reportStage('tex');
  if (isMobile && loading.canApplyTreePixels) {
    applyTreePixels(loading);
  }
}

/** рисунки фасадов и деревьев: на компьютере своим воркером, на телефоне заодно с памятниками */
export function startDrawnTextures(loading: Loading) {
  loading.textureRequest = {
    foliageAtlasSize: isMobile || (qualityLevel < 1 && innerWidth < 900) ? 1024 : 2048,
  };
  if (!isMobile) {
    const textureWorker = new Worker(loading.workerUrl);
    textureWorker.onerror = (errorEvent) => {
      textureWorker.terminate();
      loading.startupError = new Error('рисунки: ' + errorEvent.message);
    };
    textureWorker.onmessage = (messageEvent) => {
      textureWorker.terminate();
      applyDrawnTextures(loading, messageEvent);
    };
    textureWorker.postMessage(loading.textureRequest);
  }
}
