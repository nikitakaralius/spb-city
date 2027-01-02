//! Экономический университет в бывшем Ассигнационном банке и Банковский мост.

use shared::geometry::MeshBuilder;

mod bank_bridge;
mod bank_kit;
mod campus;
mod canal_fence;
mod canal_front;
mod court_galleries;
mod courtyard;
mod horseshoe_building;
mod main_building;
mod street_fence;
mod street_pavilions;

pub use bank_bridge::add_bank_bridge;

use campus::use_campus_frame;
use canal_fence::add_canal_fence;
use canal_front::add_canal_front;
use court_galleries::add_court_galleries;
use courtyard::add_courtyard;
use horseshoe_building::add_horseshoe_building;
use main_building::add_main_building;
use street_fence::add_street_fence;
use street_pavilions::add_street_pavilions;

/// Комплекс экономического университета: корпуса, двор, бюст Кваренги, ограда
pub fn add_economics_university(mesh: &mut MeshBuilder) {
    add_horseshoe_building(mesh);
    add_canal_front(mesh);
    add_court_galleries(mesh);
    add_main_building(mesh);
    add_street_pavilions(mesh);
    use_campus_frame(mesh, 0.0);
    add_street_fence(mesh);
    add_courtyard(mesh);
    add_canal_fence(mesh);
}
