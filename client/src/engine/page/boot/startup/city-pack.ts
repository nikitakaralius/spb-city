import { decodeCity } from '../../../shared/city/decode.ts';
import { patchDistrictBuilding } from '../../../shared/city/district-data.ts';
import { flattenWrongBuildings } from '../../../shared/city/flattened-buildings.ts';
import { tileIndexAt } from '../../../shared/city/grid.ts';
import { releaseBuffer } from '../../../shared/geometry/mesh-unpack.ts';
import { inflateRaw } from '../../city/binary-format.ts';
import { tileStreamingState } from '../../tiles/tile-streaming.ts';
import { base64ToBytes, queryElement } from '../page-context.ts';
import { reportOpenDuration } from '../quality.ts';
import { reportStage } from '../telemetry.ts';

/** достаёт со страницы и распаковывает данные города и код воркера */
declare global {
  /** город и воркер, если страница отдала их сама */
  var __pack: { worker: Uint8Array<ArrayBuffer>; city: Uint8Array<ArrayBuffer> } | undefined;
}

export async function unpackCity() {
  const embeddedPack = self.__pack;
  delete self.__pack;
  const packedWorker = embeddedPack ? embeddedPack.worker : base64ToBytes(queryElement('#worker').textContent!.trim());
  const packedCity = embeddedPack ? embeddedPack.city : base64ToBytes(queryElement('#city').textContent!.trim());
  for (const script of document.querySelectorAll('script')) {
    script.remove();
  }
  const [cityBytes, workerUrl] = await Promise.all([
    inflateRaw(packedCity),
    new Response(new Blob([packedWorker]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).blob().then((workerBlob) =>
      URL.createObjectURL(
        new Blob([workerBlob], { type: 'text/javascript' }),
      ),
    ),
  ]);
  return { packedCity, workerUrl, cityBytes };
}

/** разбирает данные города для страницы, байты после этого не нужны */
export function openCity(cityBytes: Uint8Array<ArrayBuffer>) {
  const decodeStart = performance.now();
  tileStreamingState.city = decodeCity(cityBytes, false);
  const decodeTime = performance.now() - decodeStart;
  reportOpenDuration(decodeTime);
  releaseBuffer(cityBytes.buffer);
  patchDistrictBuilding(tileStreamingState.city, tileIndexAt);
  flattenWrongBuildings(tileStreamingState.city, tileIndexAt);
  reportStage('open', 'd' + Math.round(decodeTime / 100));
}
