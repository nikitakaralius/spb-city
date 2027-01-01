import { readFileSync } from 'node:fs';

type Move = (point: number[]) => number[];

/** цвет материала, null: такие места выбросить */
type Colors = Record<string, number[] | null>;

/** какая кость модели к какой части оружия относится, null: выбросить */
type Parts = Record<string, string | null>;

interface Piece {
  file: string;
  move: Move;
  colors: Colors;
  part?: string;
  /** только эти кости */
  only?: string[];
  /** лишние треугольники */
  without?: (points: number[][], part: string) => boolean;
}

interface GunSource {
  parts: Parts;
  pieces: Piece[];
  /** свои сменные детали: мушка и целик */
  modules?: Record<string, Piece | Piece[]>;
}

interface Triangle {
  part: string;
  corners: number[];
  color: number[];
  points: number[];
}

interface GltfNode {
  name: string;
  mesh?: number;
  children?: number[];
  matrix?: number[];
}

/** сетка модели, деталь, которой она принадлежит, и куда её ставит сцена */
interface Placed {
  primitives: Gltf['meshes'][number]['primitives'];
  owner?: string;
  place: Move;
}

interface Gltf {
  accessors: { bufferView: number; componentType: number; count: number; type: string; byteOffset?: number }[];
  bufferViews: { byteOffset?: number }[];
  skins?: { joints: number[] }[];
  scenes: { nodes: number[] }[];
  nodes: GltfNode[];
  materials: { name: string; pbrMetallicRoughness?: { baseColorFactor?: number[] } }[];
  meshes: { primitives: { attributes: Record<string, number>; indices: number; material: number }[] }[];
}

const SCALE = 20000;
const COMPONENTS: Record<string, number> = { SCALAR: 1, VEC3: 3, VEC4: 4 };
const ARRAYS: Record<number, typeof Uint8Array | typeof Uint16Array | typeof Uint32Array | typeof Float32Array> = { 5121: Uint8Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array };

const BLACK = [0.03, 0.031, 0.036];
const GRAPHITE = [0.06, 0.063, 0.07];
const COYOTE = [0.5, 0.27, 0.095];
const COYOTE_DARK = [0.25, 0.135, 0.05];
const STEEL = [0.24, 0.25, 0.27];
const WHITE = [0.8, 0.8, 0.78];
const PALETTE: Colors = {
  M_PCL_Flat_Black: BLACK,
  M_PCL_Flat_Black_Lighter: GRAPHITE,
  M_PCL_Flat_Grey_Darker: COYOTE,
  M_PCL_Flat_Grey_Dark: STEEL,
  M_PCL_Flat_White: WHITE,
  'M_PCL_Flat_Brown.Chestnut': [0.55, 0.16, 0.06],
  'M_PCL_Flat_Yellow.Brass': [0.75, 0.45, 0.1],
  M_PCL_Flat_Grey_Lighter: [0.45, 0.45, 0.45],
  'M_PCL_Flat_Red.Brick': [0.65, 0.03, 0.02],
  M_PCL_Flat_Grey_Light: STEEL,
  'M_PCL_Flat_Brown.Bole': [0.2, 0.12, 0.06],
};

const keep: Move = (point) => point;

const HOLLOW = new Set(['M_PCL_Flat_Glass', 'M_PCL_Flat_Blue.Cerulean']);
const isPaintedDot = (points: number[][]) => points.every(([x, y]) => Math.abs(x) < 0.0055 && y > 0.017 && y < 0.037);

const ORANGE = [0.62, 0.17, 0.035];
const SILVER = [0.3, 0.31, 0.33];
const SAND = [0.44, 0.31, 0.16];
const GUNMETAL = [0.1, 0.105, 0.12];
const KHAKI = [0.27, 0.22, 0.12];
const PLUM = [0.13, 0.04, 0.045];
const WOOD = [0.4, 0.135, 0.035];
const SHELL = [0.65, 0.03, 0.02];
const BRASS = [0.75, 0.45, 0.1];

/** Два цвета, которые у каждого оружия свои: src/weapon/modules/mounts.ts. */
const ACCENT = [1, 0, 1];
const SHADE = [0, 1, 0];
const LENS = { M_PCL_Flat_Glass: [0.012, 0.03, 0.05] };
const shift = (...by: number[]): Move => (point) => point.map((value, axis) => value + by[axis]);

