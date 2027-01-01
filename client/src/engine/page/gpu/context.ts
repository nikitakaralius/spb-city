import type { Question, Questions } from './questions.ts';

/**
 * Игра в нескольких местах спрашивает сам WebGL: имя видеокарты, готовность, чтение буферов.
 * В новом движке WebGL нет, на эти вопросы отвечает заглушка.
 */
const RENDERER_NAME = 37446;
const VERTEX_BINDING = 34964;
const INDEX_BINDING = 34965;
const TIME_ELAPSED = 35007;
const QUERY_RESULT_AVAILABLE = 34919;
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
  questions: Questions;
  hasTimer: boolean;
  /** обвести следующее рисование вопросом, видно ли его */
  probe(isBegun: boolean): void;
  /** массив, который прямо сейчас уходит в видеокарту */
  uploading: ArrayBufferView | null;
  /** что-то ещё собирается в фоне */
  isBusy(): boolean;
  /** содержимое картинки, в которую рисуют, больше не нужно */
  forgetColor(): void;
  forgetDepth(): void;
}

export const createContext = (name: string, standIn: StandIn) => {
  const { questions } = standIn;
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
    QUERY_RESULT_AVAILABLE,
    ANY_SAMPLES_PASSED_CONSERVATIVE: 36202,
    getExtension: (extension: string) => {
      if (extension === 'WEBGL_debug_renderer_info') return { UNMASKED_RENDERER_WEBGL: RENDERER_NAME };
      if (extension === 'KHR_parallel_shader_compile') return {};
      if (extension === 'EXT_disjoint_timer_query_webgl2' && standIn.hasTimer) return { TIME_ELAPSED_EXT: TIME_ELAPSED, GPU_DISJOINT_EXT: 36795 };
      return null;
    },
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
      if (attachments.includes(36096)) standIn.forgetDepth();
    },
    isContextLost: () => false,
    getError: () => 0,
    createQuery: () => questions.create(),
    deleteQuery: () => {},
    beginQuery: (target: number, question: Question) => {
      if (target === TIME_ELAPSED) {
        questions.beginTime(question);
      } else {
        questions.askVisible(question);
        standIn.probe(true);
      }
    },
    endQuery: (target: number) => {
      if (target === TIME_ELAPSED) questions.endTime();
      else standIn.probe(false);
    },
    getQueryParameter: (question: Question, parameter: number) => {
      const answer = questions.answer(question);
      return parameter === QUERY_RESULT_AVAILABLE ? answer !== null : answer;
    },
    fenceSync: () => ({}),
    deleteSync: () => {},
    getSyncParameter: () => (standIn.isBusy() ? UNSIGNALED : SIGNALED),
    getProgramParameter: () => true,
    flush: () => {},
  };
  return context as unknown as WebGL2RenderingContext;
};
