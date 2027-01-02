use city::tiles::{Instance, StreetModel, StreetTile, TileMesh};
use gpu::scene::{Uniform, Uniforms};
use render::materials::{DECAL_DEFINE, MaterialOptions, WET_GROUND_DEFINE};
use render::meshes::{Blocks, MeshKey};
use render::scene::Scene;
use render::tiles::{DrawnTile, TileLayer};
use shared::city::{Road, TILE_SIZE};
use shared::driving::posts::PostKind;
use shared::geometry::FacadeTrim;
use shared::math::Vec2;
use std::sync::Arc;

use super::building::SURFACE;
use super::kit::{Placing, SIGN_WIDTH, Shape, TownKit, add_ground_picture, add_sign_picture, tile_geometry, tile_sphere, unreflected};
use super::levels::{Level, LevelGroup};
use super::tile::{LimitedMesh, StreetLook, TownStreet, pack_instance, show_tile, tile_origin};
use crate::people::crowd::person::YardPath;
use crate::physics::ground::ParkedCars;
use crate::physics::loose::{PropTile, Spot, SpotKind};
use crate::props::{InstanceLists, PropModel};

const HALF: f64 = TILE_SIZE / 2.0;
/// Дальше этого дворовые предметы и сугробы не видны.
const YARD_REACH: f64 = 240.0;
const HOME_DEFINE: &str = "#define HOME\n";

struct Assembly<'a> {
    scene: &'a mut Scene,
    kit: &'a mut TownKit,
    corner: [f64; 2],
    origin: Uniform,
    own: Uniforms,
    look: StreetLook,
}

fn packed<const SIZE: usize>(rows: impl IntoIterator<Item = [f64; SIZE]>) -> Vec<f32> {
    rows.into_iter().flatten().map(|number| number as f32).collect()
}

/// Собирает ближнюю плитку: дворы, вывески, предметы. `next_yard` даёт номер дворовой дорожке.
pub(super) fn assemble(scene: &mut Scene, kit: &mut TownKit, mut built: StreetTile, arrival: u64, next_yard: &mut u64) -> TownStreet {
    let known = scene.meshes.loose().len();
    let corner = built.origin;
    let origin = tile_origin(corner);
    let own = kit.tile_uniforms(&origin);
    let models: Vec<(StreetModel, Vec<f32>)> =
        built.models.iter().map(|(model, items)| (model, items.iter().flat_map(pack_instance).collect())).collect();
    let mut assembly = Assembly { scene, kit, corner, origin, own, look: StreetLook::default() };
    assembly.add_surfaces(&mut built);
    assembly.add_signs(&mut built);
    for (model, items) in built.models.iter() {
        assembly.add_model(model, items);
    }
    let Assembly { look, .. } = assembly;
    let meshes = scene.meshes.claim_since(known);
    let drawn = DrawnTile { origin: corner, meshes, ..DrawnTile::default() };
    show_tile(scene, TileLayer::Detail, built.tile, drawn, !look.props.groups.is_empty());
    let loose = packed(built.loose.iter().map(|prop| [f64::from(prop.kind as u8), prop.at[0], prop.at[1], prop.yaw, prop.seed]));
    let cars = packed(built.parked_cars.iter().map(|car| [car.at[0], car.at[1], car.yaw, car.look]));
    TownStreet {
        index: built.tile,
        arrival,
        origin: corner,
        solid_cells: built.solid_cells,
        vases: built.vases.iter().map(|vase| vase.map(|number| f64::from(number as f32))).collect(),
        lawns: built.grass_mask,
        props: PropTile { index: built.tile, arrival, origin: corner, spots: spots(&loose), parked: ParkedCars::new(corner, &cars) },
        loose,
        seats: packed(built.seats),
        lights: packed(built.lights.iter().map(city::props::signs::FacadeLight::packed)),
        models,
        yards: built.yard_paths.into_iter().map(|path| Arc::new(yard(path, next_yard))).collect(),
        look,
    }
}

fn spots(loose: &[f32]) -> Vec<Spot> {
    let spot = |prop: &[f32; 5]| {
        let [code, x, y, yaw, seed] = prop.map(f64::from);
        Some(Spot { kind: SpotKind::from_code(code as u8)?, at: [x, y], yaw, seed })
    };
    loose.as_chunks::<5>().0.iter().filter_map(spot).collect()
}

/// Дорожка двора, похожая на дорогу города.
fn yard(path: city::tiles::YardPath, next: &mut u64) -> YardPath {
    *next += 1;
    let points = packed(path.points);
    YardPath { number: *next, road: Road { class: 4, width: f64::from(path.width as f32), points, ..Road::default() } }
}

