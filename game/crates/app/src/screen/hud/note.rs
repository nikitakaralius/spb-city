//! Короткий рассказ о месте, к которому подошли. Сами рассказы лежат в `client/src/engine/page/ui/place-facts.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use shared::math::length2;
use shared::motion::PlayerMode;

use crate::screen::desk::{Desk, progress};
use crate::screen::draw::{Brush, Ink, Shadow, WHITE};
use crate::screen::layer::{Face, Place};
use crate::screen::source::read;
use crate::viewpoints::VIEWPOINTS;

const INK: Ink = Ink::new(16.0, 400, WHITE);
const LINE: f64 = 16.0 * 1.42;
const SHOWN: f64 = 11_000.0;
const FADE: f64 = 600.0;
/// Сверху мест не замечают.
const HIGHEST: f64 = 60.0;
/// Чтобы уйти от места, отойти надо чуть дальше, чем чтобы заметить его.
const LEAVING: f64 = 1.4;

static FACTS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let source = include_str!("../../../../../../client/src/engine/page/ui/place-facts.ts");
    read(source, "const PLACE_FACTS: Record<string, string>")
        .fields()
        .iter()
        .map(|(name, fact)| (name.clone(), fact.text().to_owned()))
        .collect()
});

/// С какого расстояния место замечают.
fn radius(name: &str) -> f64 {
    match name {
        "Лахта Центр" => 260.0,
        "Петропавловская крепость" => 150.0,
        "Чижик-Пыжик" => 25.0,
        name if name.starts_with('«') => 260.0,
        _ => 70.0,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Story {
    text: &'static str,
    room: f64,
}

impl Face for Story {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [self.room, ruler.wrap(self.text, self.room, &INK).len() as f64 * LINE]
    }

    fn paint(&self, brush: &mut Brush) {
        for (row, line) in brush.wrap(self.text, self.room, &INK).iter().enumerate() {
            brush.text(line, 0.0, (row as f64 + 0.5) * LINE, &INK);
        }
    }
}

#[derive(Default)]
pub struct PlaceNote {
    place: Option<&'static str>,
    since: f64,
}

impl PlaceNote {
    /// Что рассказать тому, кто здесь стоит, и насколько это уже видно.
    fn step(&mut self, at: [f64; 2], height: f64, mode: PlayerMode, now: f64) -> Option<(&'static str, f64)> {
        let is_low = height < HIGHEST && !matches!(mode, PlayerMode::Intro | PlayerMode::Sub);
        let distance = |place: &crate::viewpoints::Viewpoint| length2(place.x - at[0], place.y - at[1]);
        let place = VIEWPOINTS
            .iter()
            .filter(|place| is_low && distance(place) < radius(place.name) * if self.place == Some(place.name) { LEAVING } else { 1.0 })
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .map(|place| place.name);
        if place != self.place {
            (self.place, self.since) = (place, now);
        }
        let fact = FACTS.get(place?)?;
        let opacity = progress(now, self.since, FADE).min(1.0 - progress(now, self.since + SHOWN, FADE));
        (opacity > 0.0).then_some((fact.as_str(), opacity))
    }

    /// Кладёт рассказ нижним краем в `corner` и возвращает, где теперь верх.
    pub fn show(&mut self, desk: &mut Desk, corner: [f64; 2], at: [f64; 2], height: f64, mode: PlayerMode) -> f64 {
        let Some((text, opacity)) = self.step(at, height, mode, desk.now) else { return corner[1] };
        let room = (desk.width() * 0.5 - 210.0).clamp(256.0, 496.0);
        desk.put("note", Story { text, room }, Place::new(corner[0], corner[1], [0.0, 1.0]).faded(opacity)).y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AURORA: &str = "Крейсер «Аврора»";

    fn spot(name: &str) -> [f64; 2] {
        VIEWPOINTS.iter().find(|place| place.name == name).map(|place| [place.x, place.y]).expect("точка на месте")
    }

    #[test]
    fn step_near_place_tells_story_once() {
        // Arrange
        let mut note = PlaceNote::default();
        let at = spot(AURORA);

        // Act
        note.step(at, 1.7, PlayerMode::Walk, 0.0);
        let shown = note.step(at, 1.7, PlayerMode::Walk, 5_000.0);
        let later = note.step(at, 1.7, PlayerMode::Walk, 12_000.0);

        // Assert
        assert_eq!(shown, Some((FACTS[AURORA].as_str(), 1.0)));
        assert_eq!(later, None);
    }

    #[test]
    fn step_high_above_place_tells_nothing() {
        // Arrange
        let mut note = PlaceNote::default();
        let at = spot(AURORA);

        // Act
        note.step(at, 80.0, PlayerMode::Fly, 0.0);
        let shown = note.step(at, 80.0, PlayerMode::Fly, 5_000.0);

        // Assert
        assert_eq!(shown, None);
    }
}
