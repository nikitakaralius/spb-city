//! Деревья: четыре лиственные породы, ель и большой куст.

use shared::js;
use shared::math::{Vec3, lerp};

use super::foliage::{CARD_CORNERS, Growth, Leaf, PlantMesh, crown_sphere};

/// Сколько пород деревьев, вместе с елью и кустом.
pub const TREE_SPECIES: usize = 6;
/// Плакучая: листья висят.
const WEEPING: usize = 2;
const NARROW: usize = 3;
const SPRUCE: usize = 4;
const SHRUB: usize = 5;
/// Ствол толще ветки и у корней расходится.
const TRUNK_SIDES: u32 = 11;
/// Карточки с числом до этого остаются издали.
const LITE_SEED: f64 = 0.38;

struct Broadleaf {
    height: f64,
    lowest_branch: f64,
    branch_count: u32,
    branch_length: f64,
    /// Наклон нижних и верхних веток.
    elevation: [f64; 2],
    twig_count: u32,
    card_size: f64,
    radius: f64,
    /// Длина ветки по высоте: множитель, сдвиг и степень.
    length_profile: [f64; 3],
    droop: f64,
    /// Середина кроны по высоте, радиус и половина высоты.
    crown: [f64; 3],
}

const BROADLEAF: [Broadleaf; 4] = [
    Broadleaf {
        height: 9.1,
        lowest_branch: 2.3,
        branch_count: 13,
        branch_length: 3.5,
        elevation: [0.25, 1.15],
        twig_count: 5,
        card_size: 1.9,
        radius: 0.17,
        length_profile: [0.78, 0.17, 0.7],
        droop: 0.1,
        crown: [6.1, 3.7, 4.1],
    },
    Broadleaf {
        height: 8.6,
        lowest_branch: 2.6,
        branch_count: 11,
        branch_length: 4.2,
        elevation: [0.35, 1.2],
        twig_count: 6,
        card_size: 2.0,
        radius: 0.18,
        length_profile: [0.7, 0.22, 0.6],
        droop: -0.05,
        crown: [6.2, 4.3, 3.9],
    },
    Broadleaf {
        height: 9.7,
        lowest_branch: 2.2,
        branch_count: 15,
        branch_length: 2.7,
        elevation: [0.6, 1.25],
        twig_count: 4,
        card_size: 1.8,
        radius: 0.12,
        length_profile: [0.72, 0.2, 1.0],
        droop: 0.75,
        crown: [6.0, 2.9, 4.4],
    },
    Broadleaf {
        height: 9.8,
        lowest_branch: 1.1,
        branch_count: 19,
        branch_length: 2.3,
        elevation: [1.15, 1.35],
        twig_count: 3,
        card_size: 1.55,
        radius: 0.16,
        length_profile: [0.75, 0.2, 0.5],
        droop: -0.2,
        crown: [5.5, 1.9, 4.8],
    },
];

impl Broadleaf {
    fn length_at(&self, share: f64) -> f64 {
        let [stretch, shift, power] = self.length_profile;
        js::pow(js::sin(3.14 * (share * stretch + shift)), power)
    }
}

/// Ствол или ветка: точки от основания к концу.
#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub points: Vec<Vec3>,
    pub radius: f64,
}

/// Готовая порода.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeModel {
    pub mesh: PlantMesh,
    /// Высота середины и радиус шара вокруг дерева.
    pub sphere: [f64; 2],
    /// Ствол и ветки, на них вешают гирлянды.
    pub branches: Vec<Branch>,
}

/// Ломаная из точек, по которой можно встать в любую долю пути.
fn point_along(points: &[Vec3], step: f64) -> Vec3 {
    let index = step as usize;
    points[index].lerp(points[index + 1], step - index as f64)
}

struct Tree {
    species: usize,
    growth: Growth,
    crown: [f64; 3],
    card_count: u32,
    mesh: PlantMesh,
    places: Vec<Vec3>,
    offsets: Vec<[f64; 4]>,
    branches: Vec<Branch>,
}

struct Tube<'a> {
    points: &'a [Vec3],
    radii: &'a [f64],
    sides: u32,
    sway: f64,
    is_in_lite: bool,
}