/** Мушка AA-12 ниже кольца целика: вытягиваем её до линии прицела. */
const tallPost: Move = ([x, y, z]) => [x, z < -0.3 && y > 0.113 ? 0.113 + (y - 0.113) * 1.4 : y, z];

/** Лишние детали: внутренности оружия, которых не видно, и то, что стало сменным модулем. */
const without = (...names: string[]): Parts => Object.fromEntries(names.map((name) => [name, null]));

/** Модель, разрезанная на детали с именами рамы, затвора и магазина. own: какая деталь каким модулем стала. */
const cut = (name: string, colors: Colors, own: Record<string, string>, more: Record<string, Piece> = {}): GunSource => {
  const file = `${name}_TastyTony`;
  return {
    parts: { slide: 'slide', magazine: 'magazine', ...without(...Object.values(own)) },
    pieces: [{ file, move: keep, colors }],
    modules: { ...Object.fromEntries(Object.entries(own).map(([module, part]) => [module, { file, move: keep, colors, only: [part] }])), ...more },
  };
};

/** Откидные мушка и целик для винтовок, у которых своих нет. */
const flipUp = (...by: number[]): Piece => ({ file: 'Honey_Badger_TastyTony', move: shift(...by), colors: {}, only: ['irons'] });

const POLYMER = [0.022, 0.023, 0.027];
const BLUED = [0.05, 0.053, 0.063];
const BAKELITE = [0.34, 0.075, 0.025];
const AK12: Colors = {
  finish: BLUED, finish_milled: STEEL, polymer_furniture: POLYMER, polymer_mag: [0.03, 0.031, 0.036], mag_translucent: [0.16, 0.13, 0.08], follower_indicator: ORANGE,
};
const TAN = [0.36, 0.215, 0.1];
const M4: Colors = {
  finish: BLUED, finish_mid: STEEL, finish_secondary: GUNMETAL, finish_dark: BLACK, finish_bright: STEEL, finish_alu: GRAPHITE, chromed: STEEL, bolt: GUNMETAL,
  polymer: TAN, polymer_rough: COYOTE_DARK, polymer_black: POLYMER, finish_handguard: TAN, metal_FDE: TAN, mag_body: [0.27, 0.28, 0.27], floorplate: GUNMETAL,
  'magazine/polymer': POLYMER, 'longMagazine/polymer': POLYMER,
};
const HEXAGON: Colors = { finish_handguard: TAN, screws: STEEL, suppressor: [0.03, 0.031, 0.036], secondary: STEEL };
const DARK_HEXAGON: Colors = { ...HEXAGON, finish_handguard: GRAPHITE };
const GLOCK: Colors = { finish_dark: BLACK, finish_slide: [0.11, 0.115, 0.125], polymer: POLYMER, sights: WHITE, finish: STEEL, finish_barrel: STEEL };
const M9: Colors = { finish: SILVER, polymer: POLYMER, finish_bright: STEEL };
const R870: Colors = { finish: BLUED, finish_smooth: STEEL, brass: BRASS, shell: SHELL, plastic: POLYMER, wood: WOOD };
const SCAR: Colors = { white: WHITE, finish_black: POLYMER, metal_dark_shiny: POLYMER, metal_dark: POLYMER };
const AKM: Colors = { finish: BLUED, wood: WOOD, finish_milled: STEEL, wood_Inside: WOOD, polymer: PLUM, finish_mag: GUNMETAL };
const VITYAZ: Colors = { finish: BLUED, finish_smooth: BLUED, finish_bright: STEEL, polymer_furniture: POLYMER, polymer: [0.03, 0.031, 0.036], polymer_smooth: GRAPHITE };
/** В исходнике у Barrett цветов нет. */
const M82: Colors = {
  'Material.040': SAND, 'Material.042': SAND, 'Material.047': STEEL, 'Material.046': BLUED, 'Material.041': BLUED, 'Material.023': GRAPHITE, 'Material.026': GRAPHITE,
  'Material.045': GUNMETAL, 'Material.048': GUNMETAL, material_0: GUNMETAL, 'Material.043': STEEL, 'Material.044': STEEL, 'Material.020': POLYMER,
  'Material.049': STEEL, 'Material.050': STEEL, 'Material.051': STEEL, 'Material.052': STEEL, 'Material.053': STEEL,
};
const AK_MAGAZINE: Colors = { finish: BLUED, bakelite: BAKELITE };

