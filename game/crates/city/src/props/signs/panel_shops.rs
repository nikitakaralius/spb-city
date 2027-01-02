use std::collections::HashMap;

use shared::city::hash01;
use shared::js::round;

use super::lights::shop_light;
use super::sheet::{ROW, SignSheet, Slot};
use super::{HouseFacades, SignPlacer, SignWall};

/// Придуманный магазин: надпись и цвет доски.
type ShopKind = (&'static str, &'static str);

const SHOP_KINDS: [ShopKind; 21] = [
    ("ПРОДУКТЫ", "#1f7a35"),
    ("Вино и пиво", "#b3141f"),
    ("АПТЕКА", "#0f7a4a"),
    ("Пункт выдачи", "#7a1f8c"),
    ("ЦВЕТЫ", "#a3275e"),
    ("ШАВЕРМА", "#c25a10"),
    ("Разливное", "#6b3d14"),
    ("Салон красоты", "#2a2530"),
    ("ПЕКАРНЯ", "#8a5a22"),
    ("Суши и роллы", "#17191d"),
    ("Кофе с собой", "#23392f"),
    ("ПРОДУКТЫ 24 ЧАСА", "#b3141f"),
    ("Стоматология", "#1c5fa8"),
    ("Детский клуб", "#c98a12"),
    ("Зоотовары", "#2c6fa3"),
    ("Барбершоп", "#17191d"),
    ("Хозтовары", "#c25a10"),
    ("Оптика", "#1c2f55"),
    ("Ремонт телефонов", "#2b2b2f"),
    ("Пункт выдачи", "#1d4fb0"),
    ("Агентство недвижимости", "#5a1a24"),
];

/// Место доски в картинке: одинаковые надписи рисуются один раз.
fn board_slot(sheet: &mut SignSheet, drawn: &mut HashMap<ShopKind, Slot>, kind: ShopKind, roll: f64) -> Option<Slot> {
    if let Some(slot) = drawn.get(&kind) {
        return Some(*slot);
    }
    let (label, color) = kind;
    sheet.canvas.set_font(if (roll * 77.0) % 1.0 < 0.5 { "800 25px Verdana" } else { "700 28px Arial" });
    let width = sheet.canvas.measure_text(label).ceil() + 44.0;
    let slot = sheet.claim(width, width + 2.0)?;
    drawn.insert(kind, slot);
    sheet.canvas.set_fill_style(color);
    sheet.canvas.fill_rect(slot.left, slot.top + 1.0, width, ROW - 2.0);
    sheet.canvas.set_fill_style("#fbf8f0");
    sheet.canvas.fill_text(label, slot.left + 22.0, slot.top + ROW / 2.0 + 1.0);
    Some(slot)
}

impl<Houses: HouseFacades> SignPlacer<'_, Houses> {
    /// Придуманные магазины на первых этажах панельных домов.
    pub(super) fn place_panel_shops(&mut self, walls: &mut [SignWall]) {
        const MOST: usize = 111;
        const PANEL_HOUSE: u8 = 3;
        const BASE: f64 = 2.66;
        const HEIGHT: f64 = 0.66;
        let bases = &self.plan.city.buildings.base_height_quarters;
        let mut drawn = HashMap::new();
        let mut placed = 0;
        for wall in walls {
            let line = wall.line;
            let is_panel_house = wall.style == PANEL_HOUSE && self.houses.facade_kind(wall.building) == 7;
            if !is_panel_house || line.length < 8.0 || bases[wall.building] > 8 {
                continue;
            }
            let mut next = 5.0;
            while next < line.length - 3.5 && placed < MOST {
                let along = next;
                next += 8.1;
                let [x, y] = line.point(along);
                let roll = hash01(round(x), round(y));
                if roll > 0.62 {
                    continue;
                }
                let kind = SHOP_KINDS[((roll / 0.62) * SHOP_KINDS.len() as f64) as usize];
                let Some(slot) = board_slot(&mut self.sheet, &mut drawn, kind, roll) else { break };
                let width = (slot.width / ROW) * HEIGHT;
                let sticks_out = along - width / 2.0 < 0.3 || along + width / 2.0 > line.length - 0.3;
                if sticks_out || wall.is_occupied(along, width) || line.is_blocked(self.hits, along, width) {
                    continue;
                }
                wall.occupied.push([along - width / 2.0 - 0.2, along + width / 2.0 + 0.2]);
                placed += 1;
                let door = along + width / 2.0 + 0.55;
                let has_door = door < line.length - 0.4 && !line.is_blocked(self.hits, door, 0.3);
                self.lights.push(shop_light(&line, along, width, BASE, kind.0, roll, has_door.then_some(door)));
                self.sheet.add_board(&line, along, [width, HEIGHT], BASE, 0.16, slot);
            }
        }
    }
}