struct Card {
    base: Vec3,
    direction: Vec3,
    width: f64,
    length: f64,
    facing: Vec3,
    /// Число листа; без него берётся следующее по порядку.
    seed: Option<f64>,
}

impl Tree {
    fn add(&mut self, leaf: Leaf) -> u32 {
        self.places.push(leaf.place);
        self.offsets.push(leaf.offset);
        self.mesh.add(leaf)
    }

    fn add_tube(&mut self, Tube { points, radii, sides, sway, is_in_lite }: Tube) {
        let mut previous: Option<Vec<u32>> = None;
        let mut run = 0.0;
        for (i, &point) in points.iter().enumerate() {
            let next = points.get(i + 1).copied().unwrap_or(point);
            let before = if i > 0 { points[i - 1] } else { point };
            let tangent = (next - before).normalized();
            let binormal = tangent.cross(Vec3::new(tangent.y, -tangent.x, 0.3).normalized()).normalized();
            let side = binormal.cross(tangent);
            if i > 0 {
                run += point.distance(before);
            }
            let radius = radii[i];
            let mut ring = Vec::with_capacity(sides as usize + 1);
            for corner in 0..=sides {
                let around = f64::from(corner) / f64::from(sides);
                let angle = around * 6.2832;
                let outward = side * js::cos(angle) + binormal * js::sin(angle);
                let is_root = sides == TRUNK_SIDES && i < 2;
                let flare = if is_root { 1.0 + if i > 0 { 0.1 } else { 0.3 } * js::cos(angle * 4.0 + self.species as f64) } else { 1.0 };
                let bark = if is_in_lite && sway < 0.3 { 1.0 } else { 0.5 };
                ring.push(self.add(Leaf {
                    place: point + outward * (radius * flare),
                    normal: outward,
                    color: [around * js::max(1.0, js::round(radius * 12.0)), run, bark, 0.0],
                    offset: [0.0, 0.0, 0.0, sway * (i as f64 / (points.len() - 1) as f64)],
                }));
            }
            if let Some(previous) = previous {
                for s in 0..sides as usize {
                    self.mesh.add_quad([previous[s], previous[s + 1], ring[s + 1], ring[s]], is_in_lite);
                }
            }
            previous = Some(ring);
        }
    }

    fn add_card(&mut self, Card { base, direction, width, length, facing, seed }: Card) {
        let [crown_y, crown_radius, crown_half_height] = self.crown;
        let direction = direction.normalized();
        let side = direction.cross(facing.normalized() + self.growth.vector() * 2.6).normalized();
        let center = base + direction * (length * 0.45);
        let in_crown = Vec3::new(center.x / crown_radius, (center.y - crown_y) / crown_half_height, center.z / crown_radius);
        let depth = in_crown.length();
        let mut normal = in_crown.normalized() + self.growth.vector() * 0.35;
        if self.species == SPRUCE {
            normal = Vec3::new(center.x, 1.4, center.z).normalized();
        }
        let normal = normal.normalized();
        let exposure = js::min(1.0, js::max(0.12, (depth - 0.25) * 1.15 + in_crown.y * 0.18));
        let seed = seed.unwrap_or_else(|| {
            let order = f64::from(self.card_count);
            self.card_count += 1;
            0.06 + 0.94 * ((order * 0.618) % 1.0)
        });
        let corners = CARD_CORNERS.map(|[u, v]| {
            let reach = |across: f64, along: f64| across * u * width / 2.0 + along * v * length / 2.0;
            self.add(Leaf {
                place: center,
                normal,
                color: [u * 0.5 + 0.5, v * 0.5 + 0.5, exposure, seed],
                offset: [reach(side.x, direction.x), reach(side.y, direction.y), reach(side.z, direction.z), 1.0],
            })
        });
        self.mesh.add_quad(corners, seed <= LITE_SEED);
    }

    /// Пучок листвы на ветке.
    fn add_cluster(&mut self, spec: &Broadleaf, at: Vec3, direction: Vec3, scale: f64) {
        let mut hanging = direction + self.growth.vector() * 0.9;
        hanging.y += if self.species == WEEPING { -spec.droop * (0.7 + self.growth.unit()) } else { 0.15 };
        self.add_card(Card {
            base: at,
            direction: hanging,
            width: spec.card_size * scale * if self.species == NARROW { 0.8 } else { 1.0 },
            length: spec.card_size * scale,
            facing: Vec3::new(at.x, (at.y - self.crown[0]) * 0.7, at.z),
            seed: None,
        });
    }

