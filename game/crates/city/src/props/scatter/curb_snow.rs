use shared::city::{Road, TILE_SIZE, hash01};
use shared::js::{max, min, round};
use shared::math::length2;

use super::{StreetSpace, is_walkable_street};
use crate::props::coat::{Coat, SNOW, Vertex};
use crate::props::shapes::Shapes;
use crate::tiles::TileMeshBuilder;

const BANK: Coat = Coat { color: [214.0, 220.0, 230.0], material: SNOW };

/// Плавный случайный шум вдоль улицы.
fn smooth_noise(x: f64, channel: f64) -> f64 {
    let cell = x.floor();
    let t = x - cell;
    let eased = t * t * (3.0 - 2.0 * t);
    hash01(cell, channel) * (1.0 - eased) + hash01(cell + 1.0, channel) * eased
}

/// Место среза вала у бордюра.
#[derive(Clone, Copy)]
struct Section {
    at: [f64; 2],
    direction: [f64; 2],
    normal: [f64; 2],
    /// Путь от начала улицы.
    run: f64,
}

/// Вал вдоль одной стороны одной улицы.
struct SnowBank<'a> {
    mesh: &'a mut TileMeshBuilder,
    origin: [f64; 2],
    side: f64,
    previous: Option<([u32; 5], Section)>,
    /// Начать со скошенного края.
    needs_taper: bool,
}

/// Точка среза: поперёк, высота, наклон нормали наружу и вверх.
type Profile = [[f64; 4]; 5];

const TAPER: Profile =
    [[-0.2, 0.01, -0.6, 0.9], [-0.07, 0.05, -0.3, 0.9], [0.08, 0.17, 0.0, 0.9], [0.22, 0.17, 0.3, 0.9], [0.36, 0.155, 0.6, 0.9]];

impl SnowBank<'_> {
    fn ring(&mut self, section: &Section, shift: f64, profile: Profile) -> [u32; 5] {
        let Section { at: [x, y], direction: [dx, dy], normal: [nx, ny], run } = *section;
        profile.map(|[across, z, tilt, up]| {
            let at = [x + nx * across + dx * shift - self.origin[0], y + ny * across + dy * shift - self.origin[1]];
            self.mesh.put(Vertex::new(at, z, [nx * tilt, up, -ny * tilt], BANK).with_uv(run % 900.0, across))
        })
    }

    fn connect(&mut self, a: [u32; 5], b: [u32; 5]) {
        for i in 0..4 {
            let (from, to) = if self.side > 0.0 { (a, b) } else { (b, a) };
            self.mesh.quad([from[i], to[i], to[i + 1], from[i + 1]]);
        }
    }

    fn add(&mut self, section: Section, profile: Profile) {
        let ring = self.ring(&section, 0.0, profile);
        let previous = match self.previous {
            Some((ring, _)) => Some(ring),
            None => self.needs_taper.then(|| self.ring(&section, -1.1, TAPER)),
        };
        if let Some(previous) = previous {
            self.connect(previous, ring);
        }
        self.previous = Some((ring, section));
    }

    fn stop(&mut self, is_tapered: bool) {
        if let Some((ring, section)) = self.previous.take()
            && is_tapered
        {
            let end = self.ring(&section, 1.1, TAPER);
            self.connect(ring, end);
        }
        self.needs_taper = is_tapered;
    }
}

/// Форма вала в `run` метрах от начала улицы.
fn bank_profile(road: f64, side: f64, run: f64) -> Profile {
    let noise = smooth_noise(run / 11.0, road * 2.0 + if side > 0.0 { 1.0 } else { 0.0 });
    let bulk = max(0.0, noise - 0.22) * 1.5;
    let height = 0.05 + bulk * (0.3 + 0.62 * smooth_noise(run / 2.3, road + 77.0) + 0.22 * hash01(round(run * 3.0), road));
    let width = 0.3 + 0.75 * min(1.0, bulk * 1.4);
    let wobble = smooth_noise(run / 1.7, road + 31.0) * 0.5 - 0.1;
    [
        [-0.35 - width * 0.55 - wobble, 0.015, -0.7, 0.7],
        [-0.1 - width * 0.12, height * 0.78, -0.55, 0.85],
        [0.12 + wobble * 0.5, height + 0.12, 0.0, 1.0],
        [0.35 + width * 0.4, 0.15 + height * 0.45, 0.6, 0.8],
        [0.5 + width, 0.155, 0.4, 0.9],
    ]
}

/// Наметает снежные валы вдоль бордюров.
pub fn build_curb_snow<'a>(mesh: &mut TileMeshBuilder, roads: impl Iterator<Item = &'a Road>, origin: [f64; 2], space: &impl StreetSpace) {
    for road in roads.filter(|road| is_walkable_street(road, 5.0)) {
        for side in [1.0, -1.0] {
            let mut bank = SnowBank { mesh, origin, side, previous: None, needs_taper: true };
            sweep_side(&mut bank, road, space);
            bank.stop(true);
        }
    }
}

fn sweep_side(bank: &mut SnowBank<'_>, road: &Road, space: &impl StreetSpace) {
    let [left, bottom] = bank.origin;
    let half_road = road.width / 2.0;
    let mut passed = 0.0;
    for edge in 1..road.point_count() {
        let [x, y] = road.point(edge - 1);
        let (edge_x, edge_y) = (road.point(edge)[0] - x, road.point(edge)[1] - y);
        let length = length2(edge_x, edge_y);
        if length < 0.1 {
            continue;
        }
        let direction = [edge_x / length, edge_y / length];
        let normal = [-direction[1] * bank.side, direction[0] * bank.side];
        let steps = max(1.0, round(length / 1.5));
        for k in u32::from(bank.previous.is_some())..=steps as u32 {
            let along = length * f64::from(k) / steps;
            let axis = [x + direction[0] * along, y + direction[1] * along];
            let at = [axis[0] + normal[0] * half_road, axis[1] + normal[1] * half_road];
            let run = passed + along;
            let is_far = at[0] < left - 2.0 || at[0] > left + TILE_SIZE + 2.0 || at[1] < bottom - 2.0 || at[1] > bottom + TILE_SIZE + 2.0;
            if is_far {
                bank.stop(false);
                continue;
            }
            let outward = |reach: f64| [at[0] + normal[0] * reach, at[1] + normal[1] * reach];
            if space.is_near_road(outward(1.3), 0.0)
                || space.is_near_road(outward(0.35), 0.0)
                || space.breaks_snow_bank(outward(0.8))
                || space.is_near_crossing(at)
            {
                bank.stop(true);
                continue;
            }
            bank.add(Section { at, direction, normal, run }, bank_profile(road.index as f64, bank.side, run));
        }
        passed += length;
    }
}
