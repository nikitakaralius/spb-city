import type { BufferAttribute, IUniform, InterleavedBuffer } from 'three';

export type UniformMap = { [name: string]: IUniform };

/** Массив вершин с отметками three, которых нет в его описании типов. */
export type UploadedBuffer = (BufferAttribute | InterleavedBuffer) & {
  isInstancedBufferAttribute?: boolean;
  isInstancedInterleavedBuffer?: boolean;
};
