/** Скачивает сжатый файл и распаковывает его на ходу. */
export const unpack = async (url: string, onProgress: (share: number) => void = () => {}) => {
  const response = await fetch(url);
  if (!response.ok || !response.body) throw Error(`${url}: ${response.status}`);
  const total = Number(response.headers.get('Content-Length'));
  let received = 0;
  const counted = response.body.pipeThrough(
    new TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>({
      transform(chunk, controller) {
        received += chunk.length;
        if (total) onProgress(Math.min(1, received / total));
        controller.enqueue(chunk);
      },
    }),
  );
  return new Response(counted.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
};
