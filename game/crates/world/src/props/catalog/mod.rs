//! Модели предметов, которые город только расставляет: фонари, балконы, остановки, памятники.

mod balconies;
mod courtyard;
mod lamps;
mod metro;
mod monuments;
mod road;
mod roof;
mod tour_boat;

use city::tiles::StreetModel;
use shared::driving::posts::PostKind;
use shared::driving::signs::{RoadSignFace, draw_road_sign};
use shared::geometry::{FacadeTrim, PropMesh};

use super::{parapet_posts, playground};

const STONE: [f64; 4] = [0.5, 0.47, 0.41, 0.0];
const IRON: [f64; 4] = [0.028, 0.033, 0.032, 0.0];

/// Плоская грань: выпуклый контур с одной нормалью.
pub(super) fn add_face(mesh: &mut PropMesh, corners: &[[f64; 3]], normal: [f64; 3], color: [f64; 4]) {
    let corners: Vec<_> = corners.iter().map(|&place| mesh.add_vertex(place, normal, color)).collect();
    mesh.add_fan(&corners);
}

/// Готовая модель города.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropModel {
    /// Тумба парапета.
    ParapetPost,
    ParapetPostFar,
    NevskyLamp,
    NevskyLampFar,
    OldLamp,
    OldLampFar,
    ModernLamp,
    Dormer,
    Antenna,
    Chimney,
    IronBalconyFar,
    PanelBalconyFar,
    GlazedBalconyFar,
    TourBoat,
    /// То, что расставляет улица плитки.
    Street(StreetModel),
}

impl PropModel {
    pub fn all() -> impl Iterator<Item = Self> {
        use StreetModel::*;
        let own = [
            Self::ParapetPost,
            Self::ParapetPostFar,
            Self::NevskyLamp,
            Self::NevskyLampFar,
            Self::OldLamp,
            Self::OldLampFar,
            Self::ModernLamp,
            Self::Dormer,
            Self::Antenna,
            Self::Chimney,
            Self::IronBalconyFar,
            Self::PanelBalconyFar,
            Self::GlazedBalconyFar,
            Self::TourBoat,
        ];
        let street = [
            PanelBalcony,
            GlazedBalcony,
            IronBalcony,
            Porch,
            BusStop,
            MetroPavilion,
            MetroDoors,
            MetroStairs,
            Statue,
            Bust,
            Bench,
            Playground,
            Swing,
            Post(PostKind::TrafficLight),
            Post(PostKind::CrossingSign),
        ];
        let signs = RoadSignFace::ALL.map(|face| Post(PostKind::Sign(face)));
        let street = street.into_iter().chain(signs).chain(FacadeTrim::ALL.map(Trim));
        own.into_iter().chain(street.map(Self::Street))
    }

    /// Имя, под которым модель знала старая игра.
    pub fn name(self) -> &'static str {
        match self {
            Self::ParapetPost => "post",
            Self::ParapetPostFar => "postLo",
            Self::NevskyLamp => "lampNev",
            Self::NevskyLampFar => "lampNvL",
            Self::OldLamp => "lampOld",
            Self::OldLampFar => "lampLo",
            Self::ModernLamp => "lampNew",
            Self::Dormer => "dorm",
            Self::Antenna => "antenna",
            Self::Chimney => "chim",
            Self::IronBalconyFar => "ironBalconyLo",
            Self::PanelBalconyFar => "panelBalconyLo",
            Self::GlazedBalconyFar => "glazedBalconyLo",
            Self::TourBoat => "boat",
            Self::Street(model) => model.name(),
        }
    }

    pub fn build(self) -> PropMesh {
        let mut mesh = PropMesh::default();
        self.draw(&mut mesh);
        mesh
    }

    pub fn draw(self, mesh: &mut PropMesh) {
        match self {
            Self::ParapetPost => parapet_posts::post(mesh),
            Self::ParapetPostFar => parapet_posts::post_far(mesh),
            Self::NevskyLamp => lamps::nevsky_lamp(mesh),
            Self::NevskyLampFar => lamps::nevsky_lamp_far(mesh),
            Self::OldLamp => lamps::old_lamp(mesh),
            Self::OldLampFar => lamps::old_lamp_far(mesh),
            Self::ModernLamp => lamps::modern_lamp(mesh),
            Self::Dormer => roof::dormer(mesh),
            Self::Antenna => roof::antenna(mesh),
            Self::Chimney => roof::chimney(mesh),
            Self::IronBalconyFar => balconies::iron_balcony_far(mesh),
            Self::PanelBalconyFar => balconies::panel_balcony_far(mesh),
            Self::GlazedBalconyFar => balconies::glazed_balcony_far(mesh),
            Self::TourBoat => tour_boat::tour_boat(mesh),
            Self::Street(model) => draw_street_model(mesh, model),
        }
    }
}

fn draw_street_model(mesh: &mut PropMesh, model: StreetModel) {
    match model {
        StreetModel::PanelBalcony => balconies::panel_balcony(mesh),
        StreetModel::GlazedBalcony => balconies::glazed_balcony(mesh),
        StreetModel::IronBalcony => balconies::iron_balcony(mesh),
        StreetModel::Porch => courtyard::porch(mesh),
        StreetModel::BusStop => road::bus_stop(mesh),
        StreetModel::MetroPavilion => metro::metro_sign(mesh),
        StreetModel::MetroDoors => metro::metro_doors(mesh),
        StreetModel::MetroStairs => metro::metro_stairs(mesh),
        StreetModel::Statue => monuments::statue(mesh),
        StreetModel::Bust => monuments::bust(mesh),
        StreetModel::Bench => courtyard::bench(mesh),
        StreetModel::Playground => playground::slide(mesh),
        StreetModel::Swing => playground::swing(mesh),
        StreetModel::Post(PostKind::TrafficLight) => road::traffic_light(mesh),
        StreetModel::Post(PostKind::CrossingSign) => road::crossing_sign(mesh),
        StreetModel::Post(PostKind::Sign(face)) => draw_road_sign(mesh, face),
        StreetModel::Trim(trim) => trim.draw(mesh),
    }
}
