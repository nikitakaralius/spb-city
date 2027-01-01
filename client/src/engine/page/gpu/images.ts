import { CanvasTexture, DepthTexture, UnsignedShort4444Type, UnsignedShort5551Type } from 'three';
import { describeSampling, expandShorts, samplingKey, textureFormat } from './formats.ts';
import type { Engine } from './engine.ts';
import type { Texture, WebGLRenderTarget } from 'three';

/** Картинка в видеокарте. */
export interface StoredImage {
  id: number;
  version: number;
  format: string;
  /** в какой отправке её уже читают */
  usedIn: number;
  hasMips: boolean;
}

/** Куда рисуют: картинка цвета, глубина и, если есть сглаживание, их крупные черновики. */
export interface StoredTarget {
  target: WebGLRenderTarget | null;
  width: number;
  height: number;
  samples: number;
  format: string;
  /** картинка с результатом */
  color: number;
  /** четыре точки на каждую, 0 без сглаживания */
  draft: number;
  depth: number;
  depthFormat: string;
  /** глубина, которую потом читают шейдеры, 0 если её никто не читает или черновика нет */
  readDepth: number;
  hasMips: boolean;
}

interface Parts {
  engine: Engine;
  features: string[];
  flush(): void;
  turn(): number;
  discard(id: number): void;
  /** движку: построить уменьшенные копии */
  shrink(id: number): void;
}

interface Pixels {
  data?: ArrayBufferView | null;
  width: number;
  height: number;
  depth?: number;
}

const mipsFor = (width: number, height: number) => Math.floor(Math.log2(Math.max(width, height))) + 1;

const needsMips = (texture: Texture) => texture.generateMipmaps && texture.minFilter !== 1003 && texture.minFilter !== 1006;

const flipRows = (bytes: Uint8Array, row: number) => {
  const flipped = new Uint8Array(bytes.byteLength);
  for (let from = 0, to = bytes.byteLength - row; to >= 0; from += row, to -= row) flipped.set(bytes.subarray(from, from + row), to);
  return flipped;
};

const readCanvas = (texture: Texture) => {
  const canvas = texture.image as HTMLCanvasElement | OffscreenCanvas;
  const { width, height } = canvas;
  const context = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true })!;
  context.drawImage(canvas, 0, 0);
  const { data } = context.getImageData(0, 0, width, height);
  return { data: new Uint8Array(data.buffer), width, height };
};

const readPixels = (texture: Texture): Pixels | null => {
  const image = texture.image as Pixels | null;
  if (!image) return null;
  if (texture instanceof CanvasTexture || !('data' in image)) return readCanvas(texture);
  return image.data ? image : null;
};