/** Модули, общие для всего оружия. Каждый стоит в нуле, на место его ставит src/weapon/models/modules.ts. */
const SHARED: Record<string, Piece> = {
  holographic: { file: 'Holographic_West', move: keep, colors: {} },
  collimator: { file: 'RedDot_West', move: keep, colors: { 'M_PCL_Flat_Blue.Cerulean': ACCENT }, without: isPaintedDot },
  reflex: { file: 'Reflex_West', move: keep, colors: {} },
  magnifier: { file: 'Magnified_West', move: keep, colors: { ...LENS, 'M_PCL_Flat_Blue.Cerulean': ACCENT } },
  scope: { file: 'Scope_West', move: keep, colors: { ...LENS, M_PCL_Flat_Grey_Darker: BLACK, 'M_PCL_Flat_Blue.Cerulean': ACCENT } },
  heavyScope: { file: 'Scope_East', move: keep, colors: { ...LENS, M_PCL_Flat_Grey_Darker: GRAPHITE, 'M_PCL_Flat_Red.Brick': ACCENT } },
  suppressor: { file: 'Suppressor_West', move: keep, colors: { M_PCL_Flat_Black_Lighter: SHADE } },
  vertical: { file: 'Foregrip_West', move: keep, colors: { M_PCL_Flat_Black: SHADE, M_PCL_Flat_Black_Lighter: SHADE } },
  angled: { file: 'Foregrip_East', move: keep, colors: { M_PCL_Flat_Black: SHADE, M_PCL_Flat_Black_Lighter: SHADE } },
  pointer: { file: 'Laser_East', move: keep, colors: { M_PCL_Flat_Grey_Darker: ACCENT, 'M_PCL_Flat_Red.Brick': [0.9, 0.05, 0.03] } },
};

/** Детали, из которых собирают разные M4. */
const fromM4 = (move: Move, ...only: string[]): Piece => ({ file: 'M4A1_notcplkerry', move, colors: M4, only });
const fromM4Parts = (move: Move, ...only: string[]): Piece => ({ file: 'M4_Parts_notcplkerry', move, colors: M4, only });
const fromHoney = (...only: string[]): Piece => ({ file: 'Honey_Badger_TastyTony', move: keep, colors: {}, only });
/** Ствол длиннее: вытянута только часть впереди цевья. */
const longer: Move = ([x, y, z]) => [x, y, z < -0.3 ? -0.3 + (z + 0.3) * 2.8 : z];

