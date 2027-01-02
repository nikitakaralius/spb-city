use shared::driving::posts::PostKind;

use super::models::{StreetModel, StreetModels};
use super::parking::ParkedCar;
use super::site::Site;
use crate::props::scatter::{Circle, Placed, Playground, TileSpace, scatter_playground_props};
use crate::props::{Lamp, LooseProps};

/// Свободные места плитки после того, как встали модели и машины.
pub(super) fn tile_space<'a, Lawn: Fn([f64; 2]) -> bool>(
    site: &Site<'a>,
    lamps: &[Lamp],
    models: &StreetModels,
    cars: &[ParkedCar],
    is_lawn: Lawn,
) -> TileSpace<'a, Lawn> {
    const CIRCLES: [(StreetModel, f64); 9] = [
        (StreetModel::Post(PostKind::TrafficLight), 1.3),
        (StreetModel::Post(PostKind::CrossingSign), 1.3),
        (StreetModel::BusStop, 4.0),
        (StreetModel::MetroPavilion, 3.0),
        (StreetModel::Statue, 1.3),
        (StreetModel::Bust, 1.3),
        (StreetModel::Bench, 1.3),
        (StreetModel::MetroDoors, 3.0),
        (StreetModel::MetroStairs, 4.0),
    ];
    let places = |model: StreetModel| models.get(model).iter().map(|item| item.place(site.origin));
    let circles = |(model, radius): (StreetModel, f64)| places(model).map(move |at| -> Circle { (at, radius) }).collect::<Vec<_>>();
    let placed = Placed {
        occupied: CIRCLES.into_iter().flat_map(circles).collect(),
        doors: [StreetModel::Porch, StreetModel::MetroDoors].into_iter().flat_map(places).collect(),
        cars: cars.iter().map(|car| car.place(site.origin)).collect(),
    };
    TileSpace::new(site.plan, site.tile, site.hits, lamps, placed, is_lawn)
}

/// Мячи, бельё и снеговики у детских площадок.
pub(super) fn scatter_around_playgrounds<Lawn: Fn([f64; 2]) -> bool>(
    site: &Site<'_>,
    models: &StreetModels,
    space: &mut TileSpace<'_, Lawn>,
    loose: &mut LooseProps,
) {
    let playgrounds = [(StreetModel::Playground, false), (StreetModel::Swing, true)]
        .into_iter()
        .flat_map(|(model, is_swing)| models.get(model).iter().map(move |item| Playground { at: item.place(site.origin), is_swing }));
    scatter_playground_props(playgrounds, site.origin, space, loose);
}
