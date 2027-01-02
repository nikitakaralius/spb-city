use shared::js::max;

/// Этажи и секции стены.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacadeGrid {
    pub floor_count: u32,
    pub floor_height: f64,
    pub first_floor: f64,
    pub bay_count: u32,
    pub bay_width: f64,
    /// Случайное число дома, сжатое до 256 значений: столько проходит в шейдер.
    pub seed: f64,
}

impl FacadeGrid {
    /// По размерам и стилю стены. `facade_kind`: особый фасад панельных домов, 0 обычный.
    pub fn new(width: f64, height: f64, style: u8, roll: f64, facade_kind: u8) -> Self {
        // цоколь, карниз, шаг этажа, шаг окон, низ первого этажа
        let (base, crown, floor_step, bay_step) = match facade_kind {
            0 => {
                let (base, crown) = match style {
                    _ if height < 4.0 => (0.2, 0.1),
                    0 | 1 | 6 => (1.0, 0.6),
                    2 | 8 => (0.7, 0.9),
                    _ => (0.7, 0.6),
                };
                let (floor_step, bay_step) = match style {
                    0 => (3.7, 2.35 + Self::pack_seed(roll) * 0.75),
                    1 => (3.5, 3.3),
                    2 => (2.8, 3.2),
                    8 => (3.0, 3.0),
                    _ => (4.6, 4.0),
                };
                (base, crown, floor_step, bay_step)
            }
            1 => (0.9, 0.7, 2.8, 3.0),
            2 | 6 => (0.9, 0.7, 3.0, 3.0),
            3 => (0.7, 1.5, 2.7, 3.0),
            4 | 5 => (0.7, 1.5, 2.7, 3.2),
            7 => (0.3, 0.7, 3.0, 3.3),
            _ => (0.9, 0.7, 2.7, 3.0),
        };
        // у обычных домов вычитания идут в другом порядке, и последний бит от него зависит
        let room = if facade_kind == 0 { height - base - crown } else { height - crown - base };
        let floors = max(1.0, (room / floor_step + 0.5).floor());
        let bays = max(1.0, (width / bay_step + 0.35).floor());
        Self {
            floor_count: floors as u32,
            floor_height: room / floors,
            first_floor: if facade_kind == 0 { crown } else { base },
            bay_count: bays as u32,
            bay_width: width / bays,
            seed: Self::pack_seed(roll),
        }
    }

    fn pack_seed(roll: f64) -> f64 {
        (roll * 255.0).trunc() / 255.0
    }
}