/** Само оружие без модулей. */
const GUNS: Record<string, GunSource> = {
  pistol: {
    parts: { slide: 'slide', rear_sight: 'slide', front_sight: 'slide', extractor: 'slide', magazine: 'magazine', ...without('magazine_follower', '9mm', 'Circle', 'recoil_spring_guide') },
    pieces: [{ file: 'Glock17_notcplkerry', move: shift(0, 0.0248, -0.002), colors: GLOCK }],
  },
  rifle: {
    parts: {
      bolt_carrier: 'slide', bolt: 'slide',
      ...without('carryhandle', 'rear_sight', 'rear_sight_base', 'gas_block', 'flash_hider', 'magazine', 'follower', 'M855 - light AP'),
      ...without('handguard_upper', 'handguard_lower', 'handguard_cap_rear', 'handguard_cap_front', 'heeatshield', 'barrel', 'gas_tube', 'buttstock', 'buffer_tube'),
    },
    pieces: [{ file: 'M4A1_notcplkerry', move: keep, colors: M4 }, { file: 'M4_Magazines_notcplkerry', move: shift(-0.1, 0, 0.2), colors: M4, part: 'magazine', only: ['PMAG_30', 'floorplate'] }],
    modules: {
      irons: [
        { file: 'M4A1_notcplkerry', move: keep, colors: M4, only: ['gas_block'] },
        { file: 'M4_Parts_notcplkerry', move: shift(0, 0, -0.1), colors: M4, only: ['sights', 'rear_sight'] },
      ],
      guard: [fromM4(keep, 'barrel'), fromM4Parts(shift(0.1, -0.3, 0), 'M4A1_RIS', 'M4A1_RIS_lower')],
      classic: [
        { file: 'M4A1_notcplkerry', move: keep, colors: { ...M4, polymer: POLYMER }, only: ['handguard_upper', 'handguard_lower', 'handguard_cap_rear', 'handguard_cap_front'] },
        fromM4(keep, 'barrel'), fromM4Parts(shift(0.1, 0, 0.084), 'gas_block'),
      ],
      shortBarrel: [fromM4Parts(keep, 'barrel'), fromM4Parts(shift(0.1, -0.1, 0), 'Mk18_RIS', 'Mk18_RIS_lower')],
      longBarrel: [fromM4(longer, 'barrel'), fromM4Parts(shift(0.1, -0.3, 0), 'M4A1_RIS', 'M4A1_RIS_lower')],
      pdwBarrel: fromHoney('guard', 'suppressor'),
      stock: fromM4(keep, 'buttstock', 'buffer_tube'),
      noStock: fromM4(keep, 'buffer_tube'),
      pdwStock: fromHoney('stock'),
      steadyStock: { file: 'SCAR_notcplkerry', move: shift(0, 0, -0.045), colors: { ...SCAR, tan_stock: TAN }, only: ['stock_base', 'stock', 'stock_butt', 'shoulder_pad'] },
      flipIrons: flipUp(0, 0.005, 0),
      drumMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(0, 0, 0.715), colors: M4, only: ['Magpul_PMAG_D60'] },
      nineMagazine: { file: 'APC9_TastyTony', move: keep, colors: {}, only: ['magazine'] },
      heavyMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(-0.3, 0, 0.2), colors: { ...M4, polymer: TAN }, only: ['PMAG_10'] },
      hider: { file: 'M4A1_notcplkerry', move: keep, colors: M4, only: ['flash_hider'] },
      ownSuppressor: { file: 'M4_Parts_notcplkerry', move: keep, colors: M4, only: ['suppressor'] },
      shortMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(0, 0, 0.1), colors: M4, only: ['magazine_20rnd'] },
      longMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(0.1, 0, 0.2), colors: M4, only: ['PMAG_40'] },
    },
  },
  shotgun: {
    parts: { forend_tube_assembly: 'slide', handguard_wooden: 'slide', shell: null },
    pieces: [
      { file: 'R870_notcplkerry', move: shift(0, 0.03, 0.008), colors: R870 },
      { file: 'R870_notcplkerry', move: shift(0, 0, 0.04), colors: R870, part: 'magazine', only: ['shell'] },
    ],
  },
  beretta: {
    parts: { slide: 'slide', rear_sight: 'slide', safety: 'slide', magazine: 'magazine', ...without('cartridge', 'magazine_follower', 'sear', 'trigger_bar', 'recoil_spring_guide') },
    pieces: [{ file: 'M9_notcplkerry', move: shift(0, 0.0258, -0.004), colors: M9 }],
  },
  mp9: cut('MP9', { 'Material.004': GRAPHITE }, { irons: 'irons', vertical: 'grip' }),
  apc9: cut('APC9', {}, { irons: 'irons' }),
  scar: {
    parts: {
      Charging_handle: 'slide', bolt_carrier_group: 'slide', mag: 'magazine',
      ...without('rearsight', 'rearsight_base', 'frontsight', 'frontsight_base', 'muzzle_brake', '308 lol', '308 lol.001'),
    },
    pieces: [{ file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR }],
    modules: {
      irons: { file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR, only: ['rearsight', 'rearsight_base', 'frontsight', 'frontsight_base'] },
      hider: { file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR, only: ['muzzle_brake'] },
      ownSuppressor: { file: 'SCAR_Parts_notcplkerry', move: shift(0, 0.0122, -0.0745), colors: SCAR, only: ['silencer'] },
    },
  },
  aa12: cut('AA12', {}, { irons: 'irons' }, { irons: { file: 'AA12_TastyTony', move: tallPost, colors: {}, only: ['irons'] } }),
  mrad: cut('MRAD', { 'Material.004': KHAKI }, { hider: 'hider' }, { irons: flipUp(0, 0.023, 0) }),
  barrett: cut('Barrett_M82', M82, { hider: 'hider' }, { irons: flipUp(0, 0.034, 0.05) }),
  ak12: {
    parts: {
      bolt_carrier: 'slide', bolt: 'slide', magazine: 'magazine',
      ...without('rear_sight', 'handguard_lower', 'handguard_upper', 'side_rails', 'QD_muzzle_brake'),
      ...without('sear', 'hammer', 'recoil_spring', 'recoil_spring_guide', 'recoil_spring_guide_rear', 'follower', '545', 'casing_545'),
    },
    pieces: [{ file: 'AK12_notcplkerry', move: keep, colors: AK12 }],
    modules: {
      irons: { file: 'AK12_notcplkerry', move: keep, colors: AK12, only: ['rear_sight'] },
      guard: { file: 'AK12_notcplkerry', move: keep, colors: AK12, only: ['handguard_lower', 'handguard_upper', 'side_rails'] },
      brake: { file: 'AK12_notcplkerry', move: keep, colors: AK12, only: ['QD_muzzle_brake'] },
      hexagon: { file: 'AK_Hexagon_notcplkerry', move: shift(0, 0.1, 0), colors: HEXAGON, only: ['handguard_carbine_length'] },
      longMagazine: { file: 'AK_Magazines_notcplkerry', move: shift(0.1, 0, 0), colors: AK_MAGAZINE, only: ['mag_RPK_bake'] },
      ownSuppressor: { file: 'AK_Suppressor_notcplkerry', move: shift(0, 0, -0.41), colors: HEXAGON, only: ['full_suppressor'] },
    },
  },
  akm: {
    parts: {
      bolt_carrier: 'slide', bolt: 'slide', magazine: 'magazine',
      ...without('rear_sight', 'muzzle_brake', 'handguard_lower', 'handguard_upper', 'lower_handguard_cover'),
      ...without('sear', 'hammer', 'recoil_spring_guide', 'recoil_spring_guide_rear', 'magazine_follower', 'Circle'),
    },
    pieces: [{ file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM }],
    modules: {
      irons: { file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['rear_sight'] },
      guard: { file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['handguard_lower', 'handguard_upper', 'lower_handguard_cover'] },
      hexagon: { file: 'AK_Hexagon_notcplkerry', move: shift(0, 0.1175, 0), colors: DARK_HEXAGON, only: ['handguard_carbine_length'] },
      brake: { file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['muzzle_brake'] },
      longMagazine: { file: 'AK_Magazines_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['mag_RPK_ribbed'] },
      ownSuppressor: { file: 'AK_Suppressor_notcplkerry', move: shift(0, 0.0175, -0.425), colors: HEXAGON, only: ['full_suppressor'] },
    },
  },
  vityaz: {
    parts: {
      bolt: 'slide', mag: 'magazine',
      ...without('rear_sight', 'muzzle_brake', 'handguard_lower', 'handguard_upper'),
      ...without('hammer', 'recoil_spring', 'recoil_spring_guide', 'recoil_spring_guide_rear', 'mag_follower', '9mm', '9mm.006'),
    },
    pieces: [{ file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ }],
    modules: {
      irons: { file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ, only: ['rear_sight'] },
      guard: { file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ, only: ['handguard_lower', 'handguard_upper'] },
      hexagon: { file: 'AK_Hexagon_notcplkerry', move: shift(0, 0.1138, -0.0135), colors: DARK_HEXAGON, only: ['handguard_carbine_length'] },
      brake: { file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ, only: ['muzzle_brake'] },
      ownSuppressor: { file: 'AK_Suppressor_notcplkerry', move: shift(0, 0.0138, -0.262), colors: HEXAGON, only: ['full_suppressor'] },
    },
  },
  pp2000: cut('PP2000', {}, { irons: 'irons' }),
  saiga: cut('Saiga12', { 'Material.008': PLUM }, { irons: 'irons' }),
  svch: cut('SVCh', { 'Material.004': KHAKI }, { irons: 'irons', hider: 'hider' }),
};

