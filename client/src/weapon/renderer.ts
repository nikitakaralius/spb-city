import {
  BufferGeometry, Camera, CustomBlending, DoubleSide, InterleavedBuffer, InterleavedBufferAttribute, LessDepth, Mesh, NoBlending, OneFactor, OneMinusSrcAlphaFactor,
  RawShaderMaterial, Scene,
} from 'three';
import { REST } from './catalog.ts';
import glowFragment from './shaders/glow.frag.glsl';
import lensFragment from './shaders/lens.frag.glsl';
import reticleFragment from './shaders/reticle.frag.glsl';
import spriteVertex from './shaders/sprite.vert.glsl';
import { SOLID } from './shaders.ts';
import smokeFragment from './smoke/shaders/smoke.frag.glsl';
import type { Overlay } from '../engine/page/gpu/overlay.ts';
import type { GunLight } from './light.ts';
import type { PartPlace } from './parts.ts';
import type { Held } from './projection.ts';

export type GunRenderer = ReturnType<typeof createRenderer>;

interface DrawnParts extends Held {
  /** null: деталь не видна */
  parts: Record<string, PartPlace | null>;
  lens: number[];
  light: GunLight;
  flash: number;
}

const SOLID_LAYOUT = { position: 3, normal: 3, color: 3 };
const SPRITE_LAYOUT = { position: 4, color: 4, corner: 2 };
const SPRITE_VALUES = 10;
/** Столько чисел в пустом треугольнике любой раскладки. */
const NOTHING = 3 * SPRITE_VALUES;

const createGeometry = (data: Float32Array, layout: Record<string, number>) => {
  const geometry = new BufferGeometry();
  const buffer = new InterleavedBuffer(data, Object.values(layout).reduce((sum, size) => sum + size, 0));
  let start = 0;
  for (const [name, size] of Object.entries(layout)) {
    geometry.setAttribute(name, new InterleavedBufferAttribute(buffer, size, start));
    start += size;
  }
  return geometry;
};

const createMesh = (geometry: BufferGeometry, material: RawShaderMaterial) => {
  const mesh = new Mesh(geometry, material);
  mesh.frustumCulled = mesh.matrixAutoUpdate = false;
  return mesh;
};

/** replacing: стирает нарисованное под собой. hidden: не видно там, где закрывает оружие. */
const createSpriteMaterial = (fragmentShader: string, { soft = 0, replacing = false, hidden = false } = {}) =>
  new RawShaderMaterial({
    vertexShader: spriteVertex, fragmentShader, side: DoubleSide, depthFunc: LessDepth, depthTest: hidden, depthWrite: hidden,
    uniforms: fragmentShader === smokeFragment ? { soft: { value: soft } } : {},
    ...(replacing ? { blending: NoBlending } : { blending: CustomBlending, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor }),
  });

/** Пятна кадра: их число всё время меняется, поэтому память берётся с запасом. */
const createSprites = (material: RawShaderMaterial) => {
  let data = new Float32Array(SPRITE_VALUES * 96);
  const mesh = createMesh(createGeometry(data, SPRITE_LAYOUT), material);
  return {
    mesh,
    fill(values: number[]) {
      if (values.length > data.length) {
        data = new Float32Array(values.length * 2);
        mesh.geometry.dispose();
        mesh.geometry = createGeometry(data, SPRITE_LAYOUT);
      }
      data.set(values);
      const { data: buffer } = mesh.geometry.attributes.position as InterleavedBufferAttribute;
      buffer.addUpdateRange(0, values.length);
      buffer.needsUpdate = true;
      mesh.geometry.setDrawRange(0, values.length / SPRITE_VALUES);
    },
  };
};

