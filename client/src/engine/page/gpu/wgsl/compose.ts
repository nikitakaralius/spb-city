import prelude from './prelude.wgsl';
import type { Field, Shaders } from '../engine.ts';
import { KINDS, declareFields, placeFields, readType, sizeOf } from './numbers.ts';
import { reachable, readDeclarations, rename } from './source.ts';
import type { Declaration } from './source.ts';

/** Это рендер узнаёт сам в начале каждого прохода. */
const PASS = [
  { name: 'projectionMatrix', kind: 'mat4', count: 0 },
  { name: 'viewMatrix', kind: 'mat4', count: 0 },
  { name: 'cameraPosition', kind: 'vec3', count: 0 },
  { name: 'viewportSize', kind: 'vec2', count: 0 },
  { name: 'eyeClip', kind: 'vec4', count: 0 },
  { name: 'depthTurn', kind: 'vec2', count: 0 },
];

/** Общие значения игры, затем значения прохода. Раскладка одна на все шейдеры. */
export const placeShared = (values: Pick<Field, 'name' | 'kind' | 'count'>[]) => placeFields([...values, ...PASS]);

const IMAGES: { [type: string]: string } = {
  'texture_2d<f32>': 'sampler2D',
  'texture_2d_array<f32>': 'sampler2DArray',
  'texture_3d<f32>': 'sampler3D',
  texture_depth_2d: 'sampler2DShadow',
};

/** Что видеокарта сообщает шейдеру сама: имя, тип, откуда и как перевести. */
const GIVEN: { [name: string]: [type: string, source: string, sourceType: string, value: string] } = {
  vertexIndex: ['i32', 'vertex_index', 'u32', 'i32(given_vertexIndex)'],
  instanceIndex: ['i32', 'instance_index', 'u32', 'i32(given_instanceIndex)'],
  fragCoord: ['vec4f', 'position', 'vec4f', 'given_fragCoord'],
  isFront: ['bool', 'front_facing', 'bool', 'given_isFront'],
};

const HEADER = 'diagnostic(off, derivative_uniformity);\n';
const UNIFORM = '@group(0) @binding(0) var<uniform> game: Game;\n';
const OWN = '@group(1) @binding(0) var<uniform> own: Own;\n';

const known = new Map<string, Map<string, Declaration>>();

/** Разбирает шейдер один раз. */
export const readShader = (source: string) => {
  let declarations = known.get(source);
  if (!declarations) known.set(source, (declarations = readDeclarations(source)));
  return declarations;
};

const preludeOf = readDeclarations(prelude);

const isMade = ({ role }: Declaration) => role === 'fn' || role === 'const' || role === 'var';
const isInteger = (type: string) => /^(i32|u32|vec\d[iu])$/.test(type);
const has = (parts: Declaration[], name: string) => parts.some(({ words }) => words.has(name));

/** В вершинном шейдере уровень картинки сам не выбирается: берём верхний. */
const atTopLevel = (text: string) => {
  let result = text.replaceAll('textureSampleCompare(', 'textureSampleCompareLevel(');
  for (let at = result.indexOf('textureSample('); at >= 0; at = result.indexOf('textureSample(', at + 1)) {
    let end = at + 'textureSample('.length;
    for (let depth = 1; depth; end++) depth += result[end] === '(' ? 1 : result[end] === ')' ? -1 : 0;
    result = `${result.slice(0, at)}textureSampleLevel(${result.slice(at + 'textureSample('.length, end - 1)}, 0.0)${result.slice(end)}`;
  }
  return result;
};

/** Точек с размером в WebGPU нет: вместо точки рисуем квадрат. */
const SQUARE = `  let corner = vec2f(vec2u(given_corner & 1u, given_corner >> 1u)) * 2.0 - 1.0;
  pointCoord = vec2f(corner.x, -corner.y) * 0.5 + 0.5;
  clipPosition = vec4f(clipPosition.xy + corner * pointSize / game.viewportSize * clipPosition.w, clipPosition.zw);
`;

