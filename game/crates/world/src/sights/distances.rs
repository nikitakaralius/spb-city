use render::quality::Graphics;
use shared::js;

/// Докуда виден каждый вид памятника: полный, чуть упрощённый, средний. Дальше последнего стоит грубый.
pub type ViewDistances = [f64; 3];

/// Размеры картинки: от них зависит, сколько точек экрана в метре памятника.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenLook {
    /// высота картинки в точках
    pub render_height: f64,
    /// высота окна
    pub window_height: f64,
    /// угол обзора по вертикали, градусы
    pub fov: f64,
}

fn mobile_distances(graphics: &Graphics) -> ViewDistances {
    const BY_LEVEL: [ViewDistances; 3] = [[45.0, 170.0, 800.0], [50.0, 300.0, 1200.0], [180.0, 650.0, 2600.0]];
    BY_LEVEL[graphics.level()].map(|distance| distance * graphics.care.landmark_reach)
}

/// С каких расстояний виды достраивают и загружают.
pub fn loading_distances(graphics: &Graphics, look: &ScreenLook) -> ViewDistances {
    if graphics.device.is_mobile {
        return mobile_distances(graphics);
    }
    let (level, is_light) = (graphics.level(), graphics.is_light_desktop());
    let half_view = js::tan((look.fov * std::f64::consts::PI) / 360.0);
    let per_meter = (js::min(look.render_height, look.window_height * 1.5) / 2.0 / half_view) * if is_light { 0.55 } else { 1.0 };
    if level == 0 || is_light {
        return [0.07, 0.26, 1.2].map(|share| share * per_meter);
    }
    let [middle, far] = if level > 1 { [0.5, 1.3] } else { [0.4, 1.0] };
    [js::max(120.0, 0.14 * per_meter), middle * per_meter, far * per_meter]
}

/// С каких расстояний виды показывают: слабый телефон показывает грубее, чем загрузил.
pub fn shown_distances(graphics: &Graphics, look: &ScreenLook) -> ViewDistances {
    match (graphics.is_low_mobile(), graphics.is_lean) {
        (true, true) => [0.0, -1.0, 190.0],
        (true, false) => [16.0, 110.0, 500.0],
        _ => loading_distances(graphics, look),
    }
}

/// Какие клетки первого заказа строить сразу подробно и средне.
pub fn first_ranges(graphics: &Graphics) -> [f64; 2] {
    if !graphics.device.is_mobile {
        return [500.0, 1100.0];
    }
    let [_, middle, far] = mobile_distances(graphics);
    [middle + 160.0, far + 150.0]
}