    fn grow_broadleaf(&mut self, spec: &Broadleaf) {
        let mut trunk = Vec::with_capacity(8);
        for level in 0..=7 {
            let share = f64::from(level) / 7.0;
            let x = self.growth.wobble() * 0.35 * share;
            trunk.push(Vec3::new(x, spec.height * share, self.growth.wobble() * 0.35 * share));
        }
        let trunk_at = |height: f64| point_along(&trunk, js::min(6.999, height / spec.height * 7.0));
        self.branches.push(Branch { points: trunk.clone(), radius: spec.radius });
        let mut points = vec![trunk[0], trunk_at(0.3), trunk_at(0.8)];
        points.extend(&trunk[1..]);
        let radius_at = |(i, point): (usize, &Vec3)| match i {
            0 => spec.radius * 1.55,
            _ => {
                let swell = if i == 1 { spec.radius * 0.16 } else { 0.0 };
                spec.radius * (1.06 - js::pow(point.y / spec.height, 1.2) * 0.94) + swell
            }
        };
        let radii: Vec<_> = points.iter().enumerate().map(radius_at).collect();
        self.add_tube(Tube { points: &points, radii: &radii, sides: TRUNK_SIDES, sway: 0.25, is_in_lite: true });
        for branch in 0..spec.branch_count {
            self.grow_branch(spec, branch, &trunk_at);
        }
        for card in 0..5 {
            let base = trunk_at(spec.height * (0.86 + f64::from(card) * 0.03));
            let x = self.growth.wobble() * 1.4;
            let direction = Vec3::new(x, 1.0, self.growth.wobble() * 1.4);
            let x = self.growth.wobble();
            let facing = Vec3::new(x, 0.5, self.growth.wobble());
            self.add_card(Card { base, direction, width: spec.card_size, length: spec.card_size, facing, seed: None });
        }
    }

    fn grow_branch(&mut self, spec: &Broadleaf, branch: u32, trunk_at: &impl Fn(f64) -> Vec3) {
        let share = (f64::from(branch) + 0.4) / f64::from(spec.branch_count);
        let azimuth = f64::from(branch) * 2.4 + self.growth.unit() * 0.7;
        let length = spec.branch_length * spec.length_at(share) * (0.8 + self.growth.unit() * 0.4);
        let elevation = lerp(spec.elevation[0], spec.elevation[1], share) + self.growth.wobble() * 0.25;
        let base = trunk_at(lerp(spec.lowest_branch, spec.height * 0.97, js::pow(share, 0.92)));
        let flat = js::cos(elevation);
        let direction = Vec3::new(js::cos(azimuth) * flat, js::sin(elevation), js::sin(azimuth) * flat);
        let bend = if self.species < 2 { 0.16 } else { 0.05 };
        let points: [Vec3; 4] = std::array::from_fn(|step| {
            let t = step as f64 / 3.0;
            let x = self.growth.wobble() * 0.25 * t;
            let y = bend * length * t * t - spec.droop * 0.35 * t * t * t * length;
            base + direction * (length * t) + Vec3::new(x, y, self.growth.wobble() * 0.25 * t)
        });
        let radius = spec.radius * (0.44 - 0.24 * share);
        let radii = [radius, radius * 0.7, radius * 0.45, radius * 0.18];
        self.add_tube(Tube { points: &points, radii: &radii, sides: 5, sway: 0.5, is_in_lite: true });
        self.branches.push(Branch { points: points.to_vec(), radius });
        let branch_at = |along: f64| point_along(&points, js::min(2.999, along * 3.0));
        for twig in 0..spec.twig_count {
            let t = 0.28 + 0.68 * (f64::from(twig) + self.growth.unit() * 0.6) / f64::from(spec.twig_count);
            let start = branch_at(t);
            let turn = if twig % 2 == 1 { 1.0 } else { -1.0 } * (0.6 + self.growth.unit() * 0.5);
            let (sin, cos) = (js::sin(turn), js::cos(turn));
            let twig_direction = Vec3::new(
                direction.x * cos - direction.z * sin,
                direction.y + (self.growth.unit() - 0.35) * 0.6,
                direction.x * sin + direction.z * cos,
            )
            .normalized();
            let twig_length = length * (0.3 + 0.22 * self.growth.unit()) * (1.15 - t * 0.5) + 0.35;
            let middle = start + twig_direction * (twig_length * 0.55);
            let mut tip = start + twig_direction * twig_length;
            tip.y -= spec.droop * 0.25 * twig_length;
            let radii = [radius * 0.34, radius * 0.22, radius * 0.1];
            self.add_tube(Tube { points: &[start, middle, tip], radii: &radii, sides: 3, sway: 0.8, is_in_lite: false });
            self.add_cluster(spec, tip, twig_direction, 1.0);
            self.add_cluster(spec, middle, twig_direction, 0.95);
            self.add_cluster(spec, middle.lerp(start, 0.5), twig_direction, 0.85);
        }
        self.add_cluster(spec, points[3], direction, 1.05);
        self.add_cluster(spec, branch_at(0.8), direction, 1.0);
    }

