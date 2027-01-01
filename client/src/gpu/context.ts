/**
 * Игра в нескольких местах спрашивает сам WebGL: имя видеокарты, готовность, чтение буферов.
 * В новом движке WebGL нет, на эти вопросы отвечает заглушка.
 */
const RENDERER_NAME = 37446;
const VERTEX_BINDING = 34964;
const INDEX_BINDING = 34965;
const UNSIGNALED = 37144;
const SIGNALED = 37145;

/** Настоящее имя видеокарты WebGPU скрывает, его знает запасной холст WebGL. */
export const readGpuName = () => {
  const gl = new OffscreenCanvas(1, 1).getContext('webgl2');
  const info = gl?.getExtension('WEBGL_debug_renderer_info');
  const name = gl ? String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)) : '';
  gl?.getExtension('WEBGL_lose_context')?.loseContext();
  return name;
};

export interface StandIn {
  /** массив, который прямо сейчас уходит в видеокарту */
  uploading: ArrayBufferView | null;
  /** что-то ещё собирается в фоне */
  isBusy(): boolean;
  /** содержимое картинки, в которую рисуют, больше не нужно */
  forgetColor(): void;
}

export const createContext = (name: string, standIn: StandIn) => {
  let bound: Uint8Array | null = null;
  const context = {
    SYNC_STATUS: 37140,
    SIGNALED,
    SYNC_GPU_COMMANDS_COMPLETE: 37143,
    FRAMEBUFFER: 36160,
    COLOR_ATTACHMENT0: 36064,
    DEPTH_ATTACHMENT: 36096,
    RENDERER: 7937,
    LINK_STATUS: 35714,
    QUERY_RESULT: 34918,
    QUERY_RESULT_AVAILABLE: 34919,
    ANY_SAMPLES_PASSED_CONSERVATIVE: 36202,
    getExtension: (extension: string) =>
      extension === 'WEBGL_debug_renderer_info' ? { UNMASKED_RENDERER_WEBGL: RENDERER_NAME } : extension === 'KHR_parallel_shader_compile' ? {} : null,
    getParameter: (parameter: number) => {
      if (parameter === RENDERER_NAME || parameter === 7937) return name;
      const source = standIn.uploading;
      // крышу плитки игра потом читает обратно, а свою копию отдаёт сразу после загрузки
      if ((parameter === VERTEX_BINDING || parameter === INDEX_BINDING) && source)
        return new Uint8Array(source.buffer, source.byteOffset, source.byteLength).slice();
      return 0;
    },
    bindBuffer: (_target: number, buffer: Uint8Array | null) => {
      bound = buffer;
    },
    getBufferSubData: (_target: number, offset: number, to: ArrayBufferView) => {
      new Uint8Array(to.buffer, to.byteOffset, to.byteLength).set(bound!.subarray(offset, offset + to.byteLength));
    },
    invalidateFramebuffer: (_target: number, attachments: number[]) => {
      if (attachments.includes(36064)) standIn.forgetColor();
    },
    isContextLost: () => false,
    getError: () => 0,
    createQuery: () => ({}),
    deleteQuery: () => {},
    beginQuery: () => {},
    endQuery: () => {},
    getQueryParameter: () => true,
    fenceSync: () => ({}),
    deleteSync: () => {},
    getSyncParameter: () => (standIn.isBusy() ? UNSIGNALED : SIGNALED),
    getProgramParameter: () => true,
    flush: () => {},
  };
  return context as unknown as WebGL2RenderingContext;
};
