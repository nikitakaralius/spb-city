import { CustomBlending, NoBlending } from 'three';
import type { Camera, InterleavedBufferAttribute, Mesh, Object3D, RawShaderMaterial } from 'three';
import type { Overlay } from '../../src/engine/page/gpu/overlay.ts';

/** один вызов рисования: вершина это список её атрибутов */
export interface DrawCall {
  layer: string;
  count: number;
  vertices: number[][][];
  uniforms: Record<string, number[]>;
  depth: boolean;
  blend: number[] | null;
}

const SIGNS = { solid: 'uniform sun: vec3f', smoke: 'uniform soft: f32', lens: 'discard', reticle: 'fwidth' };
/** Так в эталонах записано: краска ложится на старую с учётом своей прозрачности. */
const OVER = [2048, 4096];

const layerOf = (source: string) => (Object.keys(SIGNS) as (keyof typeof SIGNS)[]).find((name) => source.includes(SIGNS[name])) ?? 'glow';

const readMesh = ({ geometry, material: one }: Mesh): DrawCall => {
  const material = one as RawShaderMaterial;
  const attributes = Object.values(geometry.attributes) as InterleavedBufferAttribute[];
  const data = (attributes[0].data.array as Float32Array).slice();
  const { stride } = attributes[0].data;
  const count = Math.min(geometry.drawRange.count, data.length / stride);
  const copy = (value: unknown) => (typeof value === 'number' ? value : [...(value as number[])]);
  return {
    layer: layerOf(material.vertexShader + material.fragmentShader),
    count,
    get vertices() {
      return Array.from({ length: count }, (_, i) => attributes.map(({ offset, itemSize }) => Array.from(data.subarray(i * stride + offset, i * stride + offset + itemSize))));
    },
    uniforms: Object.fromEntries(Object.entries(material.uniforms).map(([name, { value }]) => [name, copy(value)])) as DrawCall['uniforms'],
    depth: material.depthTest,
    blend: material.blending === CustomBlending ? OVER : material.blending === NoBlending ? null : [],
  };
};

/** Поддельный холст поверх игры: записывает, что на нём нарисовали, вместе со значениями на этот момент. */
export const createOverlayDouble = () => {
  let draws: DrawCall[] = [];
  let size: number[] = [];
  const createOverlay = (canvas: HTMLCanvasElement): Overlay => ({
    setSize(width, height) {
      Object.assign(canvas, { width, height });
      size = [width, height];
    },
    render: (scene: Object3D, _camera: Camera) => void draws.push(...(scene.children as Mesh[]).map(readMesh)),
    prepare: () => true,
  });
  return {
    createOverlay,
    viewport: () => [0, 0, ...size],
    /** Отдаёт накопленные вызовы рисования и начинает запись заново. */
    take() {
      const taken = draws;
      draws = [];
      return taken;
    },
  };
};
