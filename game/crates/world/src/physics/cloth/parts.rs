//! Из чего собрана ткань: полотна, верёвки с шестами и зонты. У каждой части своё место в общей сетке.

use std::ops::Range;

use super::art::SheetArt;
use crate::physics::loose::TileKey;

/// Часть общей сетки.
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub first_vertex: usize,
    pub indices: Range<usize>,
    pub is_shown: bool,
    /// Есть и на слабых устройствах.
    pub is_lite: bool,
}

/// Как держится точка полотна.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pin {
    #[default]
    Free,
    Fixed,
    /// Подтянута к месту, но ветер её двигает.
    Pulled,
}

/// Полотно из точек, связанных нитями.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub(super) part: Part,
    pub(super) columns: usize,
    pub(super) rows: usize,
    /// Точки по рядам, место в сцене.
    pub points: Vec<[f32; 3]>,
    pub(super) previous: Vec<[f32; 3]>,
    pub(super) rest: Vec<[f32; 3]>,
    pub(super) pins: Vec<Pin>,
    pub(super) column_spacing: f64,
    pub(super) row_spacing: f64,
}

impl Sheet {
    pub fn is_shown(&self) -> bool {
        self.part.is_shown
    }
}

/// Верёвка или шест: ломаная с четырёхгранным сечением.
#[derive(Clone, Debug)]
pub(super) struct Rod {
    pub part: Part,
}

/// Куда повешено.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mount {
    /// Середина верёвки и её направление.
    Laundry { at: [f64; 2], heading: f64 },
    /// Растяжка между двумя стенами.
    Banner { from: [f64; 2], to: [f64; 2], height: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hanging {
    Laundry,
    Banner,
}

/// Место на плитке, которое заняла ткань.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TakenSpot {
    pub tile: TileKey,
    pub index: usize,
    pub at: [f64; 2],
}

/// Бельевая верёвка или растяжка со своими полотнами.
#[derive(Clone, Debug)]
pub struct Installation {
    pub(super) kind: Hanging,
    pub(super) is_lite: bool,
    pub sheets: Vec<Sheet>,
    pub(super) rods: Vec<Rod>,
    pub(super) spot: Option<TakenSpot>,
    /// Остаётся от прошлого места, когда ткань сняли.
    pub mount: Option<Mount>,
    pub(super) banner: SheetArt,
    /// Растяжка повёрнута к игроку изнанкой; None: ещё не решено.
    pub(super) is_mirrored: Option<bool>,
    pub(super) skips_frame: bool,
    pub(super) was_simulated: bool,
}

impl Installation {
    /// Висит ли она сейчас где-нибудь.
    pub fn is_hung(&self) -> bool {
        self.spot.is_some()
    }
}

/// Купол зонта над столиком.
#[derive(Clone, Debug)]
pub struct Umbrella {
    pub(super) part: Part,
    /// 1 раскрыт, -1 вывернут.
    pub openness: f64,
    pub opening_speed: f64,
    pub(super) flip_cooldown: f64,
    pub(super) tilt_speed: f64,
    /// Наклон по x и z.
    pub tilt: [f64; 2],
    pub(super) is_taken: bool,
}

impl Umbrella {
    pub fn is_shown(&self) -> bool {
        self.part.is_shown
    }
}

/// Что не меняется: цвета, места в атласе до первой картинки и треугольники.
#[derive(Clone, Debug, Default)]
pub(super) struct Blueprint {
    pub colors: Vec<[f32; 4]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u16>,
}

const ROPE: [f64; 4] = [0.35, 0.22, 0.1, 0.06];
const POLE: [f64; 4] = [0.5, 0.47, 0.4, 0.0];
const PLAIN_PANEL: [f64; 4] = [0.78, 0.76, 0.7, 0.0];
const UMBRELLA_COLORS: [[f64; 4]; 4] = [[0.62, 0.05, 0.05, 0.0], [0.05, 0.2, 0.32, 0.0], [0.66, 0.4, 0.04, 0.0], [0.06, 0.25, 0.1, 0.0]];

impl Blueprint {
    fn vertex(&mut self, color: [f64; 4], uv: [f32; 2]) -> usize {
        self.colors.push(color.map(|part| part as f32));
        self.uvs.push(uv);
        self.colors.len() - 1
    }

    fn triangle(&mut self, corners: [usize; 3]) {
        self.indices.extend(corners.map(|corner| corner as u16));
    }

    /// Собирает часть из того, что добавит `draw`.
    fn part(&mut self, is_lite: bool, draw: impl FnOnce(&mut Self, usize)) -> Part {
        let (first_vertex, first_index) = (self.colors.len(), self.indices.len());
        draw(self, first_vertex);
        Part { first_vertex, indices: first_index..self.indices.len(), is_shown: false, is_lite }
    }

