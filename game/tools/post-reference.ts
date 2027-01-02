/**
 * Снимает отпечатки обработки кадра: прогоняет настоящую цепочку проходов с ненастоящей видеокартой и записывает каждый
 * проход: шейдеры, значения, картинку. Кладёт в crates/render/src/post/trace.json.
 * Запуск из корня копии: node --import ./client/scripts/wgsl-hook.ts game/tools/post-reference.ts
 */
import '../../client/scripts/battlefields/browser.ts';
import { readFileSync, writeFileSync } from 'node:fs';
import { Matrix4, PerspectiveCamera } from '../../client/node_modules/three/build/three.module.js';
import { createDice, createDigest } from './lib/digest.ts';

const engine = '../../client/src/engine/page';
const { deviceModeFlags, graphicsSettingDefs, gs } = await import(`${engine}/ui/graphics-settings.ts`);
const { cityGraphics } = await import(`${engine}/driving/graphics.ts`);
const { createPostPipeline } = await import(`${engine}/render/post-pipeline.ts`);
const { sharedUniforms: shared, startSharedUniforms } = await import(`${engine}/render/shared-uniforms.ts`).then((module) => {
  module.startSharedUniforms();
  return module;
});
const { timeOfDayPresets, skyPresetColorKeys, skyUniformNames } = await import(`${engine}/render/time-of-day.ts`);
const { applyFilmLook, filmLooks, photoLook } = await import(`${engine}/camera/film-look.ts`);
const { lerp, clamp } = await import('../../client/src/engine/shared/math/scalar.ts');
void startSharedUniforms;
if (!cityGraphics) throw new Error('Ждали настройки без ?effects=full');

const mainPass = readFileSync(new URL('../../client/src/engine/page/render/render-frame/main-pass.ts', import.meta.url), 'utf8');
const between = (from: string, to: string) => mainPass.slice(mainPass.indexOf(from), mainPass.indexOf(to));
/** Формулы из самой игры: модуль целиком тянет за собой весь движок. */
const shadeGrade = new Function(
  'grade', 'currentSky', 'qualityLevelState', 'sharedUniforms', 'lerp',
  between('  grade.exp =', '};\n\n/** подстраивает') + between('  grade.night =', '  grade.sub ='),
);
const exposureKey = new Function('currentSky', 'sharedUniforms', 'clamp', `return ${between('  currentSky.key *', ';\n\n/** экспозиция')}`);

const PRESETS = Object.values(timeOfDayPresets) as Record<string, any>[];
const names = new Map<unknown, number>();
const nameOf = (thing: unknown) => {
  if (!names.has(thing)) names.set(thing, names.size);
  return names.get(thing)!;
};

let digest = createDigest();
const noteValue = (value: any): void => {
  if (value === null) digest.number(-1);
  else if (typeof value === 'number') digest.number(value);
  else if (value.isTexture) digest.number(nameOf(value));
  else if (Array.isArray(value)) value.forEach(noteValue);
  else if (value.isMatrix4) digest.numbers(value.elements);
  else digest.numbers(value.toArray());
};

let draws = 0;
let target: any = null;
let isForgotten = false;
const HALF = 1016;
const describeTarget = () => {
  if (!target) return digest.text('screen');
  const { format, type, magFilter } = target.texture;
  const kind = type === 35899 ? 'small' : type !== HALF ? 'other' : format === 1023 ? 'half' : format === 1030 ? 'pair' : 'other';
  digest.text(kind).number(target.width).number(target.height).number(magFilter === 1003 ? 1 : 0).number(nameOf(target.texture));
};
const renderer = {
  compileAsync: async () => {},
  setRenderTarget: (next: unknown) => void (target = next),
  forgetColor: () => void (isForgotten = true),
  render: ({ children: [{ material }] }: any) => {
    draws++;
    describeTarget();
    digest.number(isForgotten ? 1 : 0).text(material.vertexShader).text(material.fragmentShader);
    isForgotten = false;
    digest.number(material.transparent ? 1 : 0);
    for (const name of Object.keys(material.uniforms).sort()) {
      if (material.uniforms[name] === shared[name]) continue;
      digest.text(name);
      noteValue(material.uniforms[name].value);
    }
  },
};

