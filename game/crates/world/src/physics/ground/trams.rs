use shared::js;

/// Где двери вагона вдоль секции.
pub const TRAM_DOORS: [f64; 2] = [-3.3, 1.9];

const HALF_LENGTH: f64 = 6.95;
const HALF_WIDTH: f64 = 1.68;

#[derive(Clone, Copy, Debug)]
pub struct TramSection {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
}

/// Трамвай как препятствие для пешехода.
#[derive(Clone, Copy, Debug)]
pub struct StreetTram {
    pub sections: [TramSection; 2],
    pub height: f64,
    /// Открыты ли двери, от 0 до 1.
    pub door_openness: f64,
    /// Сколько метров до игрока.
    pub distance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TramPush {
    /// Место, куда отодвинуло. Без трамваев рядом то же самое.
    To([f64; 2]),
    /// Вошёл в открытую дверь.
    Boarded { tram: usize, seat: [f64; 2] },
}

/// Не пускает сквозь трамваи, в открытую дверь сажает. `eyes`: высота глаз.
pub fn push_from_trams([mut x, mut y]: [f64; 2], eyes: f64, trams: &[StreetTram]) -> TramPush {
    for (index, tram) in trams.iter().enumerate() {
        if tram.distance > 40.0 || eyes - 1.72 > tram.height + 2.6 || eyes + 1.0 < tram.height {
            continue;
        }
        for (number, section) in tram.sections.iter().enumerate() {
            let (sin, cos) = (js::sin(section.heading), js::cos(section.heading));
            let (dx, dy) = (x - section.x, y - section.y);
            let (along, across) = (dx * sin + dy * cos, dx * cos - dy * sin);
            if along.abs() > HALF_LENGTH || across.abs() > HALF_WIDTH {
                continue;
            }
            let is_open = across > 0.0 && tram.door_openness > 0.7;
            if let Some(door) = TRAM_DOORS.into_iter().find(|door| is_open && (along - door).abs() < 0.42) {
                if across < 1.05 {
                    return TramPush::Boarded { tram: index, seat: [0.6, if number == 1 { -5.3 } else { door }] };
                }
                continue;
            }
            if HALF_WIDTH - across.abs() < HALF_LENGTH - along.abs() {
                let side = if across < 0.0 { -HALF_WIDTH } else { HALF_WIDTH };
                x += (side - across) * cos;
                y -= (side - across) * sin;
            } else {
                let end = if along < 0.0 { -HALF_LENGTH } else { HALF_LENGTH };
                x += (end - along) * sin;
                y += (end - along) * cos;
            }
        }
    }
    TramPush::To([x, y])
}
