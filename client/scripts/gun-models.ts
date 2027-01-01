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
  /** только то, что между этими точками вдоль ствола, уже на месте */
  slice?: number[];
  /** лишние треугольники */
  without?: (points: number[][], part: string) => boolean;
}

interface GunSource {
  parts: Parts;
  pieces: Piece[];
  /** где кончается сама коробка: спереди сменный ствол, сзади сменный приклад */
  trim?: number[];
  /** свои сменные детали */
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
const inTurn = (...moves: Move[]): Move => (point) => moves.reduce((at, move) => move(at), point);
/** Ствол другой длины: всё, что впереди точки from, уезжает, а трубка тянется следом. */
const push = (from: number, by: number): Move => ([x, y, z]) => [x, y, z < from ? z + by : z];
/** Размер меняется вокруг точки around. */
const grow = (around: number[], ...times: number[]): Move => (point) => point.map((value, axis) => around[axis] + (value - around[axis]) * times[axis]);
const [NOSE, TAIL] = [-9, 9];

/** Мушка AA-12 ниже кольца целика: вытягиваем её до линии прицела. */
const tallPost: Move = ([x, y, z]) => [x, z < -0.3 && y > 0.113 ? 0.113 + (y - 0.113) * 1.4 : y, z];

/** Лишние детали: внутренности оружия, которых не видно, и то, что стало сменным модулем. */
const without = (...names: string[]): Parts => Object.fromEntries(names.map((name) => [name, null]));

/** Модель, разрезанная на детали с именами рамы, затвора и магазина. own: какая деталь каким модулем стала. */
const cut = (name: string, colors: Colors, own: Record<string, string>, more: Record<string, Piece | Piece[]> = {}, trim?: number[]): GunSource => {
  const file = `${name}_TastyTony`;
  return {
    parts: { slide: 'slide', magazine: 'magazine', ...without(...Object.values(own)) },
    pieces: [{ file, move: keep, colors }],
    trim,
    modules: { ...Object.fromEntries(Object.entries(own).map(([module, part]) => [module, { file, move: keep, colors, only: [part] }])), ...more },
  };
};

/** Перед и зад слитой модели. */
const frontOf = (name: string, colors: Colors, to: number, move: Move = keep, from = NOSE): Piece => ({ file: `${name}_TastyTony`, move, colors, only: ['frame'], slice: [from, to] });
const backOf = (name: string, colors: Colors, from: number, move: Move = keep): Piece => ({ file: `${name}_TastyTony`, move, colors, only: ['frame'], slice: [from, TAIL] });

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
const MRAD: Colors = { 'Material.004': KHAKI };
const SVCH: Colors = { 'Material.004': KHAKI };
const SAIGA: Colors = { 'Material.008': PLUM };
const M82: Colors = {
  'Material.040': SAND, 'Material.042': SAND, 'Material.047': STEEL, 'Material.046': BLUED, 'Material.041': BLUED, 'Material.023': GRAPHITE, 'Material.026': GRAPHITE,
  'Material.045': GUNMETAL, 'Material.048': GUNMETAL, material_0: GUNMETAL, 'Material.043': STEEL, 'Material.044': STEEL, 'Material.020': POLYMER,
  'Material.049': STEEL, 'Material.050': STEEL, 'Material.051': STEEL, 'Material.052': STEEL, 'Material.053': STEEL,
};
const AKSU: Colors = { finish: BLUED, finish_milled: STEEL, wood: WOOD, polymer_mag: PLUM };
const RPK: Colors = { finish: BLUED, finish_milled: STEEL, polymer_furniture: POLYMER, polymer_rough: POLYMER, polymer_black: POLYMER };
const SCAR_L: Colors = { finish_bright: STEEL, fde_mag: TAN };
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
/** Приклады с других моделей: y и z, где у оружия кончается коробка. */
const pdwStock = (y: number, z: number): Piece => ({ ...fromHoney('stock'), move: shift(0, y, z - 0.163) });
const scarStock = (y: number, z: number, color: number[]): Piece => ({ file: 'SCAR_notcplkerry', move: shift(0, y, z - 0.21), colors: { ...SCAR, tan_stock: color }, only: ['stock_base', 'stock', 'stock_butt', 'shoulder_pad'] });
const sniperStock = (y: number, z: number, color: number[]): Piece => ({ file: 'SCAR_PR_notcplkerry', move: shift(0, y, z - 0.255), colors: { ...SCAR, tan_stock: color, 'tan_stock.001': color, 'plastic_black.001': POLYMER, 'metal_dark_shiny.001': POLYMER, plastic_black: POLYMER, tan_grip: POLYMER, polymer: POLYMER }, only: ['stock_base', 'stock_butt', 'shoulder_pad'] });
const foldingStock = (y: number, z = 0): Piece => ({ file: 'AKS74UN_notcplkerry', move: shift(0, y, z), colors: AKSU, only: ['folding_stock'] });
const clubStock = (y: number, color: number[]): Piece => ({ file: 'RPK74M_notcplkerry', move: shift(0, y, 0), colors: { ...RPK, polymer_furniture: color }, only: ['folding_stock'] });
const polymerStock = (y: number, z: number): Piece => ({ file: 'AK12_notcplkerry', move: shift(0, y, z - 0.185), colors: AK12, only: ['stock', 'folding_stock'] });
/** Барабан от M4, подогнанный под чужую шахту: at, где его верх. */
const drumAt = (at: number[], size = 1): Piece => ({ file: 'M4_Magazines_notcplkerry', move: inTurn(shift(0, 0, 0.695), grow([0, 0, 0], size, size, size), shift(...at)), colors: { ...M4, polymer_black: POLYMER }, only: ['Magpul_PMAG_D60'] });

/** Всё, что у Калашникова впереди коробки. */
const AK_FRONT = ['receiver', 'gas_tube', 'gas_plug', 'cleaning_rod', 'lower_handguard_cover', 'lower_handguard_retainer'];
const GUARDS = ['handguard_lower', 'handguard_upper'];
const AK_CUT = -0.115;
const akFront = (file: string, colors: Colors, move: Move, ...guards: string[]): Piece[] => [
  { file: `${file}_notcplkerry`, move, colors, only: AK_FRONT, slice: [NOSE, AK_CUT] },
  ...guards.map((guard) => ({ file: `${file}_notcplkerry`, move, colors, only: [guard] })),
];
const hexagonGuard = (colors: Colors, y: number, z = 0): Piece => ({ file: 'AK_Hexagon_notcplkerry', move: shift(0, 0.1 + y, z), colors, only: ['handguard_carbine_length'] });
const bipodOf = (y: number, z = 0): Piece => ({ file: 'RPK74M_notcplkerry', move: shift(0, y, z), colors: RPK, only: ['bipod_R', 'bipod_L', 'bipods_base'] });
/** В исходнике РПК-16 лежит вдоль другой оси. */
const turned: Move = ([x, y, z]) => [z, y, -x];
const akDrum = (y: number): Piece => ({ file: 'RPK16_notcplkerry', move: inTurn(turned, shift(0, y, 0)), colors: { finish: BLUED, polymer: POLYMER }, only: ['magazine'] });

/** Ствол длиннее: вытянута только часть впереди цевья. */
const longer: Move = ([x, y, z]) => [x, y, z < -0.3 ? -0.3 + (z + 0.3) * 2.8 : z];

const glockBarrel = (move: Move): Piece => ({ file: 'Glock17_notcplkerry', move: inTurn(shift(0, 0.0248, -0.002), move), colors: GLOCK, only: ['barrel'] });
const r870Barrel = (move: Move): Piece => ({ file: 'R870_notcplkerry', move: inTurn(shift(0, 0.03, 0.008), move), colors: R870, only: ['barrel'] });
const r870Stock = (slice?: number[]): Piece => ({ file: 'R870_notcplkerry', move: shift(0, 0.03, 0.008), colors: R870, only: ['buttstock_wooden'], slice });
const scarFront = (move: Move): Piece => ({ file: 'SCAR_notcplkerry', move: inTurn(shift(0, 0.0122, -0.0345), move), colors: SCAR, only: ['upper', 'rail_sides'], slice: [NOSE, -0.16] });
const vityazFront = (move: Move, ...guards: string[]): Piece => ({ file: 'Vityaz_notcplkerry', move: inTurn(shift(0, 0.0138, -0.0135), move), colors: VITYAZ, only: ['barrel', ...guards] });
const berettaBarrel = (move: Move): Piece => ({ file: 'M9_notcplkerry', move: inTurn(shift(0, 0.0258, -0.004), move), colors: M9, only: ['barrel'] });
/** Складной приклад от MP9 на рукояти пистолета. */
const pistolStock = (y: number, z: number): Piece => backOf('MP9', { 'Material.004': GRAPHITE }, z, shift(0, y - 0.012, z - 0.135));

/** Само оружие без модулей. */
const GUNS: Record<string, GunSource> = {
  pistol: {
    parts: { slide: 'slide', rear_sight: 'slide', front_sight: 'slide', extractor: 'slide', magazine: 'magazine', ...without('barrel', 'magazine_follower', '9mm', 'Circle', 'recoil_spring_guide') },
    pieces: [{ file: 'Glock17_notcplkerry', move: shift(0, 0.0248, -0.002), colors: GLOCK }],
    modules: {
      guard: glockBarrel(keep),
      longBarrel: glockBarrel(push(-0.09, -0.045)),
      steadyStock: pistolStock(0.008, 0.072),
      autoMagazine: { file: 'G18_notcplkerry', move: shift(-0.1, 0.0248, -0.002), colors: GLOCK, only: ['magazine_33rnd'] },
    },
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
      swiftMagazine: { file: 'APC9_TastyTony', move: keep, colors: {}, only: ['magazine'] },
      heavyMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(-0.3, 0, 0.2), colors: { ...M4, polymer: TAN }, only: ['PMAG_10'] },
      hider: { file: 'M4A1_notcplkerry', move: keep, colors: M4, only: ['flash_hider'] },
      ownSuppressor: { file: 'M4_Parts_notcplkerry', move: keep, colors: M4, only: ['suppressor'] },
      shortMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(0, 0, 0.1), colors: M4, only: ['magazine_20rnd'] },
      longMagazine: { file: 'M4_Magazines_notcplkerry', move: shift(0.1, 0, 0.2), colors: M4, only: ['PMAG_40'] },
    },
  },
  shotgun: {
    parts: { forend_tube_assembly: 'slide', handguard_wooden: 'slide', ...without('shell', 'barrel', 'buttstock_wooden') },
    pieces: [
      { file: 'R870_notcplkerry', move: shift(0, 0.03, 0.008), colors: R870 },
      { file: 'R870_notcplkerry', move: shift(0, 0, 0.04), colors: R870, part: 'magazine', only: ['shell'] },
    ],
    modules: {
      guard: r870Barrel(keep),
      shortBarrel: r870Barrel(push(-0.4, 0.14)),
      longBarrel: r870Barrel(push(-0.4, -0.12)),
      stock: r870Stock(),
      noStock: r870Stock([NOSE, 0.272]),
      steadyStock: [r870Stock([NOSE, 0.262]), polymerStock(0.008, 0.235)],
    },
  },
  beretta: {
    parts: { slide: 'slide', rear_sight: 'slide', safety: 'slide', magazine: 'magazine', ...without('barrel', 'cartridge', 'magazine_follower', 'sear', 'trigger_bar', 'recoil_spring_guide') },
    pieces: [{ file: 'M9_notcplkerry', move: shift(0, 0.0258, -0.004), colors: M9 }],
    modules: { guard: berettaBarrel(keep), longBarrel: berettaBarrel(push(-0.09, -0.06)), steadyStock: pistolStock(0.005, 0.078) },
  },
  mp9: cut('MP9', { 'Material.004': GRAPHITE }, { irons: 'irons', vertical: 'grip' }, {
    guard: frontOf('MP9', { 'Material.004': GRAPHITE }, -0.115),
    longBarrel: frontOf('MP9', { 'Material.004': GRAPHITE }, -0.115, push(-0.145, -0.1)),
    stock: backOf('MP9', { 'Material.004': GRAPHITE }, 0.135),
    steadyStock: backOf('APC9', {}, 0.145, shift(0, -0.034, -0.014)),
    drumMagazine: drumAt([0, -0.07, 0.01], 0.8),
  }, [-0.115, 0.135]),
  apc9: cut('APC9', {}, { irons: 'irons' }, {
    guard: frontOf('APC9', {}, -0.07),
    shortBarrel: [frontOf('APC9', {}, -0.07, keep, -0.132), frontOf('APC9', {}, -0.13, shift(0, 0, 0.052))],
    longBarrel: frontOf('APC9', {}, -0.07, push(-0.2, -0.13)),
    stock: backOf('APC9', {}, 0.145),
    pdwStock: pdwStock(0.02, 0.145),
    steadyStock: scarStock(0.012, 0.145, GRAPHITE),
    drumMagazine: drumAt([0, -0.045, -0.035], 0.8),
    heavyMagazine: { file: 'APC9_TastyTony', move: grow([0, -0.06, -0.035], 1.25, 0.85, 1.35), colors: {}, only: ['magazine'] },
  }, [-0.07, 0.145]),
  scar: {
    parts: {
      Charging_handle: 'slide', bolt_carrier_group: 'slide', mag: 'magazine',
      ...without('rearsight', 'rearsight_base', 'frontsight', 'frontsight_base', 'muzzle_brake', '308 lol', '308 lol.001'),
      ...without('stock_base', 'stock', 'stock_butt', 'shoulder_pad'),
    },
    trim: [-0.16, TAIL],
    pieces: [{ file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR }],
    modules: {
      irons: { file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR, only: ['rearsight', 'rearsight_base', 'frontsight', 'frontsight_base'] },
      hider: { file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR, only: ['muzzle_brake'] },
      ownSuppressor: { file: 'SCAR_Parts_notcplkerry', move: shift(0, 0.0122, -0.0745), colors: SCAR, only: ['silencer'] },
      guard: scarFront(keep),
      shortBarrel: scarFront(push(-0.37, 0.11)),
      longBarrel: [
        { file: 'SCAR_PR_notcplkerry', move: inTurn(shift(0, 0.0122, -0.0745), push(-0.5, -0.03)), colors: { ...SCAR, material: SCAR.tan_lower, material_5: SCAR.material }, only: ['lower'], slice: [NOSE, -0.16] },
      ],
      stock: scarStock(0.0122, 0.1755, [0.36, 0.215, 0.1]),
      noStock: { file: 'SCAR_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR, only: ['stock_base'] },
      pdwStock: pdwStock(0.02, 0.18),
      steadyStock: sniperStock(0.0122, 0.18, TAN),
      drumMagazine: { file: 'Drum308_notcplkerry', move: shift(0, 0.0122, 0.012), colors: { polymer_black: POLYMER }, only: ['Magpul_PMAG_D50_LR_SR'] },
      swiftMagazine: { file: 'SCAR_L_notcplkerry', move: shift(0, 0.0122, -0.0345), colors: SCAR_L, only: ['magazine'] },
    },
  },
  aa12: cut('AA12', {}, { irons: 'irons' }, {
    irons: { file: 'AA12_TastyTony', move: tallPost, colors: {}, only: ['irons'] },
    guard: frontOf('AA12', {}, -0.34),
    shortBarrel: frontOf('AA12', {}, -0.34, push(-0.4, 0.06)),
    longBarrel: frontOf('AA12', {}, -0.34, push(-0.4, -0.14)),
    stock: backOf('AA12', {}, 0.25),
    pdwStock: pdwStock(0.03, 0.25),
    drumMagazine: drumAt([0, 0, -0.03], 1.25),
  }, [-0.34, 0.25]),
  mrad: cut('MRAD', MRAD, { hider: 'hider' }, {
    irons: flipUp(0, 0.023, 0),
    guard: frontOf('MRAD', MRAD, -0.35),
    shortBarrel: frontOf('MRAD', MRAD, -0.35, push(-0.6, 0.22)),
    longBarrel: frontOf('MRAD', MRAD, -0.35, push(-0.6, -0.12)),
    stock: backOf('MRAD', MRAD, 0.235),
    pdwStock: pdwStock(0.016, 0.235),
    swiftMagazine: { file: 'SCAR_PR_notcplkerry', move: shift(0, -0.01, -0.065), colors: { ...SCAR, tan_grip: POLYMER, mag_fde: POLYMER }, only: ['mag_10'] },
  }, [-0.35, 0.235]),
  barrett: cut('Barrett_M82', M82, { hider: 'hider' }, {
    irons: flipUp(0, 0.034, 0.05),
    guard: frontOf('Barrett_M82', M82, -0.34),
    shortBarrel: frontOf('Barrett_M82', M82, -0.34, push(-0.6, 0.2)),
    longBarrel: frontOf('Barrett_M82', M82, -0.34, push(-0.6, -0.13)),
  }, [-0.34, TAIL]),
  ak12: {
    parts: {
      bolt_carrier: 'slide', bolt: 'slide', magazine: 'magazine',
      ...without('rear_sight', 'handguard_lower', 'handguard_upper', 'side_rails', 'QD_muzzle_brake', 'stock', 'folding_stock', 'gas_plug'),
      ...without('sear', 'hammer', 'recoil_spring', 'recoil_spring_guide', 'recoil_spring_guide_rear', 'follower', '545', 'casing_545'),
    },
    pieces: [{ file: 'AK12_notcplkerry', move: keep, colors: AK12 }],
    trim: [AK_CUT, 0.2],
    modules: {
      irons: { file: 'AK12_notcplkerry', move: keep, colors: AK12, only: ['rear_sight'] },
      guard: akFront('AK12', AK12, keep, ...GUARDS, 'side_rails'),
      brake: { file: 'AK12_notcplkerry', move: keep, colors: AK12, only: ['QD_muzzle_brake'] },
      hexagon: [...akFront('AK12', AK12, keep), hexagonGuard(HEXAGON, 0)],
      shortBarrel: akFront('AKS74UN', { ...AKSU, wood: POLYMER }, keep, ...GUARDS),
      longBarrel: [
        ...akFront('AK12', AK12, push(-0.4, -0.14)),
        { file: 'RPK16_notcplkerry', move: turned, colors: AK12, only: ['handguard', 'side_rails'] },
        bipodOf(0, 0.03),
      ],
      stock: polymerStock(0, 0.185),
      pdwStock: foldingStock(0),
      steadyStock: clubStock(0, POLYMER),
      drumMagazine: akDrum(0),
      heavyMagazine: { file: 'AK_Magazines_notcplkerry', move: shift(0.1, 0, 0.3), colors: AKM, only: ['mag_AKM_ribbed'] },
      longMagazine: { file: 'AK_Magazines_notcplkerry', move: shift(0.1, 0, 0), colors: AK_MAGAZINE, only: ['mag_RPK_bake'] },
      ownSuppressor: { file: 'AK_Suppressor_notcplkerry', move: shift(0, 0, -0.41), colors: HEXAGON, only: ['full_suppressor'] },
    },
  },
  akm: {
    parts: {
      bolt_carrier: 'slide', bolt: 'slide', magazine: 'magazine',
      ...without('rear_sight', 'muzzle_brake', 'handguard_lower', 'handguard_upper', 'lower_handguard_cover', 'gas_tube', 'cleaning_rod', 'stock'),
      ...without('sear', 'hammer', 'recoil_spring_guide', 'recoil_spring_guide_rear', 'magazine_follower', 'Circle'),
    },
    pieces: [{ file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM }],
    trim: [AK_CUT, 0.2],
    modules: {
      irons: { file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['rear_sight'] },
      guard: akFront('AKM', AKM, shift(0, 0.0175, 0), ...GUARDS),
      hexagon: [...akFront('AKM', AKM, shift(0, 0.0175, 0)), hexagonGuard(DARK_HEXAGON, 0.0175)],
      shortBarrel: akFront('AKS74UN', AKSU, shift(0, 0.0175, 0), ...GUARDS),
      longBarrel: [...akFront('RPK74M', { ...RPK, polymer_furniture: WOOD, polymer_rough: WOOD }, shift(0, 0.0175, 0), ...GUARDS), bipodOf(0.0175)],
      stock: { file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['stock'] },
      pdwStock: foldingStock(0.0175),
      steadyStock: clubStock(0.0175, WOOD),
      drumMagazine: akDrum(0.0175),
      swiftMagazine: { file: 'AK_Magazines_notcplkerry', move: shift(0, 0.0175, -0.3), colors: AK_MAGAZINE, only: ['mag_74_bake'] },
      brake: { file: 'AKM_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['muzzle_brake'] },
      longMagazine: { file: 'AK_Magazines_notcplkerry', move: shift(0, 0.0175, 0), colors: AKM, only: ['mag_RPK_ribbed'] },
      ownSuppressor: { file: 'AK_Suppressor_notcplkerry', move: shift(0, 0.0175, -0.425), colors: HEXAGON, only: ['full_suppressor'] },
    },
  },
  vityaz: {
    parts: {
      bolt: 'slide', mag: 'magazine',
      ...without('rear_sight', 'muzzle_brake', 'handguard_lower', 'handguard_upper', 'barrel', 'folding_stock'),
      ...without('hammer', 'recoil_spring', 'recoil_spring_guide', 'recoil_spring_guide_rear', 'mag_follower', '9mm', '9mm.006'),
    },
    pieces: [{ file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ }],
    modules: {
      irons: { file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ, only: ['rear_sight'] },
      guard: vityazFront(keep, ...GUARDS),
      hexagon: [vityazFront(keep), hexagonGuard(DARK_HEXAGON, 0.0138, -0.0135)],
      longBarrel: [vityazFront(push(-0.27, -0.13), 'handguard_upper'), hexagonGuard(HEXAGON, 0.0138, -0.0135)],
      stock: { file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ, only: ['folding_stock'] },
      steadyStock: polymerStock(0.0138, 0.137),
      drumMagazine: { file: 'Bizon_TastyTony', move: shift(0, 0.002, -0.08), colors: { 'Material.002': GRAPHITE, 'Material.007': POLYMER }, only: ['magazine'] },
      brake: { file: 'Vityaz_notcplkerry', move: shift(0, 0.0138, -0.0135), colors: VITYAZ, only: ['muzzle_brake'] },
      ownSuppressor: { file: 'AK_Suppressor_notcplkerry', move: shift(0, 0.0138, -0.262), colors: HEXAGON, only: ['full_suppressor'] },
    },
  },
  pp2000: cut('PP2000', {}, { irons: 'irons' }, {
    guard: frontOf('PP2000', {}, -0.15),
    longBarrel: frontOf('PP2000', {}, -0.15, push(-0.185, -0.11)),
    stock: backOf('PP2000', {}, 0.135),
    steadyStock: pdwStock(0.018, 0.135),
  }, [-0.15, 0.135]),
  saiga: cut('Saiga12', SAIGA, { irons: 'irons' }, {
    guard: frontOf('Saiga12', SAIGA, -0.3),
    shortBarrel: frontOf('Saiga12', SAIGA, -0.3, push(-0.4, 0.13)),
    longBarrel: frontOf('Saiga12', SAIGA, -0.3, push(-0.4, -0.13)),
    stock: backOf('Saiga12', SAIGA, 0.175),
    pdwStock: foldingStock(0.024, -0.02),
    steadyStock: polymerStock(0.03, 0.17),
    drumMagazine: drumAt([0, 0.015, -0.055], 1.2),
  }, [-0.3, 0.175]),
  svch: cut('SVCh', SVCH, { irons: 'irons', hider: 'hider' }, {
    guard: frontOf('SVCh', SVCH, -0.345),
    shortBarrel: frontOf('SVCh', SVCH, -0.345, push(-0.43, 0.075)),
    longBarrel: frontOf('SVCh', SVCH, -0.345, push(-0.43, -0.15)),
    stock: backOf('SVCh', SVCH, 0.238),
    pdwStock: pdwStock(0.018, 0.238),
    steadyStock: sniperStock(0.014, 0.238, KHAKI),
    heavyMagazine: { file: 'SCAR_PR_notcplkerry', move: shift(0, -0.02, -0.055), colors: { ...SCAR, tan_grip: POLYMER, mag_fde: POLYMER }, only: ['mag_10'] },
  }, [-0.345, 0.238]),
};

/** Отрезает всё вне промежутка [from, to] вдоль ствола. Срез закрывает плоской заглушкой, чтобы коробка не была дырявой. */
const sliced = (triangles: Triangle[], [from, to]: number[], closed = false): Triangle[] => {
  const keepSide = (list: Triangle[], plane: number, side: 1 | -1) => {
    const edge: number[][] = [];
    const inside = (point: number[]) => (point[2] - plane) * side >= 0;
    const left = list.flatMap((triangle): Triangle[] => {
      const corners = [0, 3, 6].map((i) => triangle.points.slice(i, i + 3));
      const polygon = corners.flatMap((point, i) => {
        const next = corners[(i + 1) % 3];
        if (inside(point) === inside(next)) return inside(point) ? [point] : [];
        const share = (plane - point[2]) / (next[2] - point[2]);
        const middle = [0, 1].map((axis) => point[axis] + (next[axis] - point[axis]) * share).concat(plane);
        edge.push(middle);
        return inside(point) ? [point, middle] : [middle];
      });
      return polygon.slice(2).map((point, i) => ({ ...triangle, points: [polygon[0], polygon[i + 1], point].flat() }));
    });
    const hull = closed ? hullOf(edge) : [];
    const cap = hull.slice(2).map((point, i) => ({ ...list[0], color: BLACK, points: (side < 0 ? [hull[0], hull[i + 1], point] : [hull[0], point, hull[i + 1]]).flat() }));
    return [...left, ...cap];
  };
  return keepSide(keepSide(triangles, from, 1), to, -1);
};

/** Выпуклая оболочка точек среза, против часовой стрелки. */
const hullOf = (points: number[][]) => {
  const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (list: number[][]) => list.reduce((chain: number[][], point) => {
    while (chain.length > 1) {
      const [a, b] = chain.slice(-2);
      if ((b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]) > 1e-9) break;
      chain.pop();
    }
    return [...chain, point];
  }, []).slice(0, -1);
  return [...half(sorted), ...half(sorted.reverse())];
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

const allModules = (modules: Record<string, Piece | Piece[]>, joints: Parts, folder: URL) => Object.entries(modules).flatMap(([part, pieces]) => [pieces].flat().flatMap((piece) => {
  const own = trianglesOf({ ...piece, part }, piece.only ? {} : joints, folder);
  if (!own.length) throw new Error(`Пустая деталь ${part} из ${piece.file}`);
  return piece.slice ? sliced(own, piece.slice) : own;
}));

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

const packGun = ({ parts: joints, pieces, trim, modules = {} }: GunSource, folder: URL) => {
  const whole = pieces.flatMap((piece) => trianglesOf(piece, joints, folder));
  const body = trim ? [...sliced(whole.filter(({ part }) => part === 'frame'), trim, true), ...sliced(whole.filter(({ part }) => part === 'slide'), [trim[0], TAIL]), ...whole.filter(({ part }) => part !== 'frame' && part !== 'slide')] : whole;
  const triangles = [...body, ...allModules(modules, joints, folder)];
  const { parts, ...model } = pack(triangles, ['frame', 'slide', 'magazine', ...Object.keys(modules)]);
  const { frame, slide, magazine, ...own } = parts;
  return { ...model, parts: { frame, slide, magazine }, ...(Object.keys(own).length && { modules: own }) };
};

export const packGuns = (folder: URL) =>
  JSON.stringify({
    ...Object.fromEntries(Object.entries(GUNS).map(([name, gun]) => [name, packGun(gun, folder)])),
    modules: pack(allModules(SHARED, {}, folder), Object.keys(SHARED), [ACCENT, SHADE]),
  });