    fn grow_spruce(&mut self) {
        const WHORLS: u32 = 17;
        let trunk = [Vec3::ZERO, Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.05, 7.0, 0.0), Vec3::new(0.0, 9.9, 0.0)];
        self.add_tube(Tube { points: &trunk, radii: &[0.24, 0.17, 0.08, 0.02], sides: 6, sway: 0.2, is_in_lite: true });
        for whorl in 0..WHORLS {
            let share = f64::from(whorl) / f64::from(WHORLS);
            let height = 1.1 + 8.6 * js::pow(share, 0.95);
            let is_low = whorl < 11;
            let bough_count = if is_low { 7 } else { 5 };
            let reach = 3.0 * js::pow(1.0 - height / 10.4, 0.85) + 0.25;
            for bough in 0..bough_count {
                let azimuth = (f64::from(bough) + self.growth.unit() * 0.6) / f64::from(bough_count) * 6.283 + f64::from(whorl) * 1.1;
                let slope = -0.42 + 0.5 * share + self.growth.wobble() * 0.14;
                let base = Vec3::new(0.0, height + self.growth.wobble() * 0.3, 0.0);
                let length = reach * (0.85 + self.growth.unit() * 0.3);
                let facing = Vec3::Y + self.growth.vector() * 0.2;
                let seed = if is_low && bough > 4 { 0.5 + self.growth.unit() * 0.4 } else { 0.08 + self.growth.unit() * 0.28 };
                self.add_card(Card {
                    base,
                    direction: Vec3::new(js::cos(azimuth), slope, js::sin(azimuth)),
                    width: length * 0.95,
                    length: length * 1.12,
                    facing,
                    seed: Some(seed),
                });
            }
        }
        for facing in [Vec3::X, Vec3::Z] {
            self.add_card(Card { base: Vec3::new(0.0, 8.9, 0.0), direction: Vec3::Y, width: 0.7, length: 1.3, facing, seed: Some(0.1) });
        }
    }

    fn grow_shrub(&mut self) {
        for stem in 0..7 {
            let azimuth = f64::from(stem) * 0.9 + self.growth.unit() * 0.4;
            let lean = 0.6 + self.growth.unit() * 0.5;
            let (sin, cos) = (js::sin(azimuth), js::cos(azimuth));
            let direction = Vec3::new(cos * lean * 0.75, 1.0, sin * lean * 0.75).normalized();
            let points = [0.0, 0.4, 1.0].map(|share| Vec3::new(cos * 0.35, 0.0, sin * 0.35) + direction * (share * 6.4));
            self.add_tube(Tube { points: &points, radii: &[0.2, 0.14, 0.05], sides: 4, sway: 0.6, is_in_lite: true });
            for leaf in 0..11 {
                let base = points[0].lerp(points[2], 0.18 + 0.82 * f64::from(leaf) / 10.0);
                let mut leaf_direction = direction + self.growth.vector() * 2.2;
                leaf_direction.y = leaf_direction.y.abs() * 0.7;
                let x = base.x + self.growth.vector().x * 3.0;
                let facing = Vec3::new(x, (base.y - self.crown[0]) * 0.5, base.z + self.growth.vector().z * 3.0);
                self.add_card(Card { base, direction: leaf_direction, width: 4.0, length: 4.0, facing, seed: None });
            }
        }
    }

    /// Пух и семена в кроне.
    fn add_specks(&mut self, count: u32) {
        let [crown_y, crown_radius, crown_half_height] = self.crown;
        for _ in 0..count {
            let angle = self.growth.unit() * 6.28;
            let radius = self.growth.unit().sqrt() * crown_radius * 0.95;
            let place = Vec3::new(js::cos(angle) * radius, crown_y + self.growth.wobble() * crown_half_height, js::sin(angle) * radius);
            let size = 0.055 + self.growth.unit() * 0.03;
            let code = 2.0 + self.growth.unit() * 0.3;
            let corners = CARD_CORNERS.map(|[u, v]| {
                self.add(Leaf {
                    place,
                    normal: Vec3::Y,
                    color: [u * 0.5 + 0.5, v * 0.5 + 0.5, 1.0, code],
                    offset: [u * size, v * size * 1.2, 0.0, 0.0],
                })
            });
            self.mesh.add_quad(corners, false);
        }
    }

    /// Опавшие листья под деревом.
    fn add_litter(&mut self) {
        for litter in 0..17 {
            let angle = f64::from(litter) * 2.4 + self.growth.unit();
            let distance = self.crown[1] * (0.12 + 1.05 * (f64::from(litter) / 17.0).sqrt());
            let place = Vec3::new(js::cos(angle) * distance, 0.0, js::sin(angle) * distance);
            let turn = self.growth.unit() * 6.28;
            let size = 0.85 + self.growth.unit() * 0.4;
            let (cos, sin) = (js::cos(turn) * size, js::sin(turn) * size);
            let corners = CARD_CORNERS.map(|[u, v]| {
                self.add(Leaf {
                    place,
                    normal: Vec3::Y,
                    color: [u * 0.5 + 0.5, v * 0.5 + 0.5, 1.0, 2.6],
                    offset: [u * cos - v * sin, 0.0, u * sin + v * cos, 0.0],
                })
            });
            self.mesh.add_quad(corners, true);
        }
    }
}

