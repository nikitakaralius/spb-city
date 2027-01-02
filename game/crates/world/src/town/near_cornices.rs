use city::tiles::WallSet;
use gpu::scene::{Attribute, Geometry};
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::js;
use shared::math::{length2, length3};

/// Шаг мест стен, метров в одном делении: 1/20.
const STEPS: f64 = 20.0;
const SQUARED_STEPS: f64 = 400.0;
/// Стены плитки могут вылезать за её край.
const REACH_OVER_EDGE: f64 = 410.0;

/// Карнизы одной плитки на слабых устройствах: в видеокарте лежат только те, что рядом с игроком.
#[derive(Debug)]
pub(super) struct NearCornices {
    mesh: MeshKey,
    source: WallSet,
    /// сколько карнизов в видеокарте
    shown: usize,
    place: [f64; 3],
    radius: f64,
}

/// Столбцы стен и карнизов для видеокарты.
pub(super) fn wall_attributes(set: WallSet) -> [(&'static str, Attribute); 4] {
    [
        ("aE", Attribute::instances(set.positions, 4)),
        ("aY", Attribute::instances(set.heights, 4)),
        ("aC", Attribute::instances(set.colors, 4)),
        ("aF", Attribute::instances(set.params, 4)),
    ]
}

/// Место под один карниз: пустую сетку видеокарта не принимает.
pub(super) fn blank_walls() -> WallSet {
    WallSet { positions: vec![0; 4], heights: vec![0; 4], colors: vec![0; 4], params: vec![0; 4] }
}

/// Сколько метров от точки до отрезка карниза, в делениях и в квадрате.
fn squared_distance(segment: &[i16], x: f64, y: f64) -> f64 {
    let [x0, y0, x1, y1] = [0, 1, 2, 3].map(|at| f64::from(segment[at]));
    let (dx, dy) = (x1 - x0, y1 - y0);
    let along = ((x - x0) * dx + (y - y0) * dy) / js::or(dx * dx + dy * dy, 1.0);
    let t = js::max(0.0, js::min(1.0, along));
    let (off_x, off_y) = (x0 + dx * t - x, y0 + dy * t - y);
    off_x * off_x + off_y * off_y
}

impl NearCornices {
    pub fn new(mesh: MeshKey, source: WallSet) -> Self {
        Self { mesh, source, shown: 0, place: [1e9, 0.0, 0.0], radius: 0.0 }
    }

    /// Отбирает карнизы вокруг камеры. Место: от угла плитки на восток и на юг.
    pub fn update(&mut self, scene: &mut Scene, [x, y]: [f64; 2], camera_height: f64, radius: f64) {
        let [old_x, old_y, old_height] = self.place;
        let moved = length3(x - old_x, y - old_y, camera_height - old_height);
        if moved < if camera_height > 8.0 { 24.0 } else { 8.0 } && self.radius == radius {
            return;
        }
        self.place = [x, y, camera_height];
        self.radius = radius;
        let near = self.choose([x, y], camera_height, radius);
        self.show(scene, near);
    }

    fn choose(&self, [x, y]: [f64; 2], camera_height: f64, radius: f64) -> WallSet {
        let beyond = |place: f64| js::max(0.0, place.abs() - REACH_OVER_EDGE);
        let reach = if length2(beyond(x - 250.0), beyond(y + 250.0)) > radius {
            0.0
        } else {
            (radius * radius - camera_height * camera_height) * SQUARED_STEPS
        };
        let mut near = WallSet::default();
        if reach <= 0.0 {
            return near;
        }
        let set = &self.source;
        for at in (0..set.count()).map(|wall| wall * 4) {
            let (style, flags) = (set.colors[at + 3], set.params[at]);
            let is_far = squared_distance(&set.positions[at..at + 4], x * STEPS, y * STEPS) > reach;
            if is_far || flags > 127 || !matches!(style, 0 | 1 | 6) {
                continue;
            }
            near.positions.extend(&set.positions[at..at + 4]);
            near.heights.extend(&set.heights[at..at + 4]);
            near.colors.extend(&set.colors[at..at + 4]);
            near.params.extend(&set.params[at..at + 4]);
        }
        near
    }

    fn show(&mut self, scene: &mut Scene, near: WallSet) {
        let count = near.count();
        let mesh = &mut scene.meshes[self.mesh];
        mesh.is_on = count > 0;
        let Some(geometry) = scene.store[mesh.node].geometry() else { return };
        let geometry = &mut scene.store[geometry];
        geometry.instances = Some(count);
        if count > 0 && self.shown > 0 {
            write(geometry, &near);
        } else if count > 0 {
            // место сразу под все карнизы плитки: дальше числа только меняются
            let room = vec![0u8; self.source.positions.len()];
            let blank = WallSet { positions: vec![0; room.len()], heights: vec![0; room.len()], colors: room.clone(), params: room };
            wall_attributes(blank).into_iter().for_each(|(name, attribute)| geometry.set(name, attribute));
            write(geometry, &near);
        } else if self.shown > 0 {
            wall_attributes(blank_walls()).into_iter().for_each(|(name, attribute)| geometry.set(name, attribute));
        }
        self.shown = count;
    }
}

fn write(geometry: &Geometry, near: &WallSet) {
    let buffer = |name: &str| geometry.get(name).map(|attribute| attribute.buffer.clone());
    if let (Some(places), Some(heights), Some(colors), Some(params)) = (buffer("aE"), buffer("aY"), buffer("aC"), buffer("aF")) {
        places.write(0, &near.positions);
        heights.write(0, &near.heights);
        colors.write(0, &near.colors);
        params.write(0, &near.params);
    }
}