/** Строки картинки в памяти идут снизу вверх, а z шейдеры считают от дальней границы: там он ноль, ближе меньше нуля. */
const PLACE = 'vec4f(clipPosition.x, -clipPosition.y, dot(clipPosition.zw, game.depthTurn), clipPosition.w)';

/** Собирает из пары шейдеров игры готовые модули и описывает, какие данные им нужны. */
export const composeShaders = (
  vertexSource: string,
  fragmentSource: string,
  sharedFields: Field[],
  integers: { [name: string]: string },
  isSoft = false,
): Shaders => {
  const read = (source: string) => {
    const declarations = new Map([...preludeOf, ...readShader(source)]);
    return reachable(declarations, isSoft ? ['main', 'coverageOf'] : ['main']);
  };
  const vertexParts = read(vertexSource).filter(({ name }) => name !== 'coverageOf');
  const fragmentParts = read(fragmentSource);
  const uniforms = new Map<string, Declaration>();
  for (const part of [...vertexParts, ...fragmentParts])
    if (part.role === 'uniform' && !uniforms.has(part.name)) uniforms.set(part.name, part);
  const values = [...uniforms.values()].map(({ name, type }) => ({ name, type, ...readType(type) }));

  const isPoints = has(vertexParts, 'pointSize');
  // под именем общего значения шейдер может держать своё, другого вида
  const isShared = ({ name, kind }: { name: string; kind: string }) =>
    sharedFields.some((field) => field.name === name && field.kind === kind);
  const images = values.filter(({ type }) => type in IMAGES);
  const own = placeFields(values.filter((value) => !(value.type in IMAGES) && !isShared(value)));
  const shared = values.filter(isShared);
  const places = new Map([...shared.map(({ name }) => [name, `game.${name}`]), ...own.map(({ name }) => [name, `own.${name}`])] as [
    string,
    string,
  ][]);

  const head = (parts: Declaration[], isVertex: boolean) => {
    const needsShared = isVertex || shared.some(({ name }) => has(parts, name));
    const needsOwn = own.some(({ name }) => has(parts, name));
    const seen = images.flatMap(({ name, type }, i) =>
      has(parts, name)
        ? `@group(2) @binding(${i * 2}) var ${name}: ${type};\n@group(2) @binding(${i * 2 + 1}) var ${name}Sampler: sampler${type === 'texture_depth_2d' ? '_comparison' : ''};\n`
        : [],
    );
    return (
      HEADER +
      (needsShared ? declareFields('Game', sharedFields) + UNIFORM : '') +
      (needsOwn ? declareFields('Own', own) + OWN : '') +
      seen.join('')
    );
  };
  const body = (parts: Declaration[]) =>
    rename(
      parts
        .filter(isMade)
        .map(({ text }) => text)
        .join('\n'),
      places,
    );
  const privates = (parts: Declaration[], roles: string[]) =>
    parts
      .filter(({ role }) => roles.includes(role))
      .map(({ name, type }) => `var<private> ${name}: ${type};\n`)
      .join('');

  const given = (parts: Declaration[], names: string[]) => {
    const used = names.filter((name) => has(parts, name));
    return {
      globals: used.map((name) => `var<private> ${name}: ${GIVEN[name][0]};\n`).join(''),
      inputs: used.map((name) => `@builtin(${GIVEN[name][1]}) given_${name}: ${GIVEN[name][2]}`),
      starts: used.map((name) => `  ${name} = ${GIVEN[name][3]};\n`).join(''),
    };
  };

  const attributes = vertexParts
    .filter(({ role }) => role === 'in')
    .map(({ name, type }, location) => ({ name, type, kind: KINDS[type], location }));
  const taken = fragmentParts.filter(({ role }) => role.endsWith('in'));
  for (const { name } of taken)
    if (!vertexParts.some((part) => part.name === name && part.role.endsWith('out')))
      throw new Error(`вершинный шейдер не передаёт ${name}`);
  const passed = taken.map(({ name, type, role }, location) => ({
    name,
    type,
    place: `@location(${location})${role.startsWith('flat') || isInteger(type) ? ' @interpolate(flat)' : ''}`,
  }));
  if (isPoints && has(fragmentParts, 'pointCoord'))
    passed.push({ name: 'pointCoord', type: 'vec2f', place: `@location(${passed.length})` });

  const fromGpu = given(vertexParts, isPoints ? [] : ['vertexIndex', 'instanceIndex']);
  const pointGlobals = isPoints
    ? 'var<private> pointSize: f32 = 1.0;\nvar<private> pointCoord: vec2f;\nvar<private> vertexIndex: i32;\nvar<private> instanceIndex: i32;\n'
    : '';
  const pointInputs = isPoints ? ['@builtin(vertex_index) given_corner: u32', '@builtin(instance_index) given_point: u32'] : [];
  const wholeType = (name: string, type: string) =>
    (type === 'f32' ? { i: 'i32', u: 'u32' }[integers[name]] : type.replace(/f$/, integers[name]))!;
  const vertexInputs = attributes.map(
    ({ name, type, location }) => `@location(${location}) given_${name}: ${integers[name] ? wholeType(name, type) : type}`,
  );
  const vertex = `${head(vertexParts, true)}var<private> clipPosition: vec4f;
${pointGlobals}${fromGpu.globals}${privates(vertexParts, ['in', 'out', 'flat out'])}
${atTopLevel(body(vertexParts))}
struct Passed {
  @builtin(position) place: vec4f,
${passed.map(({ name, type, place }) => `  ${place} ${name}: ${type},\n`).join('')}}

@vertex
fn vertexMain(${[...pointInputs, ...fromGpu.inputs, ...vertexInputs].join(', ')}) -> Passed {
${isPoints ? '  vertexIndex = i32(given_point);\n' : ''}${fromGpu.starts}${attributes.map(({ name, type }) => `  ${name} = ${integers[name] ? `${type}(given_${name})` : `given_${name}`};\n`).join('')}  main();
${isPoints ? SQUARE : ''}  return Passed(${[PLACE, ...passed.map(({ name }) => name)].join(', ')});
}
`;

  const seenByFragment = given(fragmentParts, ['fragCoord', 'isFront']);
  const outs = fragmentParts.filter(({ role }) => role === 'out');
  const writesDepth = has(fragmentParts, 'fragDepth');
  const results = [
    ...outs.map(({ name, type }, location) => ({ place: `@location(${location})`, name, type, value: name })),
    ...(writesDepth ? [{ place: '@builtin(frag_depth)', name: 'fragDepth', type: 'f32', value: 'fragDepth' }] : []),
    ...(isSoft && outs.length
      ? [{ place: '@builtin(sample_mask)', name: 'mask', type: 'u32', value: `coverageOf(${outs[0].name}.w)` }]
      : []),
  ];
  const fragmentInputs = [...seenByFragment.inputs, ...passed.map(({ name, type, place }) => `${place} given_${name}: ${type}`)].join(', ');
  const fragment = `${head(fragmentParts, false)}${seenByFragment.globals}${writesDepth ? 'var<private> fragDepth: f32;\n' : ''}${passed.map(({ name, type }) => `var<private> ${name}: ${type};\n`).join('')}${privates(fragmentParts, ['out'])}
${body(fragmentParts)}
${results.length ? `struct Painted {\n${results.map(({ place, name, type }) => `  ${place} ${name}: ${type},\n`).join('')}}\n` : ''}
@fragment
fn fragmentMain(${fragmentInputs})${results.length ? ' -> Painted' : ''} {
${seenByFragment.starts}${passed.map(({ name }) => `  ${name} = given_${name};\n`).join('')}  main();
${results.length ? `  return Painted(${results.map(({ value }) => value).join(', ')});\n` : ''}}
`;

  return {
    vertex,
    fragment,
    own,
    own_size: sizeOf(own),
    textures: images.map(({ name, type }, i) => ({
      name,
      kind: IMAGES[type],
      binding: i * 2,
      in_vertex: has(vertexParts, name),
      in_fragment: has(fragmentParts, name),
    })),
    attributes: attributes.map(({ name, kind, location }) => ({ name, kind, location })),
    is_points: isPoints,
    uses_shared: true,
  };
};
