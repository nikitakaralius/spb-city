//! Храмы, дворцы и памятники, которые старая игра собирает одной сеткой.

pub mod atlantes;
pub mod buddhist_datsan;
pub mod chesme_church;
pub mod choral_synagogue;
pub mod church;
pub mod duma_tower;
pub mod finland_station;
pub mod kit;
pub mod mosque_minarets;
pub mod mosque_portal;
pub mod nevsky_churches;
pub mod new_holland_arch;
pub mod orthodox_church_list;
pub mod orthodox_churches;
pub mod palaces;
pub mod portico;
pub mod prince_vladimir_cathedral;
pub mod red_cathedral;
pub mod steeple_churches;
pub mod summer_palace;
pub mod tolstoy_square_house;

use shared::geometry::MeshBuilder;
use shared::js;

use crate::landmarks::elagin_palace::add_elagin_palace;
use crate::landmarks::ioannovsky_convent::add_ioannovsky_convent;
use crate::landmarks::konstantinovsky_palace::add_konstantinovsky_palace;
use crate::landmarks::lakhta_center::add_lakhta_podiums;
use crate::landmarks::nakhimov_school::add_nakhimov_school;
use crate::landmarks::petrograd_monument::add_petrograd_monument;
use crate::landmarks::petrogradsky_islands::add_island_landmarks;
use crate::landmarks::tall_masts::add_tall_masts;
use atlantes::{add_beloselsky_palace, add_hermitage_atlantes};
use buddhist_datsan::add_buddhist_datsan;
use chesme_church::add_chesme_church;
use choral_synagogue::add_choral_synagogue;
use duma_tower::add_duma_tower;
use finland_station::add_finland_station;
use mosque_minarets::add_mosque_minarets;
use mosque_portal::add_mosque_portal;
use nevsky_churches::{add_armenian_church, add_catherine_church};
use new_holland_arch::add_new_holland_arch;
use orthodox_churches::add_orthodox_churches;
use palaces::{add_academy_of_sciences_portico, add_marble_palace_facades, add_tauride_palace};
use prince_vladimir_cathedral::add_prince_vladimir_cathedral;
use red_cathedral::add_red_cathedral;
use steeple_churches::add_steeple_churches;
use summer_palace::add_summer_palace;
use tolstoy_square_house::add_tolstoy_square_house;

/// Приглушает цвет штукатурки, жёлтую сильнее. Куски, которые сборщик уже отрезал по пределу вершин, остаются яркими, как в старой игре.
fn darken_plaster(mesh: &mut MeshBuilder) {
    for vertex in 0..mesh.vertex_count() {
        if mesh.mesh.material(vertex) == 15.0 {
            let color = &mut mesh.mesh.colors[vertex * 4..vertex * 4 + 3];
            let shade = if f64::from(color[0]) > f64::from(color[2]) * 1.75 { 0.78 } else { 0.88 };
            for channel in color {
                *channel = js::to_u8(f64::from(*channel) * shade);
            }
        }
    }
}

/// Все храмы, дворцы и памятники. Нужен пустой сборщик: штукатурка в конце темнеет во всей его сетке.
pub fn add_historic_landmarks(mesh: &mut MeshBuilder) {
    add_orthodox_churches(mesh);
    add_steeple_churches(mesh);
    add_catherine_church(mesh);
    add_armenian_church(mesh);
    add_choral_synagogue(mesh);
    add_duma_tower(mesh);
    add_red_cathedral(mesh);
    add_tolstoy_square_house(mesh);
    add_summer_palace(mesh);
    add_mosque_portal(mesh);
    add_buddhist_datsan(mesh);
    add_chesme_church(mesh);
    add_mosque_minarets(mesh);
    add_new_holland_arch(mesh);
    add_hermitage_atlantes(mesh);
    add_beloselsky_palace(mesh);
    add_prince_vladimir_cathedral(mesh);
    add_elagin_palace(mesh);
    add_nakhimov_school(mesh);
    add_ioannovsky_convent(mesh);
    add_konstantinovsky_palace(mesh);
    add_petrograd_monument(mesh);
    add_lakhta_podiums(mesh);
    add_island_landmarks(mesh);
    add_tall_masts(mesh);
    add_marble_palace_facades(mesh);
    add_tauride_palace(mesh);
    add_academy_of_sciences_portico(mesh);
    add_finland_station(mesh);
    darken_plaster(mesh);
}
