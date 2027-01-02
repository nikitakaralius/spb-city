//! Кусты, живая изгородь, плющ и цветы в вазонах из листовых карточек.

use shared::js;
use shared::math::Vec3;

use super::foliage::{CARD_CORNERS, Growth, Leaf, PlantMesh};

/// Растение, которое не дерево. Номер вида идёт после пород деревьев и уходит в шейдер.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlantKind {
    Hedge = 6,
    Ivy = 7,
    FlowerMound = 8,
    Vase = 9,
}

impl PlantKind {
    pub const ALL: [Self; 4] = [Self::Hedge, Self::Ivy, Self::FlowerMound, Self::Vase];

    pub fn code(self) -> usize {
        self as usize
    }

    pub fn build(self) -> PlantMesh {
        let mut bush = Bush { mesh: PlantMesh::default(), growth: Growth::new(31 + self.code() as u64 * 61) };
        match self {
            Self::Hedge => bush.grow_hedge(),
            Self::Ivy => bush.grow_ivy(),
            Self::FlowerMound => bush.grow_mound(),
            Self::Vase => bush.grow_vase(),
        }
        bush.mesh
    }
}

struct Bush {
    mesh: PlantMesh,
    growth: Growth,
}

struct Card {
    center: Vec3,
    right: Vec3,
    up: Vec3,
    size: [f64; 2],
    normal: Vec3,
    seed: f64,
    sway: f64,
    shade: f64,
}

/// Чем дальше от середины, тем больше номер цвета: у края, в кольце, внутри.
fn ring_seed(radius: f64, edges: [f64; 2]) -> f64 {
    if radius > edges[0] {
        0.1
    } else if radius > edges[1] {
        0.2
    } else {
        0.3
    }
}

impl Bush {
    fn add_card(&mut self, Card { center, right, up, size: [width, height], normal, seed, sway, shade }: Card) {
        let corners = CARD_CORNERS.map(|[u, v]| {
            let reach = |across: f64, along: f64| across * u * width / 2.0 + along * v * height / 2.0;
            self.mesh.add(Leaf {
                place: center,
                normal,
                color: [u * 0.5 + 0.5, v * 0.5 + 0.5, shade, seed],
                offset: [reach(right.x, up.x), reach(right.y, up.y), reach(right.z, up.z), sway],
            })
        });
        self.mesh.add_quad(corners, false);
    }

    fn grow_hedge(&mut self) {
        const TOP: f64 = 0.93;
        let faces = [
            ([[-0.62, 0.0, 0.27], [0.62, 0.0, 0.27], [0.62, TOP, 0.27], [-0.62, TOP, 0.27]], Vec3::Z),
            ([[0.62, 0.0, -0.27], [-0.62, 0.0, -0.27], [-0.62, TOP, -0.27], [0.62, TOP, -0.27]], Vec3::new(0.0, 0.0, -1.0)),
            ([[-0.62, TOP, 0.27], [0.62, TOP, 0.27], [0.62, TOP, -0.27], [-0.62, TOP, -0.27]], Vec3::Y),
            ([[0.62, 0.0, 0.27], [0.62, 0.0, -0.27], [0.62, TOP, -0.27], [0.62, TOP, 0.27]], Vec3::X),
            ([[-0.62, 0.0, -0.27], [-0.62, 0.0, 0.27], [-0.62, TOP, 0.27], [-0.62, TOP, -0.27]], Vec3::new(-1.0, 0.0, 0.0)),
        ];
        for (corners, normal) in faces {
            let corners = corners.map(|[x, y, z]: [f64; 3]| {
                let color = [x * 2.0, y * 2.0, 0.35 + 0.5 * y, 0.0];
                self.mesh.add(Leaf { place: Vec3::new(x, y, z), normal, color, offset: [0.0; 4] })
            });
            self.mesh.add_quad(corners, false);
        }
        for card in 0..46 {
            let is_top = card < 22;
            let side = if card % 2 == 1 { 1.0 } else { -1.0 };
            let x = (f64::from((card >> 1) % 11) + self.growth.unit()) / 11.0 * 1.24 - 0.62;
            let y = if is_top { 0.9 + self.growth.unit() * 0.07 } else { 0.1 + 0.8 * self.growth.unit() };
            let [lift, lean, slope] = if is_top { [1.0, 0.6, 0.35] } else { [0.25, 1.0, 0.3] };
            let normal = Vec3::new(self.growth.wobble() * 0.5, lift, side * lean).normalized();
            let up = Vec3::new(self.growth.wobble() * 1.2, 1.0, side * slope).normalized();
            let size = 0.17 + 0.13 * self.growth.unit();
            let z = side * if is_top { 0.06 + 0.2 * self.growth.unit() } else { 0.27 };
            let seed = 0.05 + 0.32 * self.growth.unit();
            self.add_card(Card {
                center: Vec3::new(x, y, z),
                right: up.cross(normal).normalized(),
                up,
                size: [size * 1.25, size],
                normal,
                seed,
                sway: 0.12,
                shade: 0.6 + 0.4 * y,
            });
        }
    }