/** Рисует оружие на своём холсте поверх игры: всё складывается в сцену по порядку, а show() показывает её. */
export const createRenderer = (overlay: Overlay) => {
  const scene = new Scene();
  const camera = new Camera();
  const common = Object.fromEntries(['lens', 'sun', 'sunColor', 'sky', 'earth', 'flash'].map((name) => [name, { value: name === 'flash' ? 0 : [0, 0, 0] as number | number[] }]));
  const solids: ReturnType<typeof createSolid>[] = [];
  const materials = {
    glow: createSpriteMaterial(glowFragment),
    hiddenGlow: createSpriteMaterial(glowFragment, { hidden: true }),
    softSmoke: createSpriteMaterial(smokeFragment, { soft: 1 }),
    smoke: createSpriteMaterial(smokeFragment),
    reticle: createSpriteMaterial(reticleFragment, { hidden: true }),
    lens: createSpriteMaterial(lensFragment, { replacing: true }),
  };
  const sprites: ReturnType<typeof createSprites>[] = [];
  let [solidCount, spriteCount] = [0, 0];
  let isReady = false;

  const createSolid = (geometry: BufferGeometry) => {
    const own = Object.fromEntries(['offset', 'turn', 'shift', 'twist', 'pivot'].map((name) => [name, { value: REST }]));
    const material = new RawShaderMaterial({
      vertexShader: SOLID.vertex, fragmentShader: SOLID.fragment, side: DoubleSide, depthFunc: LessDepth, blending: NoBlending, uniforms: { ...own, ...common },
    });
    return { mesh: createMesh(geometry, material), own };
  };

  const drawSprites = (values: number[], material: RawShaderMaterial) => {
    if (!values.length) return;
    const sprite = (sprites[spriteCount++] ??= createSprites(material));
    sprite.mesh.material = material;
    sprite.fill(values);
    scene.children.push(sprite.mesh);
  };

  /** По пустому треугольнику каждого вида: так шейдеры собираются заранее, и первый выстрел виден весь. */
  const createTrial = () => {
    const trial = new Scene();
    const empty = createGeometry(new Float32Array(NOTHING), SPRITE_LAYOUT);
    trial.children.push(createSolid(createGeometry(new Float32Array(27), SOLID_LAYOUT)).mesh, ...Object.values(materials).map((material) => createMesh(empty, material)));
    return trial;
  };
  const trial = createTrial();

  return {
    upload: (data: number[]) => createGeometry(new Float32Array(data), SOLID_LAYOUT),
    /** Зовут каждый кадр, пока шейдеры не соберутся. */
    prepare() {
      isReady ||= overlay.prepare(trial, camera);
    },
    clear() {
      const ratio = Math.min(devicePixelRatio || 1, 2);
      overlay.setSize(Math.round(innerWidth * ratio), Math.round(innerHeight * ratio));
      scene.children.length = solidCount = spriteCount = 0;
    },
    drawParts(meshes: Record<string, BufferGeometry>, { offset, turn, parts, lens, light, flash }: DrawnParts) {
      for (const [name, value] of Object.entries({ ...light, lens, flash })) if (common[name]) common[name].value = value as number | number[];
      for (const [name, part] of Object.entries(parts)) {
        if (!part || !meshes[name]) continue;
        const { mesh, own } = (solids[solidCount++] ??= createSolid(meshes[name]));
        const { shift = REST, turn: twist = REST, pivot = REST } = part;
        for (const [field, value] of Object.entries({ offset, turn, shift, twist, pivot })) own[field].value = value;
        mesh.geometry = meshes[name];
        scene.children.push(mesh);
      }
    },
    drawSmoke: (data: number[], soft: boolean) => drawSprites(data, soft ? materials.softSmoke : materials.smoke),
    drawReticle: (data: number[]) => drawSprites(data, materials.reticle),
    /** Окуляр стирает оружие под собой, поэтому сквозь него видно игру. */
    drawLens: (data: number[]) => drawSprites(data, materials.lens),
    /** hidden: свечение не видно там, где его закрывает оружие. */
    drawGlow: (data: number[], hidden?: boolean) => drawSprites(data, hidden ? materials.hiddenGlow : materials.glow),
    show: () => overlay.render(scene, camera),
  };
};