/** Картинки игры: загружает, обновляет и знает, какую подставить вместо пустой. */
export const createImages = ({ engine, features, flush, turn, discard, shrink }: Parts) => {
  const hasSmallFloats = features.includes('RG11B10UFLOAT_RENDERABLE');
  const isFloatSmooth = features.includes('FLOAT32_FILTERABLE');
  const images = new WeakMap<Texture, StoredImage>();
  const targets = new WeakMap<WebGLRenderTarget, StoredTarget>();
  const samplers = new Map<number, number>();
  const noTexture = new DepthTexture(1, 1);
  const empty: { [kind: string]: StoredImage } = {};

  const create = (shape: { [name: string]: unknown }) =>
    engine.image(JSON.stringify({ layers: 1, mips: 1, samples: 1, view: '2d', isTarget: false, ...shape }));

  /** Вместо картинки, которой ещё нет: одна прозрачная точка. */
  const emptyImage = (kind: string) => {
    const view = kind === 'sampler3D' ? '3d' : kind === 'sampler2DArray' ? '2d-array' : '2d';
    const format = kind.endsWith('Shadow') ? 'depth24plus' : 'rgba8unorm';
    return (empty[view + format] ??= { id: create({ width: 1, height: 1, view, format, isTarget: format !== 'rgba8unorm' }), version: 0, format, usedIn: -1, hasMips: false });
  };

  const forget = ({ target: texture }: { target: Texture }) => {
    texture.removeEventListener('dispose', forget);
    const image = images.get(texture);
    if (!image) return;
    images.delete(texture);
    discard(image.id);
  };

  const keep = (texture: Texture, image: StoredImage) => {
    if (!images.has(texture)) texture.addEventListener('dispose', forget);
    images.set(texture, image);
    return image;
  };

  const upload = (texture: Texture) => {
    const pixels = readPixels(texture);
    let image = images.get(texture);
    if (!pixels) return image;
    const { width, height, depth = 1 } = pixels;
    const hasMips = needsMips(texture) && Math.max(width, height) > 1;
    const marks = texture as { isDataArrayTexture?: boolean; isData3DTexture?: boolean };
    if (!image) {
      const view = marks.isDataArrayTexture ? '2d-array' : marks.isData3DTexture ? '3d' : '2d';
      const format = textureFormat(texture, hasSmallFloats);
      const id = create({ width, height, layers: depth, mips: hasMips ? mipsFor(width, height) : 1, view, format });
      image = keep(texture, { id, version: -1, format, usedIn: -1, hasMips });
    } else if (image.usedIn === turn()) {
      flush();
    }
    const { type } = texture;
    const source = pixels.data!;
    const isShort = type === UnsignedShort5551Type || type === UnsignedShort4444Type;
    const bytes = isShort ? expandShorts(source as Uint16Array, type) : new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
    const layer = bytes.byteLength / depth;
    for (let i = 0; i < depth; i++) {
      const part = bytes.subarray(i * layer, (i + 1) * layer);
      engine.write_image(image.id, i, 0, texture.flipY ? flipRows(part, layer / height) : part);
    }
    if (hasMips) shrink(image.id);
    image.version = texture.version;
    texture.onUpdate?.(texture);
    return image;
  };

  /** Картинка текстуры, свежая. */
  const store = (texture: Texture | null | undefined, kind: string, target?: StoredTarget) => {
    if (!texture) return emptyImage(kind);
    const image = images.get(texture);
    // читать то, во что рисуют, нельзя: игра такое подставляет, только когда шейдеру эта картинка не нужна
    if (image && target && (image.id === target.color || image.id === target.depth)) return emptyImage(kind);
    if (texture.isRenderTargetTexture || (texture as DepthTexture).isDepthTexture) return image ?? emptyImage(kind);
    if (image && image.version === texture.version) return image;
    return (texture.version > 0 && upload(texture)) || image || emptyImage(kind);
  };

  const forgetTarget = ({ target }: { target: WebGLRenderTarget }) => {
    target.removeEventListener('dispose', forgetTarget);
    const made = targets.get(target);
    if (!made) return;
    targets.delete(target);
    const known = [target.texture, target.depthTexture].map((texture) => texture && images.get(texture)?.id);
    for (const id of new Set([made.color, made.draft, made.depth, made.readDepth])) if (id && !known.includes(id)) discard(id);
    for (const texture of [target.texture, target.depthTexture]) if (texture) forget({ target: texture });
  };

  const createTarget = (target: WebGLRenderTarget): StoredTarget => {
    const { width, height, texture, depthTexture } = target;
    const samples = target.samples > 0 ? 4 : 1;
    const isVolume = (target as { isWebGL3DRenderTarget?: boolean }).isWebGL3DRenderTarget;
    const view = isVolume ? '3d' : (target as { isWebGLArrayRenderTarget?: boolean }).isWebGLArrayRenderTarget ? '2d-array' : '2d';
    const hasMips = needsMips(texture);
    const format = textureFormat(texture, hasSmallFloats);
    const size = { width, height, isTarget: true };
    const color = create({ ...size, layers: target.depth, view, format, mips: hasMips ? mipsFor(width, height) : 1 });
    keep(texture, { id: color, version: 0, format, usedIn: -1, hasMips });
    const depthFormat = depthTexture ? textureFormat(depthTexture, hasSmallFloats) : target.depthBuffer ? 'depth24plus' : '';
    const plainDepth = depthFormat ? create({ ...size, format: depthFormat }) : 0;
    if (depthTexture) keep(depthTexture, { id: plainDepth, version: 0, format: depthFormat, usedIn: -1, hasMips: false });
    const draft = samples > 1 ? create({ ...size, format, samples }) : 0;
    const draftDepth = draft && depthFormat ? create({ ...size, format: depthFormat, samples }) : 0;
    if (draftDepth && !depthTexture) discard(plainDepth);
    target.addEventListener('dispose', forgetTarget as () => void);
    return {
      target, width, height, samples, format, color, draft, depthFormat, hasMips,
      depth: draftDepth || plainDepth,
      readDepth: draftDepth && depthTexture ? plainDepth : 0,
    };
  };

  return {
    store,
    /** Буква для раскладки привязок: f сглаживается, n не сглаживается, d сравнивает глубину. */
    classOf: (image: StoredImage, kind: string) =>
      kind.endsWith('Shadow') ? 'd' : image.format.startsWith('depth') || (image.format.endsWith('32float') && !isFloatSmooth) ? 'n' : 'f',
    sampler: (texture: Texture | null | undefined, kind: string) => {
      const sampled = texture ?? noTexture;
      const key = samplingKey(sampled, kind);
      let id = samplers.get(key);
      if (id === undefined) samplers.set(key, (id = engine.sampler(describeSampling(sampled, kind))));
      return id;
    },
    targetOf: (target: WebGLRenderTarget) => {
      let made = targets.get(target);
      if (made && (made.width !== target.width || made.height !== target.height)) {
        forgetTarget({ target });
        made = undefined;
      }
      if (!made) targets.set(target, (made = createTarget(target)));
      return made;
    },
    /** Экран: игра рисует в картинку, движок потом показывает её на холсте. */
    createScreen: (width: number, height: number): StoredTarget => {
      const size = { width, height, isTarget: true };
      return {
        target: null, width, height, samples: 1, format: 'rgba8unorm', draft: 0, depthFormat: 'depth24plus', readDepth: 0, hasMips: false,
        color: create({ ...size, format: 'rgba8unorm' }),
        depth: create({ ...size, format: 'depth24plus' }),
      };
    },
  };
};