    fn grow_ivy(&mut self) {
        for card in 0..54 {
            let share = (f64::from(card) + self.growth.unit()) / 54.0;
            let y = 7.2 * js::pow(share, 1.25);
            let half_width = 2.3 * (1.0 - 0.55 * share) * (0.7 + 0.3 * js::sin(share * 9.0));
            let size = 1.25 - 0.35 * share;
            let normal = Vec3::new(self.growth.wobble() * 0.5, 0.35, 1.0).normalized();
            let up = Vec3::new(self.growth.wobble() * 0.8, 1.0, 0.06).normalized();
            let right = Vec3::new(1.0, 0.0, self.growth.wobble() * 0.3);
            let x = self.growth.wobble() * 2.0 * half_width;
            let center = Vec3::new(x, y + 0.3, 0.09 + self.growth.unit() * 0.13);
            let seed = 0.05 + 0.33 * self.growth.unit();
            let shade = 0.6 + 0.4 * self.growth.unit();
            self.add_card(Card { center, right, up, size: [size; 2], normal, seed, sway: 0.18, shade });
        }
    }

    fn grow_vase(&mut self) {
        for flower in 0..30 {
            let spread = ((f64::from(flower) + 0.5) / 30.0).sqrt();
            let turn = f64::from(flower) * 2.4;
            let (sin, cos) = (js::sin(turn), js::cos(turn));
            let height = 0.26 + 0.08 * self.growth.unit();
            let yaw = self.growth.unit() * 6.28;
            let tilt = 0.55 * spread;
            let x = cos * tilt + self.growth.wobble() * 0.3;
            let up = Vec3::new(x, 1.0, sin * tilt + self.growth.wobble() * 0.3).normalized();
            self.add_card(Card {
                center: Vec3::new(cos * 0.5 * spread, 0.02 + 0.3 * (1.0 - spread * spread), sin * 0.5 * spread),
                right: Vec3::new(js::cos(yaw), 0.0, js::sin(yaw)),
                up,
                size: [0.36, height],
                normal: Vec3::new(cos * spread, 0.9, sin * spread).normalized(),
                seed: ring_seed(spread, [0.72, 0.42]),
                sway: 0.3,
                shade: 0.95,
            });
        }
    }

    /// Клумба холмиком.
    fn grow_mound(&mut self) {
        const RIM: u32 = 13;
        let point = |angle: f64, share: f64| {
            Vec3::new(js::cos(angle) * 2.5 * share, 0.02 + 0.1 * (1.0 - share * share), js::sin(angle) * 1.25 * share)
        };
        let apex = self.mesh.add(Leaf { place: point(0.0, 0.0), normal: Vec3::Y, color: [0.0, 0.0, 0.5, 0.0], offset: [0.0; 4] });
        let rim: Vec<_> = (0..RIM)
            .map(|segment| {
                let angle = f64::from(segment) / f64::from(RIM) * 6.2832;
                self.mesh.add(Leaf {
                    place: point(angle, 1.0),
                    normal: Vec3::new(js::cos(angle) * 0.3, 1.0, js::sin(angle) * 0.3),
                    color: [f64::from(segment) * 0.3, 0.6, 0.5, 0.0],
                    offset: [0.0; 4],
                })
            })
            .collect();
        for segment in 0..rim.len() {
            self.mesh.indices.extend([apex, rim[(segment + 1) % rim.len()], rim[segment]]);
        }
        for card in 0..64 {
            let radius = ((f64::from(card) + 0.5) / 64.0).sqrt() * 0.9;
            let mut center = point(f64::from(card) * 2.4, radius);
            let height = 0.32 + 0.14 * (1.0 - radius) + self.growth.unit() * 0.08;
            let yaw = self.growth.unit() * 6.28;
            center.y += height * 0.46;
            let x = self.growth.wobble() * 0.2;
            let up = Vec3::new(x, 1.0, self.growth.wobble() * 0.2);
            let x = self.growth.wobble() * 0.4;
            let normal = Vec3::new(x, 1.0, self.growth.wobble() * 0.4).normalized();
            self.add_card(Card {
                center,
                right: Vec3::new(js::cos(yaw), 0.0, js::sin(yaw)),
                up,
                size: [0.52, height],
                normal,
                seed: ring_seed(radius, [0.68, 0.4]),
                sway: 0.45,
                shade: 0.95,
            });
        }
    }
}
