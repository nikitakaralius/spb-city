import { AdditiveBlending, Color, CustomBlending, Matrix4, SRGBColorSpace, Vector3 } from 'three';
import { createBuffers } from './buffers.ts';
import { readGpuName } from './gpu-name.ts';
import { createDraws } from './draws.ts';
import { eyeClipOf, fromFarthest } from './eye-clip.ts';
import { NEAR_ONE } from './formats.ts';
import { createImages } from './images.ts';
import { createOverlay } from './overlay.ts';
import { createPipelineBuilder } from './pipeline-builder.ts';
import { COPY, CommandList, DRAW, FILL, MIPMAPS, NumberList, PASS, PRESENT, PROBE_BEGIN, PROBE_END, RESOLVE_DEPTH } from './lists.ts';
import { createPrograms } from './programs.ts';
import { createQuestions } from './questions.ts';
import { createSlicing } from './slicing.ts';
import { collectItems } from './scene.ts';
import { stateKey } from './states.ts';
import { placeShared } from './wgsl/compose.ts';
import { sizeOf } from './wgsl/numbers.ts';
import { describeValue, writeValue } from './values.ts';
import type { BufferGeometry, Camera, ColorRepresentation, DataTexture, InstancedBufferGeometry, Material, Mesh, Object3D, Texture, WebGLRenderTarget } from 'three';
import type { Engine, EngineAbout, Field } from './engine.ts';
import type { Item, OpaqueSort } from './scene.ts';
import type { Program } from './programs.ts';
import type { Question } from './questions.ts';
import type { Layout, StoredBuffer } from './buffers.ts';
import type { Draw, Known, Pair } from './draws.ts';
import type { Kind } from './slicing.ts';
import type { StoredImage, StoredTarget } from './images.ts';

interface Uniforms {
  [name: string]: { value: unknown };
}

type ShaderMaterial = Material & { vertexShader: string; fragmentShader: string; uniforms: Uniforms };

/** Материал, приготовленный к одному проходу: конвейер, картинки и числа. */
interface Use {
  program: Program;
  /** проход, для которого это верно */
  pass: number;
  turn: number;
  pipeline: number;
  mirrored: number;
  /** для какой картинки собран конвейер */
  format: string;
  depthFormat: string;
  samples: number;
  state: number | string;
  version: number;
  isSoft: boolean;
  layout: Layout;
  /** что лежит в строках сетки, если её можно резать */
  kind: Kind | null;
  classes: string;
  images: StoredImage[];
  samplers: number[];
  groups: Map<string, number>;
  bindings: number;
  /** числа материала в буфере, -1 пока не записаны */
  own: number;
  shared: number;
  matrix: Field | null;
  overrides: Field[];
}

interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Ready {
  use: Use;
  item: Item;
  draw: Draw;
  first: number;
  count: number;
  instances: number;
  /** участки индексов или экземпляров, которые видит камера, парами; null: рисовать целиком */
  ranges: number[] | null;
}

/** признаки прохода */
const CLEAR_COLOR = 1;
const CLEAR_DEPTH = 2;
const DROP_COLOR = 4;
const DROP_DEPTH = 8;

const needsDepth = ({ material }: Item) => material.depthTest || material.depthWrite;

/** Один непрозрачный треугольник во весь экран: так рисуются все проходы обработки. */
const isCover = ({ geometry, material }: Item) =>
  !material.depthTest && !material.transparent && material.blending !== CustomBlending && material.blending !== AdditiveBlending && geometry.attributes.position?.count === 3;

const cut = ({ x, y, z, w }: { x: number; y: number; z: number; w: number }, { width, height }: StoredTarget): Rect => {
  const left = Math.max(0, Math.min(width, Math.floor(x)));
  const top = Math.max(0, Math.min(height, Math.floor(y)));
  return { x: left, y: top, width: Math.min(width - left, Math.floor(z)), height: Math.min(height - top, Math.floor(w)) };
};

const isWhole = ({ x, y, width, height }: Rect, to: StoredTarget) => !x && !y && width === to.width && height === to.height;

const isSameRect = (a: Rect, b: Rect) => a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;

