use crate::battle::bots::bot::Bot;
use crate::battle::bots::field::Field;
use crate::battle::bots::point::Point;
use crate::protocol::Parked;

// Половины длины и ширины из клиентских gatherCars и gatherParkedCars.
const CAR: (f32, f32) = (2.2, 0.95);
const STILL: (f32, f32) = (2.15, 0.9);
const RADIUS: f32 = 2.4; // Половина диагонали кузова с округлением вверх.

struct Hull {
    place: Point,
    sin: f32,
    cos: f32,
}

impl Hull {
    fn new(place: Point, yaw: f32) -> Self {
        let (sin, cos) = yaw.sin_cos();
        Self { place, sin, cos }
    }

    /// Наименьшее перекрытие проекций вдоль и поперёк обоих кузовов.
    fn depth(&self, other: &Self, (length, width): (f32, f32)) -> f32 {
        let (x, y) = (other.place.x - self.place.x, other.place.y - self.place.y);
        let cos = (self.cos * other.cos + self.sin * other.sin).abs();
        let sin = (self.sin * other.cos - self.cos * other.sin).abs();
        let along = |axis: &Self| (x * axis.sin + y * axis.cos).abs();
        let aside = |axis: &Self| (x * axis.cos - y * axis.sin).abs();
        (CAR.0 + length * cos + width * sin - along(self))
            .min(CAR.1 + width * cos + length * sin - aside(self))
            .min(length + CAR.0 * cos + CAR.1 * sin - along(other))
            .min(width + CAR.1 * cos + CAR.0 * sin - aside(other))
    }
}

/// Общие машины и неподвижные машины карты. У эстакады не задеваем парковку внизу.
pub(super) fn blocked(field: &Field, bot: &Bot, place: Point, yaw: f32, height: f32, cars: &[&Parked]) -> bool {
    let next = Hull::new(place, yaw);
    let touches = |center: Point, angle: f32, size| {
        let (dx, dy) = (center.x - place.x, center.y - place.y);
        if dx * dx + dy * dy >= (2.0 * RADIUS).powi(2) {
            return false;
        }
        let other = Hull::new(center, angle);
        let depth = next.depth(&other, size);
        // Если машины уже соприкасаются, разрешаем выехать из пересечения.
        depth > 0.0 && depth >= Hull::new(bot.place, bot.yaw).depth(&other, size)
    };
    cars.iter()
        .any(|&car| (height - car.height).abs() < 2.2 && touches(car.into(), car.yaw.0, CAR))
        || height < 1.0
            && field
                .stills
                .touching(place, RADIUS)
                .any(|car| touches(car.place, car.yaw, STILL))
}