impl Assembly<'_> {
    fn add_surface(&mut self, mesh: TileMesh, height: f64, uniforms: &Uniforms, options: &MaterialOptions) -> MeshKey {
        let geometry = self.scene.store.add_geometry(tile_geometry(mesh, self.corner, height));
        self.scene.add_mesh(geometry, SURFACE, uniforms, options)
    }

    fn add_surfaces(&mut self, built: &mut StreetTile) {
        let picture = add_ground_picture(&mut self.scene.store, 1024, std::mem::take(&mut built.ground_image));
        self.look.props.pictures.push(picture);
        let own = self.own.clone();
        if let Some(ground) = built.ground.take() {
            let textured = own.clone().with("uRas", Some(picture));
            let ground = self.add_surface(ground, 6.0, &textured, &unreflected(WET_GROUND_DEFINE));
            self.scene.meshes[ground].last_shadow_cascade = Some(1);
        }
        if let Some(mesh) = built.solids.take() {
            let split = mesh.split.clone();
            let street = self.kit.street_uniforms(self.corner);
            let solids = self.add_surface(mesh, 6.0, &street, &unreflected(""));
            self.limit(solids, YARD_REACH, false);
            self.scene.meshes[solids].last_shadow_cascade = Some(0);
            self.scene.meshes[solids].blocks = split.map(|split| Blocks {
                starts: split.block_starts.iter().map(|&start| start as usize).collect(),
                details: [0; 16],
                center: self.corner.map(|place| place + HALF),
                top: split.top,
            });
        }
        if let Some(snow) = built.snow.take() {
            let snow = self.add_surface(snow, 6.0, &own, &MaterialOptions { casts_shadow: false, ..unreflected("") });
            self.limit(snow, YARD_REACH, true);
            self.scene.meshes[snow].last_shadow_cascade = Some(0);
        }
        if let Some(decals) = built.decals.take() {
            let options = MaterialOptions {
                casts_shadow: false,
                is_transparent: true,
                depth_write: false,
                render_order: 2.0,
                ..unreflected(DECAL_DEFINE)
            };
            self.add_surface(decals, 6.0, &own, &options);
        }
    }

    fn add_signs(&mut self, built: &mut StreetTile) {
        let Some(signs) = built.signs.take() else { return };
        let picture = add_sign_picture(&mut self.scene.store, signs.image_height, signs.pixels);
        self.look.props.pictures.push(picture);
        let size = Vec2::new(f64::from(SIGN_WIDTH), f64::from(signs.image_height));
        let uniforms = self.own.clone().with("uRas", Some(picture)).with("uRasS", size);
        self.add_surface(signs.mesh, 8.0, &uniforms, &MaterialOptions { casts_shadow: false, ..unreflected("") });
    }

    fn limit(&mut self, key: MeshKey, reach: f64, is_snow: bool) {
        self.look.limited.push(LimitedMesh { key, reach, is_snow });
    }

    fn add_model(&mut self, model: StreetModel, items: &[Instance]) {
        let mut lists = InstanceLists::default();
        for numbers in items.iter().map(pack_instance) {
            lists.places.extend(&numbers[..4]);
            lists.params.extend(&numbers[4..]);
        }
        let close = PropModel::Street(model);
        if let Some((levels, defines)) = model_levels(model, self.scene.graphics.device.is_mobile) {
            let group = LevelGroup::new(levels, lists, &self.origin, self.corner).with_defines(defines);
            self.look.props.groups.push(group);
            return;
        }
        let options = unreflected("");
        let placing = Placing { origin: &self.origin, sphere: tile_sphere(self.corner, 8.0, 365.0), options: &options };
        let mesh = self.kit.add_still(self.scene, Shape::Model(close), lists, &placing);
        self.scene.meshes[mesh].last_shadow_cascade = Some(1);
        let reach = match model {
            StreetModel::Bench | StreetModel::Post(PostKind::CrossingSign) => 260.0,
            StreetModel::Playground | StreetModel::Swing => 300.0,
            _ => return,
        };
        self.limit(mesh, reach, false);
    }
}

/// Виды модели по расстоянию. `None`: вся плитка одной сеткой.
fn model_levels(model: StreetModel, is_mobile: bool) -> Option<(Vec<Level>, &'static str)> {
    let close = PropModel::Street(model);
    let balcony = |middle: f64, far: PropModel| {
        vec![Level::new(close, [if middle > 100.0 { 30.0 } else { 28.0 }, middle, 330.0], 1), Level::new(far, [165.0, 330.0, 331.0], 1)]
    };
    let statue =
        |shape| vec![Level { shape, reach: [40.0, 110.0, 240.0], last_shadow_cascade: 1 }, Level::new(close, [500.0, 900.0, 1300.0], 0)];
    Some(match model {
        StreetModel::IronBalcony => (balcony(90.0, PropModel::IronBalconyFar), ""),
        StreetModel::PanelBalcony => (balcony(110.0, PropModel::PanelBalconyFar), HOME_DEFINE),
        StreetModel::GlazedBalcony => (balcony(110.0, PropModel::GlazedBalconyFar), HOME_DEFINE),
        StreetModel::Statue => (statue(Shape::Statue), ""),
        StreetModel::Bust => (statue(Shape::Bust), ""),
        StreetModel::Trim(trim) => (vec![Level::new(close, trim_reach(trim), 0)], ""),
        _ if is_mobile => {
            let reach = if matches!(model, StreetModel::Bench | StreetModel::Post(PostKind::CrossingSign)) { 130.0 } else { 150.0 };
            (vec![Level::new(close, [reach, reach * 2.0, reach * 3.0], 0)], "")
        }
        _ => return None,
    })
}

fn trim_reach(trim: FacadeTrim) -> [f64; 3] {
    match trim {
        FacadeTrim::StraightPediment | FacadeTrim::TriangularPediment | FacadeTrim::CurvedPediment => [30.0, 75.0, 130.0],
        FacadeTrim::WindowSill => [22.0, 50.0, 90.0],
        FacadeTrim::Keystone => [22.0, 60.0, 100.0],
        FacadeTrim::Mascaron => [24.0, 70.0, 110.0],
    }
}