const readGlb = (url: URL) => {
  const file = readFileSync(url);
  const headerLength = file.readUInt32LE(12);
  const gltf: Gltf = JSON.parse(file.subarray(20, 20 + headerLength) as unknown as string);
  const binary = file.subarray(28 + headerLength);
  const read = (index: number): number[][] => {
    const { bufferView, componentType, count, type, byteOffset = 0 } = gltf.accessors[index];
    const start = (gltf.bufferViews[bufferView].byteOffset ?? 0) + byteOffset;
    const Type = ARRAYS[componentType];
    const size = COMPONENTS[type];
    const values = new Type(Uint8Array.from(binary.subarray(start, start + count * size * Type.BYTES_PER_ELEMENT)).buffer);
    return Array.from({ length: count }, (_, i) => values.subarray(i * size, (i + 1) * size) as unknown as number[]);
  };
  return { gltf, read };
};

const apply = (matrix: number[]): Move => ([x, y, z]) => [0, 1, 2].map((row) => matrix[row] * x + matrix[row + 4] * y + matrix[row + 8] * z + matrix[row + 12]);

/** В одних моделях деталь это кость скелета, в других ветка сцены: её имя без номера в конце. */
const meshesOf = ({ skins, meshes, nodes, scenes }: Gltf): Placed[] => {
  if (skins) return meshes.map(({ primitives }) => ({ primitives, place: keep }));
  const walk = (index: number, place: Move, owner: string): Placed[] => {
    const { name, mesh, children = [], matrix } = nodes[index];
    const here: Move = matrix ? (point) => place(apply(matrix)(point)) : place;
    const own = mesh === undefined ? name.replace(/_\d+$/, '') : owner;
    return [...(mesh === undefined ? [] : [{ primitives: meshes[mesh].primitives, place: here, owner: own }]), ...children.flatMap((child) => walk(child, here, own))];
  };
  return scenes[0].nodes.flatMap((root) => walk(root, keep, ''));
};

