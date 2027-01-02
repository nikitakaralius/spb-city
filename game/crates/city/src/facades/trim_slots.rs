use std::collections::HashSet;

use shared::geometry::FacadeTrim;

use super::catalog::FacadeHouse;
use super::matching::Run;

/// Деталь, которую улица вешает на фасад.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HungTrim {
    Balcony,
    Piece(FacadeTrim),
}

/// Какие места плитки уже заняты.
#[derive(Clone, Debug, Default)]
pub struct TakenSlots(HashSet<(String, usize, u64, bool)>);

/// Куда повесить деталь: точка города и высота, ширина, во сколько раз ниже обычной.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrimPlace {
    pub at: [f64; 3],
    pub width: f64,
    pub scale: f64,
}

/// Места для лепнины и балконов на обмеренном фасаде.
#[derive(Clone, Copy)]
pub struct TrimSlots<'a> {
    pub(super) house: &'a FacadeHouse,
    pub(super) run: &'a Run,
}

impl TrimSlots<'_> {
    /// Ширина фасада.
    pub fn width(&self) -> f64 {
        self.run.width
    }

    /// Ближайшее свободное место под деталь, которую обычный дом повесил бы
    /// в `along` метрах от точки `corner` на этаже `floor`. Место становится занятым.
    pub fn take(&self, taken: &mut TakenSlots, corner: [f64; 2], along: f64, floor: i32, trim: HungTrim, width: f64) -> Option<TrimPlace> {
        let Run { start, end, width: wall_width, passage, .. } = *self.run;
        let floor = usize::try_from(floor).ok().filter(|&floor| floor >= 1)?;
        let tier = self.house.trim_tiers.as_ref()?.get(floor - 1)?;
        let (dx, dy) = ((end[0] - start[0]) / wall_width, (end[1] - start[1]) / wall_width);
        let wanted = (corner[0] - start[0]) * dx + (corner[1] - start[1]) * dy + along;
        let (is_balcony, is_sill) = (trim == HungTrim::Balcony, trim == HungTrim::Piece(FacadeTrim::WindowSill));
        let mask = match () {
            () if is_balcony => 1,
            () if is_sill => 2,
            () => 4,
        };
        let (mut nearest, mut reach) = (None, 0.76);
        for &[x, radius, allowed] in self.house.trim_slots[tier.row].as_chunks::<3>().0 {
            if (x - wanted).abs() < reach && allowed as u8 & mask != 0 {
                nearest = Some((x, radius));
                reach = (x - wanted).abs();
            }
        }
        let (x, radius) = nearest?;
        let slot = (self.house.address.clone(), floor, x.to_bits(), is_balcony || is_sill);
        if taken.0.contains(&slot) {
            return None;
        }
        let (mut width, mut scale, mut depth) = (width, 1.0, 0.055);
        let y = if is_balcony {
            let is_over_passage = passage.is_some_and(|at| (x - at).abs() < width / 2.0 + 2.0) && tier.sill < 4.65;
            let is_low = tier.sill - self.house.y[floor] * self.house.trim_height < 0.55;
            if width > 2.6 || radius < 0.52 || is_over_passage || is_low {
                return None;
            }
            depth = 0.03;
            tier.sill - 0.15
        } else if is_sill {
            width = 2.0 * radius + 0.25;
            tier.sill - 0.025
        } else {
            let y = tier.head + 0.12;
            let is_tall = matches!(trim, HungTrim::Piece(FacadeTrim::TriangularPediment | FacadeTrim::CurvedPediment));
            scale = f64::min(1.0, (tier.limit - y - 0.23) / if is_tall { 1.06 } else { 0.58 });
            if scale < 0.47 {
                return None;
            }
            if !matches!(trim, HungTrim::Piece(FacadeTrim::Mascaron | FacadeTrim::Keystone)) {
                width = 2.0 * radius + 0.42;
            }
            y
        };
        if x - width * 0.54 < 0.10 || x + width * 0.54 > wall_width - 0.10 {
            return None;
        }
        taken.0.insert(slot);
        Some(TrimPlace { at: [start[0] + x * dx + depth * dy, start[1] + x * dy - depth * dx, y], width, scale })
    }
}
