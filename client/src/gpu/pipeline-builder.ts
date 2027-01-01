/** wgpu умеет собирать конвейер только сразу, и кадр на это время встаёт. Браузер умеет и в фоне. */
interface Order {
  device: GPUDevice;
  description: GPURenderPipelineDescriptor;
}

type State = { kind: 'direct' } | { kind: 'record'; order: Order | null } | { kind: 'replay'; pipeline: GPURenderPipeline };

/** Вклинивается между wgpu и браузером: запоминает описание конвейера, а потом подставляет собранный в фоне. */
export const createPipelineBuilder = (prototype: GPUDevice) => {
  const createNow = prototype.createRenderPipeline;
  let state: State = { kind: 'direct' };
  let pending = 0;

  prototype.createRenderPipeline = function (this: GPUDevice, description) {
    if (state.kind === 'replay') return state.pipeline;
    if (state.kind === 'direct') return createNow.call(this, description);
    state.order = { device: this, description };
    return {} as GPURenderPipeline;
  };

  const during = (next: State, build: () => number) => {
    state = next;
    try {
      return build();
    } finally {
      state = { kind: 'direct' };
    }
  };

  return {
    get pending() {
      return pending;
    },
    /** build строит конвейер и отдаёт его номер: первый раз вхолостую, второй раз с готовым. */
    start: (build: () => number, free: (id: number) => void, done: (id: number) => void) => {
      const record: State = { kind: 'record', order: null };
      free(during(record, build));
      const { device, description } = record.order!;
      pending++;
      device.createRenderPipelineAsync(description).then(
        (pipeline) => {
          pending--;
          done(during({ kind: 'replay', pipeline }, build));
        },
        (error: unknown) => {
          pending--;
          console.error(`Конвейер не собрался: ${error}`);
        },
      );
    },
  };
};

export type PipelineBuilder = ReturnType<typeof createPipelineBuilder>;