/** Рисует сцену из классов three командами нашему движку. Умеет ровно то, что нужно игре. */
export const createRenderer = (engine: Engine, canvas: HTMLCanvasElement, sharedUniforms: Uniforms) => {
  const { features, alignment } = JSON.parse(engine.about) as EngineAbout;
  const commands = new CommandList();
  const list = new NumberList(alignment);
  const builder = createPipelineBuilder(GPUDevice.prototype);
  const questions = createQuestions(engine, () => turn);
  const info = { render: { calls: 0, triangles: 0, points: 0, frame: 0 } };
  const uses = new WeakMap<Material, Use[]>();
  const clearColor = new Color(0);
  let clearAlpha = 0;
  let turn = 0;
  let pass = 0;
  let isFlushPlanned = false;
  let isScreenDrawn = false;
  let opaqueSort: OpaqueSort | null = null;
  const discardedBuffers: number[] = [];
  const discardedImages: number[] = [];

  const flush = () => {
    leave();
    if (isScreenDrawn) {
      commands.push(PRESENT, screen.color, 0);
      isScreenDrawn = false;
    }
    if (commands.length) engine.run(commands.words, list.used, turn, questions.isTimed());
    commands.length = list.length = 0;
    sharedAt = -1;
    turn++;
    for (const id of discardedBuffers.splice(0)) engine.free_buffer(id);
    for (const id of discardedImages.splice(0)) engine.free_image(id);
  };

  /** Кадр игра рисует одним куском, поэтому он уходит в видеокарту, как только она закончит. */
  const planFlush = () => {
    if (isFlushPlanned) return;
    isFlushPlanned = true;
    queueMicrotask(() => {
      isFlushPlanned = false;
      flush();
    });
  };

  const shrink = (id: number) => {
    leave();
    commands.push(MIPMAPS, id);
    planFlush();
  };

  const shared = {
    engine,
    /** Посреди кадра показывать его рано. */
    flush: () => {
      const wasDrawn = isScreenDrawn;
      isScreenDrawn = false;
      flush();
      isScreenDrawn = wasDrawn;
    },
    turn: () => turn,
  };
  const buffers = createBuffers({ ...shared, discard: (id) => discardedBuffers.push(id) });
  const images = createImages({ ...shared, features, shrink, discard: (id) => discardedImages.push(id) });
  const sharedFields = placeShared(Object.entries(sharedUniforms).flatMap(([name, { value }]) => describeValue(name, value) ?? []));
  const sharedSize = sizeOf(sharedFields);
  engine.share(sharedSize);
  const programs = createPrograms(engine, builder, sharedFields);
  const slicing = createSlicing();
  const toScreen = new Matrix4();
  const nothing = engine.buffer(16, false);
  engine.write_buffer(nothing, 0, new Uint8Array(new Float32Array([0, 0, 0, 1]).buffer));
  const zero: StoredBuffer = { id: nothing, version: 0, bytes: 16, usedIn: -1, rows: Infinity, size: 4, places: 4, isNormalized: false, isGone: false };
  const draws = createDraws<Use>(buffers, zero);

  let screen = images.createScreen(canvas.width, canvas.height);
  const whole = (to: StoredTarget): Rect => ({ x: 0, y: 0, width: to.width, height: to.height });
  const at = {
    target: null as WebGLRenderTarget | null,
    to: screen,
    layer: 0,
    viewport: whole(screen),
    scissor: whole(screen),
    isClearing: false,
    clearsDepth: false,
    isForgotten: false,
    background: [0, 0, 0, 0],
    /** проход уже открыт, и команды рисования идут в него */
    isOpen: false,
    openViewport: whole(screen),
    openScissor: whole(screen),
    /** место признаков открытого прохода в списке команд */
    flagsAt: 0,
    /** проход открыт без глубины: она ему не нужна */
    isFlat: false,
    /** в картинку рисовали с тех пор, как в неё зашли */
    isDirty: false,
  };

  /** isFlat: глубина этим рисованиям не нужна. covers: они закроют всю картинку, старое содержимое загружать незачем. */
  const open = (isFlat = false, covers = false) => {
    const { to, viewport, scissor } = at;
    if (at.isOpen && at.isFlat === isFlat && !at.isClearing && !at.clearsDepth && isSameRect(viewport, at.openViewport) && isSameRect(scissor, at.openScissor)) return;
    const clears = (at.isClearing || at.isForgotten || covers ? CLEAR_COLOR : 0) | (at.clearsDepth ? CLEAR_DEPTH : 0);
    commands.push(PASS, to.draft || to.color, to.draft ? 0 : at.layer, to.draft ? to.color : 0, isFlat ? 0 : to.depth, clears);
    at.flagsAt = commands.length - 1;
    at.isFlat = isFlat;
    commands.pushFloats(at.background[0], at.background[1], at.background[2], at.background[3]);
    commands.push(viewport.x, viewport.y, viewport.width, viewport.height, scissor.x, scissor.y, scissor.width, scissor.height);
    at.isClearing = at.clearsDepth = at.isForgotten = false;
    at.isOpen = at.isDirty = true;
    at.openViewport = viewport;
    at.openScissor = scissor;
    if (to === screen) isScreenDrawn = true;
    planFlush();
  };

  /** Закрывает проход: недоделанная очистка, глубина для шейдеров, уменьшенные копии. isGone: игра ушла из картинки. */
  const leave = (isGone = false) => {
    if (at.isClearing || at.clearsDepth) open();
    if (at.isDirty) {
      // крупный черновик уже сведён, three его тоже не хранит
      if (at.to.draft && isGone) commands.mark(at.flagsAt, DROP_COLOR | (at.to.readDepth ? 0 : DROP_DEPTH));
      if (at.to.readDepth) commands.push(RESOLVE_DEPTH, at.to.depth, at.to.readDepth);
      if (at.to.hasMips) commands.push(MIPMAPS, at.to.color);
    }
    at.isOpen = at.isDirty = at.isForgotten = false;
  };

  const forgetDepth = () => {
    if (at.isOpen && !at.to.readDepth) commands.mark(at.flagsAt, DROP_DEPTH);
  };

  const setRenderTarget = (target: WebGLRenderTarget | null, layer = 0) => {
    const to = target ? images.targetOf(target) : screen;
    if (to !== at.to || layer !== at.layer) {
      leave(true);
      at.to = to;
      at.layer = layer;
    }
    at.target = target;
    at.viewport = target ? cut(target.viewport, to) : whole(to);
    at.scissor = target?.scissorTest ? cut(target.scissor, to) : whole(to);
  };

  const clear = (isColor = true, isDepth = true) => {
    const { to } = at;
    const space = at.target ? undefined : SRGBColorSpace;
    const { r, g, b } = clearColor.getRGB({ r: 0, g: 0, b: 0 }, space);
    const background = [r * clearAlpha, g * clearAlpha, b * clearAlpha, clearAlpha];
    const clearsDepth = isDepth && !!to.depth;
    if (isWhole(at.scissor, to)) {
      leave();
      at.background = background;
      at.isClearing = isColor;
      at.clearsDepth = clearsDepth;
      return;
    }
    leave();
    commands.push(FILL, to.color, at.layer, clearsDepth ? to.depth : 0);
    commands.pushFloats(...background);
    commands.push(at.scissor.x, at.scissor.y, at.scissor.width, at.scissor.height);
    at.isDirty = true;
    planFlush();
  };

  const gameFields = sharedFields.filter(({ name }) => name in sharedUniforms);
  const passField = (name: string) => sharedFields.find((field) => field.name === name)!;
  const [projection, view, eye, viewport, eyeClip, depthTurn, viewProjection] = ['projectionMatrix', 'viewMatrix', 'cameraPosition', 'viewportSize', 'eyeClip', 'depthTurn', 'uVP'].map(passField);
  const eyePlace = new Vector3();
  let sharedAt = -1;
  let camera: Camera;

  /** Место на экране шейдеры считают от камеры, а глубину от дальней границы. */
  const writeEyeClip = (start: number, { uVP, uCam }: Uniforms) => {
    if (!uVP || !uCam) return;
    const toClip = fromFarthest(uVP.value as Matrix4);
    writeValue(list.numbers, start, viewProjection, toClip);
    writeValue(list.numbers, start, eyeClip, eyeClipOf(toClip, uCam.value as Vector3));
  };

  const writeShared = () => {
    const start = list.take(sharedSize);
    for (const field of gameFields) writeValue(list.numbers, start, field, sharedUniforms[field.name].value);
    writeEyeClip(start, sharedUniforms);
    writeValue(list.numbers, start, projection, camera.projectionMatrix);
    writeValue(list.numbers, start, view, camera.matrixWorldInverse);
    writeValue(list.numbers, start, eye, eyePlace.setFromMatrixPosition(camera.matrixWorld));
    list.numbers.floats[start + viewport.offset] = at.viewport.width;
    list.numbers.floats[start + viewport.offset + 1] = at.viewport.height;
    list.numbers.floats.set(at.to.depthFormat === NEAR_ONE || !at.to.depthFormat ? [-0.5, 0] : [0.5, 1], start + depthTurn.offset);
    return start;
  };

  /** Общие числа; если материал подменил часть из них своими, у него будет своя копия. */
  const sharedFor = ({ overrides }: Use, uniforms: Uniforms) => {
    if (sharedAt < 0) sharedAt = writeShared();
    if (!overrides.length) return sharedAt;
    const from = sharedAt;
    const start = list.take(sharedSize);
    list.numbers.floats.copyWithin(start, from, from + sharedSize);
    for (const field of overrides) writeValue(list.numbers, start, field, uniforms[field.name].value);
    if (overrides.some(({ name }) => name === 'uVP' || name === 'uCam')) writeEyeClip(start, { ...sharedUniforms, ...uniforms });
    return start;
  };

  const createUse = (material: ShaderMaterial, program: Program, layout: Layout, isSoft: boolean): Use => ({
    layout, isSoft, version: material.version, kind: slicing.kindOf(material.vertexShader),
    program, pass: -1, turn: -1, pipeline: 0, mirrored: 0, format: '', depthFormat: '', samples: 0, state: '', classes: '', images: [], samplers: [], groups: new Map(), bindings: 0, own: -1, shared: 0,
    matrix: program.own.find(({ name }) => name === 'modelMatrix') ?? null,
    overrides: program.uses_shared ? gameFields.filter(({ name }) => material.uniforms[name] && material.uniforms[name] !== sharedUniforms[name] && !program.own.some((field) => field.name === name)) : [],
  });

  /** Подключает картинки, если хоть одна сменилась. */
  const bind = (use: Use, { uniforms }: ShaderMaterial) => {
    const { textures } = use.program;
    let isSame = use.bindings > 0;
    for (let i = 0; i < textures.length; i++) {
      const { name, kind } = textures[i];
      const texture = uniforms[name]?.value as Texture | null | undefined;
      const image = images.store(texture, kind, at.to);
      const sampler = images.sampler(texture, images.classOf(image, kind));
      if (isSame && use.images[i] === image && use.samplers[i] === sampler) continue;
      isSame = false;
      use.images[i] = image;
      use.samplers[i] = sampler;
    }
    if (isSame) return;
    use.classes = use.images.map((image, i) => images.classOf(image, textures[i].kind)).join('');
    const key = use.images.map(({ id }, i) => `${id}:${use.samplers[i]}`).join();
    use.bindings = use.groups.get(key) ?? 0;
    if (use.bindings) return;
    use.bindings = engine.bindings(use.program.id, use.classes, Uint32Array.from(use.images, ({ id }) => id), Uint32Array.from(use.samplers));
    use.groups.set(key, use.bindings);
  };

  const refreshUse = (use: Use, material: ShaderMaterial) => {
    use.pass = pass;
    use.own = -1;
    const { classes } = use;
    bind(use, material);
    const state = stateKey(material);
    const { format, depthFormat, samples } = at.to;
    if (use.pipeline && use.state === state && use.classes === classes && use.format === format && use.depthFormat === depthFormat && use.samples === samples) return;
    Object.assign(use, { state, format, depthFormat, samples, mirrored: 0 });
    use.pipeline = programs.pipelineFor(use.program, material, state, use.classes, at.to, false, !renderer.sortObjects);
  };

  const findUse = (material: ShaderMaterial, layout: Layout, isSoft: boolean) => {
    let known = uses.get(material);
    if (!known) uses.set(material, (known = []));
    for (const use of known) if (use.layout.id === layout.id && use.isSoft === isSoft && use.version === material.version) return use;
    const program = programs.programFor(material, layout, isSoft);
    if (!program) return null;
    const use = createUse(material, program, layout, isSoft);
    known.push(use);
    return use;
  };

  const pairOf = (known: Known<Use>, material: ShaderMaterial): Pair<Use> | null => {
    const isSoft = material.alphaToCoverage && at.to.samples > 1;
    let pair: Pair<Use> | undefined;
    for (const one of known.pairs) if (one.material === material && one.use.isSoft === isSoft && one.use.version === material.version) pair = one;
    if (!pair) {
      const use = findUse(material, known.layout, isSoft);
      if (!use) return null;
      pair = draws.pair(known, material, use);
    }
    if (pair.use.pass !== pass) refreshUse(pair.use, material);
    return pair;
  };

  /** Всё, что может отправить накопленное раньше времени, делается до первой команды прохода. */
  const prepare = (item: Item): Ready | null => {
    const { geometry, group } = item;
    let material = item.material as ShaderMaterial;
    const isInstanced = (geometry as InstancedBufferGeometry).isInstancedBufferGeometry;
    let instances = isInstanced ? (geometry as InstancedBufferGeometry).instanceCount : 1;
    if (!(instances > 0)) return null;
    const known = draws.knownOf(geometry);
    let pair = pairOf(known, material);
    if (!pair?.use.pipeline) {
      // полный материал ещё собирается: пока показываем упрощённый
      const { mainMaterial, liteMaterial } = item.object.userData as { mainMaterial?: Material; liteMaterial?: ShaderMaterial };
      if (!liteMaterial || material !== mainMaterial) return null;
      item.material = material = liteMaterial;
      pair = pairOf(known, material);
      if (!pair?.use.pipeline) return null;
    }
    const { use } = pair;
    const { drawRange } = geometry;
    const rows = geometry.index?.count ?? 0;
    const first = Math.max(0, drawRange.start, group?.start ?? 0);
    const wanted = Math.min(drawRange.start + drawRange.count, group ? group.start + group.count : Infinity);
    // нарезать надо до загрузки: после неё игра выбрасывает массивы
    const ranges = use.kind && slicing.seen(use.kind, item.object, geometry, known, material.uniforms, toScreen, pass, isInstanced ? 0 : first, isInstanced ? instances : Math.min(wanted, rows) - first);
    if (ranges?.length === 0) return null;
    const draw = draws.drawOf(pair, known, geometry);
    instances = Math.min(instances, draw.instances);
    const limit = geometry.index ? geometry.index.count : Math.min(draw.vertices, geometry.attributes.position?.count ?? Infinity);
    const count = Math.min(wanted, limit) - first;
    if (!(count > 0) || count === Infinity || !(instances > 0)) return null;
    return { ranges, use, item, draw, first, count, instances };
  };

  const ownFor = (use: Use, { material, object }: Item) => {
    const { program, matrix } = use;
    if (!program.own_size) return 0;
    let start = use.own;
    if (start < 0) {
      start = use.own = list.take(program.own_size);
      const { uniforms } = material as ShaderMaterial;
      for (const field of program.own) if (field !== matrix) writeValue(list.numbers, start, field, uniforms[field.name]?.value);
    } else if (matrix) {
      start = list.copy(use.own, program.own_size);
    }
    if (matrix) {
      const { floats } = list.numbers;
      const { elements } = object.matrixWorld;
      for (let i = 0; i < 16; i++) floats[start + matrix.offset + i] = elements[i];
    }
    return start;
  };

  /** Начало команды рисования: всё, кроме участков. */
  const pushDraw = ({ use, draw: { buffers: stored, index, indexSource } }: Ready, pipeline: number, own: number, calls: number) => {
    const size = stored.length;
    const start = commands.reserve(9 + size * 2);
    const words = commands.integers;
    words[start] = DRAW;
    words[start + 1] = pipeline;
    words[start + 2] = use.bindings;
    words[start + 3] = use.shared * 4;
    words[start + 4] = own * 4;
    words[start + 5] = index?.id ?? 0;
    words[start + 6] = indexSource?.array instanceof Uint32Array ? 4 : 2;
    words[start + 7] = size;
    words[start + 8] = calls;
    for (let i = 0; i < size; i++) {
      stored[i].usedIn = turn;
      words[start + 9 + i * 2] = stored[i].id;
      words[start + 10 + i * 2] = 0;
    }
    if (index) index.usedIn = turn;
    return start + 9;
  };

  const pushCall = (first: number, count: number, instance: number, instances: number) => {
    const start = commands.reserve(4);
    const words = commands.integers;
    words[start] = first;
    words[start + 1] = count;
    words[start + 2] = instance;
    words[start + 3] = instances;
  };

  /** Точки рисуются квадратами, поэтому каждому экземпляру свой вызов со сдвинутыми строками. */
  const pushPoints = (ready: Ready, pipeline: number, own: number) => {
    const { draw: { strides, isPerInstance }, first, count, instances } = ready;
    for (let copy = 0; copy < instances; copy++) {
      const rows = pushDraw(ready, pipeline, own, 1);
      for (let i = 0; i < strides.length; i++) commands.integers[rows + i * 2 + 1] = (isPerInstance[i] ? copy : first) * strides[i];
      pushCall(0, 4, 0, count);
    }
  };

  const emit = (ready: Ready) => {
    const { use, item, first, count, instances, ranges } = ready;
    const { object, material } = item;
    if (use.turn !== turn || use.own < 0) {
      use.turn = turn;
      use.own = -1;
      use.shared = use.program.uses_shared ? sharedFor(use, (material as ShaderMaterial).uniforms) : 0;
      for (const image of use.images) image.usedIn = turn;
    }
    let { pipeline } = use;
    if (object.isMesh && object.matrixWorld.determinant() < 0)
      pipeline = use.mirrored ||= programs.pipelineFor(use.program, material, use.state, use.classes, at.to, true, !renderer.sortObjects);
    if (!pipeline) return;
    const visibility = object.userData.occlusionProbe as { begin(): void; end(): void } | undefined;
    visibility?.begin();
    const own = ownFor(use, item);
    const isPoints = use.program.is_points;
    if (isPoints) {
      pushPoints(ready, pipeline, own);
    } else {
      pushDraw(ready, pipeline, own, ranges ? ranges.length / 2 : 1);
      if (!ranges) pushCall(first, count, 0, instances);
      else if ((item.geometry as InstancedBufferGeometry).isInstancedBufferGeometry) for (let i = 0; i < ranges.length; i += 2) pushCall(first, count, ranges[i], ranges[i + 1]);
      else for (let i = 0; i < ranges.length; i += 2) pushCall(ranges[i], ranges[i + 1], 0, instances);
    }
    visibility?.end();
    info.render.calls++;
    if (isPoints) info.render.points += count * instances;
    else info.render.triangles += (count / 3) * instances;
  };

  const flats = new WeakMap<StoredTarget, StoredTarget>();

  /** Та же картинка без глубины. */
  const flatOf = (to: StoredTarget) => {
    let flat = flats.get(to);
    if (!flat) flats.set(to, (flat = { ...to, depth: 0, depthFormat: '' }));
    return flat;
  };

  const render = (scene: Object3D, from: Camera) => {
    if (scene.matrixWorldAutoUpdate) scene.updateMatrixWorld();
    if (!from.parent && from.matrixWorldAutoUpdate) from.updateMatrixWorld();
    camera = from;
    toScreen.multiplyMatrices(from.projectionMatrix, from.matrixWorldInverse);
    pass++;
    const ready: Ready[] = [];
    const items = collectItems(scene, camera, renderer.sortObjects, opaqueSort);
    const isFlat = !at.clearsDepth && !!at.to.depth && !items.some(needsDepth);
    const { to } = at;
    if (isFlat) at.to = flatOf(to);
    for (const item of items) {
      const made = prepare(item);
      if (made) ready.push(made);
    }
    const drawn = at.to;
    at.to = to;
    sharedAt = -1;
    if (!ready.length) return;
    open(isFlat, isCover(ready[0].item) && isWhole(at.viewport, to) && isWhole(at.scissor, to));
    at.to = drawn;
    for (const made of ready) emit(made);
    at.to = to;
  };

  /** Спросить, видно ли то, что рисуют между begin и end. */
  const sight = {
    begin: (): Question => {
      commands.push(PROBE_BEGIN);
      return questions.askVisible();
    },
    end: () => commands.push(PROBE_END),
    /** null: ответа ещё нет */
    read: (question: Question) => {
      const answer = questions.answer(question);
      return answer === null ? null : answer > 0;
    },
  };

  /** Время видеокарты в миллисекундах. */
  const timer = { begin: questions.beginTime, end: questions.endTime, read: questions.answer };

  const renderer = {
    gpuName: readGpuName(),
    domElement: canvas,
    sortObjects: true,
    info,
    engineStats: programs.stats,
    sight,
    /** null: браузер время видеокарты не отдаёт */
    timer: features.includes('TIMESTAMP_QUERY') ? timer : null,
    maxAnisotropy: 16,
    /** выполняется, когда видеокарта отвалилась */
    lost: engine.lost(),
    /** что-то ещё собирается в фоне */
    isBusy: () => builder.pending > 0,
    /** старый цвет картинки, в которую рисуют, не нужен */
    forgetColor: () => {
      at.isForgotten = true;
    },
    /** глубина картинки, в которую рисуют, больше не нужна */
    forgetDepth,
    setOpaqueSort: (sort: OpaqueSort) => void (opaqueSort = sort),
    setSize: (width: number, height: number) => {
      if (width === screen.width && height === screen.height) return;
      const wasScreen = at.to === screen;
      shared.flush();
      isScreenDrawn = false;
      discardedImages.push(screen.color, screen.depth);
      canvas.width = width;
      canvas.height = height;
      engine.resize(0, width, height);
      screen = images.createScreen(width, height);
      if (wasScreen) {
        at.to = screen;
        at.viewport = at.scissor = whole(screen);
      }
    },
    setRenderTarget,
    getRenderTarget: () => at.target,
    setClearColor: (color: ColorRepresentation, alpha = 1) => {
      clearColor.set(color);
      clearAlpha = alpha;
    },
    getClearColor: (to: Color) => to.copy(clearColor),
    getClearAlpha: () => clearAlpha,
    clear,
    render,
    compileAsync: (scene: Object3D) => {
      scene.traverse((object) => {
        const { material } = object as Mesh;
        if ((material as ShaderMaterial | undefined)?.vertexShader) programs.warm(material as ShaderMaterial);
      });
      return Promise.resolve();
    },
    /** Нарезать и загрузить сетку с её картинками заранее, чтобы кадр, где она появится, её не ждал. */
    initMesh: (geometry: BufferGeometry, { vertexShader, uniforms }: ShaderMaterial) => {
      const kind = slicing.kindOf(vertexShader);
      if (kind) slicing.slice(kind, geometry, draws.knownOf(geometry), pass);
      buffers.storeAll(geometry);
      for (const name in uniforms) {
        const texture = uniforms[name].value as DataTexture | null;
        if (texture?.isDataTexture) images.store(texture, 'sampler2D');
      }
    },
    initTexture: (texture: Texture) => void images.store(texture, 'sampler2D'),
    initRenderTarget: (target: WebGLRenderTarget) => void images.targetOf(target),
    copyTextureToTexture: (from: Texture, to: Texture) => {
      leave();
      commands.push(COPY, images.store(from, 'sampler2D').id, images.store(to, 'sampler2D').id);
      planFlush();
    },
  };
  /** Показать картинку на другом холсте. */
  const present = (target: WebGLRenderTarget, number: number) => {
    commands.push(PRESENT, images.targetOf(target).color, number);
    planFlush();
  };
  return Object.assign(renderer, { createOverlay: (over: HTMLCanvasElement) => createOverlay({ engine, renderer, canvas: over, present }) });
};

export type Renderer = ReturnType<typeof createRenderer>;