const trianglesOf = ({ file, move, colors, part: whole, only, without = () => false }: Piece, parts: Parts, folder: URL): Triangle[] => {
  const { gltf, read } = readGlb(new URL(`${file}.glb`, folder));
  const joints = gltf.skins?.[0].joints.map((index: number) => gltf.nodes[index].name);
  return meshesOf(gltf).flatMap(({ primitives, owner, place }) => primitives.map((primitive) => ({ ...primitive, owner, place }))).flatMap(({ attributes, indices, material, owner, place }) => {
    if (owner && (only ? !only.includes(owner) : parts[owner] === null)) return [];
    const { name, pbrMetallicRoughness } = gltf.materials[material];
    if (colors[name] === null || (HOLLOW.has(name) && !colors[name])) return [];
    const painted = colors[name] ?? PALETTE[name] ?? pbrMetallicRoughness?.baseColorFactor?.slice(0, 3);
    if (!painted) throw new Error(`Нет цвета для материала ${name}`);
    const points = read(attributes.POSITION).map((point) => move(place([...point])));
    const [owners, weights] = joints ? [read(attributes.JOINTS_0), read(attributes.WEIGHTS_0)] : [];
    const jointOf = (vertex: number) => owner ?? joints![owners![vertex][weights![vertex].indexOf(Math.max(...weights![vertex]))]];
    const partOf = (vertex: number) => {
      if (only && !only.includes(jointOf(vertex))) return null;
      if (whole || !(joints || owner)) return whole ?? 'frame';
      const joint = jointOf(vertex);
      return joint in parts ? parts[joint] : 'frame';
    };
    const order = read(indices).map(([index]) => index);
    return Array.from({ length: order.length / 3 }, (_, i) => {
      const corners = order.slice(i * 3, i * 3 + 3);
      const part = partOf(corners[0]);
      return { part, corners, color: colors[`${part}/${name}`] ?? painted, points: corners.flatMap((index) => points[index]) };
    }).filter(({ part, corners }) => part && !without(corners.map((index) => points[index]), part)) as Triangle[];
  });
};

const allModules = (modules: Record<string, Piece | Piece[]>, joints: Parts, folder: URL) => Object.entries(modules).flatMap(([part, pieces]) => [pieces].flat().flatMap((piece) => trianglesOf({ ...piece, part }, piece.only ? {} : joints, folder)));

/** first: цвета, у которых номер в палитре постоянный. */
const pack = (triangles: Triangle[], names: string[], first: number[][] = []) => {
  const palette = [...new Set([...first, ...triangles.map(({ color }) => color)])];
  const packed = (part: string) => {
    const own = triangles.filter((triangle) => triangle.part === part);
    const values = Int16Array.from(own.flatMap(({ color, points }) => [palette.indexOf(color), ...points.map((value: number) => Math.round(value * SCALE))]));
    return [part, Buffer.from(values.buffer).toString('base64')];
  };
  return { scale: SCALE, palette, parts: Object.fromEntries(names.map(packed)) };
};

const packGun = ({ parts: joints, pieces, modules = {} }: GunSource, folder: URL) => {
  const triangles = [...pieces.flatMap((piece) => trianglesOf(piece, joints, folder)), ...allModules(modules, joints, folder)];
  const { parts, ...model } = pack(triangles, ['frame', 'slide', 'magazine', ...Object.keys(modules)]);
  const { frame, slide, magazine, ...own } = parts;
  return { ...model, parts: { frame, slide, magazine }, ...(Object.keys(own).length && { modules: own }) };
};

export const packGuns = (folder: URL) =>
  JSON.stringify({
    ...Object.fromEntries(Object.entries(GUNS).map(([name, gun]) => [name, packGun(gun, folder)])),
    modules: pack(allModules(SHARED, {}, folder), Object.keys(SHARED), [ACCENT, SHADE]),
  });