const prints: { print: string; draws: number }[] = [];
const picture = { isTexture: true };
const CASES = 48;
const FRAMES = 6;
for (let round = 0; round < CASES; round++) {
  const dice = createDice(900 + round);
  digest = createDigest();
  draws = 0;
  names.clear();
  const pipeline = createPostPipeline({ renderer, sharedUniforms: shared } as never);

  const level = round % 4;
  for (const [key, , , values] of graphicsSettingDefs) gs[key] = values[level];
  // настоящий уровень без облегчённых настроек города
  Object.assign(gs, { bloom: 1, flare: level > 1 ? 1 : 0, shafts: [0, 1, 1, 2][level], refl: level, lens: [0.3, 0.3, 0.4, 0.6][level] });
  if (round >= 8) {
    Object.assign(gs, {
      aa: dice.below(3), ups: dice.between(0.5, 1), sharp: dice.below(2) * 0.3, ao: dice.below(3), gi: dice.below(3), shafts: dice.below(3),
      refl: dice.below(4), bloom: dice.below(3) * 0.7, flare: dice.below(2), mblur: dice.below(2), lens: dice.below(3) * 0.4,
      ev: dice.between(-2, 2), sat: dice.below(2) ? 1 : 1.2, con: dice.below(2) ? 1 : 0.9, warm: dice.between(-1, 1),
    });
  }
  const isMiddle = dice.below(2) === 1;
  deviceModeFlags.mid = () => isMiddle;
  applyFilmLook(dice.below(3) ? 0 : dice.below(9));
  const sky = { ...PRESETS[dice.below(8)], wet: dice.below(2) * dice.unit() };
  skyUniformNames.forEach((name: string, i: number) => shared[name].value.fromArray(sky[skyPresetColorKeys[i]]));
  shared.uSun.value.set(dice.between(-1, 1), dice.between(0, 1), dice.between(-1, 1)).normalize();
  shared.uDrop.value = dice.below(2) * 0.5;
  shared.tDrop.value = dice.below(2) ? picture : null;

  const tier = dice.below(3);
  pipeline.size(200 + dice.below(300), 100 + dice.below(200), tier, dice.below(5) ? 0 : 1, dice.below(2) ? 1 : 0.8);
  const count = dice.below(90);
  pipeline.lamps(Float32Array.from({ length: count * 5 }, () => dice.between(-90, 90)), count);
  const cars = Array.from({ length: 14 }, () => ({ owner: {}, place: [dice.between(-50, 50), dice.between(-50, 50), dice.between(0, 3)], speed: dice.below(3) * 0.4 }));
  const walkers = Array.from({ length: 70 }, () => ({ owner: {}, place: [dice.between(-50, 50), dice.between(-50, 50), 0] }));
  const camera = new PerspectiveCamera(dice.between(40, 80), dice.between(1, 2), 0.2, 20000);

  for (let frame = 0; frame < FRAMES; frame++) {
    camera.matrixWorld.makeRotationY(dice.between(-3, 3)).setPosition(dice.between(-20, 20), dice.between(1, 9), dice.between(-20, 20));
    camera.matrixWorldInverse.copy(camera.matrixWorld).invert();
    const still = camera.projectionMatrix.elements.slice();
    pipeline.jitterCamera(camera);
    digest.numbers(camera.projectionMatrix.elements);
    pipeline.unjit(camera);
    pipeline.jitR(camera);
    digest.numbers(camera.projectionMatrix.elements);
    pipeline.unjR(camera);
    if (still.some((value, i) => value !== camera.projectionMatrix.elements[i])) throw new Error('Камера не вернулась');
    if (!dice.below(5)) pipeline.cut();
    for (const { owner, place, speed } of cars) {
      place[0] += speed * dice.unit();
      place[1] -= speed;
      pipeline.trackVehicle(owner, place[0], place[1], place[2], dice.between(-3, 3), 0.9, 2.1, 1.5, dice.between(1, 80));
    }
    for (const { owner, place } of walkers) {
      if (dice.below(4)) place[0] += dice.between(-0.1, 0.1);
      digest.number(pipeline.go(owner, place[0], place[1], place[2]));
    }
    if (dice.below(3)) {
      const matrix = new Matrix4().makeRotationY(dice.between(-3, 3)).setPosition(dice.between(-9, 9), 1, dice.between(-9, 9));
      pipeline.own(1, 2, 3, dice.between(2, 5), matrix, dice.below(2) ? new Matrix4().makeRotationX(0.1) : null);
    }
    const grade = { ev: picture, sub: false } as any;
    shadeGrade(grade, sky, { economyLevel: dice.below(3) }, shared, lerp);
    shared.uCam.value.y = dice.between(0, 200);
    digest.number(exposureKey(sky, shared, clamp));
    pipeline.run(camera, grade);
    digest.number(shared.uFr.value).numbers(shared.uRes.value.toArray());
    await new Promise((done) => setTimeout(done));
  }
  prints.push({ print: digest.hex, draws });
}

const presets = createDigest();
for (const [key, sky] of Object.entries(timeOfDayPresets) as [string, any][]) {
  presets.text(key).text(sky.title);
  for (const name of [
    'azimuthDegrees', 'elevationDegrees', 'sun', 'zenith', 'horizon', 'antiSunHorizon', 'glow', 'top', 'bottom', 'night', 'lit', 'exp', 'key',
    'cloud', 'win', 'wet', 'highlightTint', 'shadowTint', 'saturation', 'autumn',
  ]) presets.numbers([sky[name]].flat());
}
const films = createDigest();
for (const [index, [title]] of filmLooks.entries()) {
  applyFilmLook(index);
  films.text(title).numbers(photoLook.g).numbers(photoLook.lift).numbers(photoLook.toneParams);
}
const out = new URL('../crates/render/src/post/trace.json', import.meta.url);
writeFileSync(out, `${JSON.stringify({ presets: presets.hex, films: films.hex, rounds: prints.map(({ print, draws }) => `${print} ${draws}`) }, null, 2)}\n`);
console.log(`проходов записано: ${prints.reduce((sum, { draws }) => sum + draws, 0)}`);
