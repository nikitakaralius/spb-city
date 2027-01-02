use super::CityGround;

/// Выше обычных крыш нет, а разбор крыш плитки стоит времени.
const ROOFS_BELOW: f64 = 160.0;
const LOWEST_ROOF: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind {
    Ground,
    Water,
    Roof,
    /// Памятник: сесть на него нельзя.
    Sight,
    /// Плитка ещё строится.
    Loading,
}

/// Верх города в точке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub height: f64,
    pub kind: SurfaceKind,
}

/// Крыша плитки в точке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Roof {
    /// Плитки ещё нет.
    Loading,
    /// Дома здесь нет.
    Missing,
    At(f64),
}

impl CityGround {
    /// Верх города для того, кто на высоте `level`. `roof` спрашивает крышу и зовётся, только когда она нужна.
    pub fn surface(&self, x: f64, y: f64, level: f64, water_level: f64, roof: impl FnOnce() -> Roof) -> Surface {
        let ground = self.height(x, y, level);
        let base = ground.unwrap_or(water_level);
        let kind = if ground.is_none() || water_level > base { SurfaceKind::Water } else { SurfaceKind::Ground };
        let floor = Surface { height: base.max(water_level), kind };
        let sight = self.landmark_tops.at(x, y).unwrap_or(-1.0);
        let on_sight = Surface { height: sight, kind: SurfaceKind::Sight };
        if level > ROOFS_BELOW {
            return if sight > floor.height { on_sight } else { floor };
        }
        let roof = match roof() {
            Roof::Loading => return Surface { height: sight.max(floor.height), kind: SurfaceKind::Loading },
            Roof::Missing => f64::NEG_INFINITY,
            Roof::At(height) => height,
        };
        if roof > floor.height + LOWEST_ROOF && roof >= sight {
            Surface { height: roof, kind: SurfaceKind::Roof }
        } else if sight > floor.height + LOWEST_ROOF {
            on_sight
        } else {
            floor
        }
    }

    /// Внутри ли точка дома, памятника или земли: туда не должна попасть камера.
    pub fn is_solid(&self, x: f64, y: f64, height: f64, water_level: f64, roof: impl FnOnce() -> Option<f64>) -> bool {
        let is_in_sight = || height < self.landmark_tops.at(x, y).unwrap_or(-1.0);
        let is_in_house = || height <= ROOFS_BELOW && self.is_inside_building(x, y) && roof().is_some_and(|roof| height < roof + 0.3);
        height < self.height(x, y, height).unwrap_or(water_level) + 0.25 || is_in_sight() || is_in_house()
    }
}