/// Строит породу от 0 до 5: ствол, ветки и крону.
pub fn build_tree(species: usize) -> TreeModel {
    let spec = BROADLEAF.get(species);
    let crown = spec.map_or(if species == SPRUCE { [4.0, 2.6, 6.0] } else { [4.5, 5.0, 5.5] }, |spec| spec.crown);
    let mut tree = Tree {
        species,
        growth: Growth::new(11 + species as u64 * 97),
        crown,
        card_count: 0,
        mesh: PlantMesh::default(),
        places: vec![],
        offsets: vec![],
        branches: vec![],
    };
    match spec {
        Some(spec) => tree.grow_broadleaf(spec),
        None if species == SPRUCE => tree.grow_spruce(),
        None => tree.grow_shrub(),
    }
    if species != SPRUCE {
        tree.add_specks(if species == SHRUB { 2 } else { 16 });
    }
    if species < SPRUCE {
        tree.add_litter();
    }
    let sphere = crown_sphere(&tree.mesh, &tree.offsets, &tree.places);
    TreeModel { mesh: tree.mesh, sphere, branches: tree.branches }
}

/// Какой породы дерево: `height` из посадок плитки, `seed` его случайное число, место на карте.
pub fn pick_tree_species(height: f64, seed: f64, [x, y]: [f64; 2]) -> usize {
    if height < 3.0 {
        return SHRUB;
    }
    if (seed * 13.7) % 1.0 >= 0.8 {
        return WEEPING;
    }
    let roll = (seed * 91.7) % 1.0;
    let limits = if x * x + y * y < 17_600_000.0 { [0.62, 0.9, 0.96] } else { [0.36, 0.6, 0.88] };
    match limits.into_iter().position(|limit| roll < limit) {
        Some(0) => 0,
        Some(1) => 1,
        Some(_) => NARROW,
        None => SPRUCE,
    }
}