    fn sheet(&mut self, columns: usize, rows: usize, is_lite: bool) -> Sheet {
        let count = columns * rows;
        let part = self.part(is_lite, |blueprint, first| {
            for _ in 0..count {
                blueprint.vertex([1.0, 1.0, 1.0, 0.0], [0.0; 2]);
            }
            for j in 0..rows - 1 {
                for i in 0..columns - 1 {
                    let corner = first + j * columns + i;
                    blueprint.triangle([corner, corner + columns, corner + 1]);
                    blueprint.triangle([corner + 1, corner + columns, corner + columns + 1]);
                }
            }
        });
        Sheet {
            part,
            columns,
            rows,
            points: vec![[0.0; 3]; count],
            previous: vec![[0.0; 3]; count],
            rest: vec![[0.0; 3]; count],
            pins: vec![Pin::Free; count],
            column_spacing: 0.0,
            row_spacing: 0.0,
        }
    }

    fn rod(&mut self, point_count: usize, color: [f64; 4], is_lite: bool) -> Rod {
        let part = self.part(is_lite, |blueprint, first| {
            for _ in 0..point_count * 4 {
                blueprint.vertex(color, [-1.0; 2]);
            }
            for ring in (0..point_count - 1).map(|i| first + i * 4) {
                for k in 0..4 {
                    let (a, b) = (ring + k, ring + (k + 1) % 4);
                    blueprint.triangle([a, b, a + 4]);
                    blueprint.triangle([b, b + 4, a + 4]);
                }
            }
        });
        Rod { part }
    }

    fn installation(&mut self, kind: Hanging, is_lite: bool) -> Installation {
        let (sheets, rods): (&[[usize; 2]], &[RodShape]) = match kind {
            Hanging::Laundry => (&[[6, 6], [5, 5], [4, 6], [4, 5], [4, 4]], &[(2, ROPE), (2, ROPE), (9, POLE)]),
            Hanging::Banner => (&[[15, 4]], &[(3, POLE), (3, POLE), (2, POLE), (2, POLE)]),
        };
        Installation {
            kind,
            is_lite,
            sheets: sheets.iter().map(|&[columns, rows]| self.sheet(columns, rows, is_lite)).collect(),
            rods: rods.iter().map(|&(points, color)| self.rod(points, color, is_lite)).collect(),
            spot: None,
            mount: None,
            banner: SheetArt::WindBanner,
            is_mirrored: None,
            skips_frame: false,
            was_simulated: false,
        }
    }

    fn umbrella(&mut self, color: usize, is_lite: bool) -> Umbrella {
        let part = self.part(is_lite, |blueprint, _| {
            for sector in 0..8 {
                let color = if sector & 1 == 1 { PLAIN_PANEL } else { UMBRELLA_COLORS[color % 4] };
                let apex = blueprint.vertex(color, [-1.0; 2]);
                let mut inner: Option<[usize; 3]> = None;
                for _ in 1..4 {
                    let ring = [0; 3].map(|_| blueprint.vertex(color, [-1.0; 2]));
                    for i in 0..2 {
                        if let Some(inner) = inner {
                            blueprint.triangle([inner[i], ring[i], inner[i + 1]]);
                            blueprint.triangle([inner[i + 1], ring[i], ring[i + 1]]);
                        } else {
                            blueprint.triangle([apex, ring[i], ring[i + 1]]);
                        }
                    }
                    inner = Some(ring);
                }
            }
        });
        Umbrella { part, openness: 1.0, opening_speed: 0.0, flip_cooldown: 0.0, tilt_speed: 0.0, tilt: [0.0; 2], is_taken: false }
    }
}

/// Верёвка или шест: сколько точек и цвет.
type RodShape = (usize, [f64; 4]);

/// Сначала набор для слабых устройств, затем остальное.
pub(super) fn create_parts() -> (Blueprint, Vec<Installation>, Vec<Umbrella>) {
    let mut blueprint = Blueprint::default();
    let (mut installations, mut umbrellas) = (Vec::new(), Vec::new());
    for (is_lite, banners, colors) in [(true, 1, 0..4), (false, 2, 4..10)] {
        installations.push(blueprint.installation(Hanging::Laundry, is_lite));
        for _ in 0..banners {
            installations.push(blueprint.installation(Hanging::Banner, is_lite));
        }
        umbrellas.extend(colors.map(|color| blueprint.umbrella(color, is_lite)));
    }
    (blueprint, installations, umbrellas)
}
