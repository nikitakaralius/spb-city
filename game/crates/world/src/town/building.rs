use std::cell::OnceCell;

use city::geometry::houses::{Dormer, RoofItem};
use city::props::{Lamp, LampKind};
use city::tiles::{BuildingTile, Parapet, SizeSplit, TileMesh, WallSet};
use gpu::scene::{Buffer, Geometry, Uniform, Uniforms};
use gpu::shaders::engine::page::shaders::far_lite::{FAR_DETAIL_FRAG, FAR_DETAIL_VERT, FAR_FACADE_FRAG, FAR_FACADE_VERT};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use gpu::shaders::engine::page::shaders::{WALL_FRAG, WALL_VERT};
use render::materials::{LITE_DEFINE, MaterialOptions, ShaderText, WET_GROUND_DEFINE};
use render::meshes::{DrawParts, MeshKey};
use render::scene::Scene;
use render::tiles::{DrawnTile, TileLayer};
use shared::city::{TILE_SIZE, hash01};
use shared::js;

use super::kit::{Placing, Shape, TownKit, add_ground_picture, owned, tile_geometry, tile_sphere, unreflected};
use super::levels::{Level, LevelGroup};
use super::near_cornices::{NearCornices, blank_walls, wall_attributes};
use super::tile::{RoofMesh, RoofObstacle, TileLook, TownTile, show_tile, tile_origin};
use super::{TileGuest, WallShader};
use crate::physics::loose::EmbankmentWall;
use crate::props::{InstanceLists, PropModel, place_parapet_posts};

const HALF: f64 = TILE_SIZE / 2.0;
const WALL: (ShaderText, ShaderText) = (WALL_VERT, WALL_FRAG);
pub(super) const SURFACE: (ShaderText, ShaderText) = (GENERIC_VERT, GENERIC_FRAG);
/// Дальше этого сетки плитки в зеркале не видны.
const REFLECTION_DISTANCE: f64 = 5000.0;
const ROOF_REFLECTION: f64 = 900.0;
/// Середина города: здесь земля не сливается с крышами.
const CENTER_REACH: f64 = 430.0;

/// Что плитка отдаёт столкновениям.
#[derive(Debug)]
pub(super) struct Barriers {
    pub parapets: Vec<EmbankmentWall>,
    pub fences: Vec<[f64; 5]>,
}

fn round(number: f64) -> f64 {
    f64::from(number as f32)
}

/// Собирает дальнюю плитку: фасады, крыши, земля, фонари, трубы.
struct Assembly<'a> {
    scene: &'a mut Scene,
    kit: &'a mut TownKit,
    index: usize,
    corner: [f64; 2],
    origin: Uniform,
    own: Uniforms,
    look: TileLook,
}

pub(super) fn assemble(
    scene: &mut Scene,
    kit: &mut TownKit,
    guest: &mut dyn TileGuest,
    shader: WallShader,
    built: BuildingTile,
    arrival: u64,
) -> (TownTile, Barriers) {
    let known = scene.meshes.loose().len();
    let origin = tile_origin(built.origin);
    let own = kit.tile_uniforms(&origin);
    let parapets: Vec<f32> = built.parapets.iter().flat_map(pack_parapet).collect();
    let mut tile = TownTile {
        index: built.tile,
        arrival,
        origin: built.origin,
        top: built.top,
        lamps: built.lamps.iter().flat_map(pack_lamp).collect(),
        water_stairs: built.water_stairs.iter().flat_map(|stairs| [stairs.at, stairs.normal].concat()).map(|v| v as f32).collect(),
        plants: built.plants,
        obstacles: Vec::new(),
        roofs: built.mesh.as_ref().filter(|_| built.building_index_count > 0).map(|mesh| {
            let start = built.sizes.ground_details_end;
            RoofMesh {
                positions: mesh.positions.clone(),
                normals: mesh.normals.clone(),
                indices: mesh.indices[start..(start + built.building_index_count).min(mesh.indices.len())].to_vec(),
            }
        }),
        shape: OnceCell::new(),
        look: TileLook::default(),
    };
    let mut assembly = Assembly { scene, kit, index: built.tile, corner: built.origin, origin, own, look: TileLook::default() };
    assembly.add_walls(shader, built.walls, built.cornices, built.top);
    let parts = draw_parts(built.index_count, &built.sizes, built.roof_caps.map(|caps| caps.start));
    assembly.add_ground(built.mesh, built.land, built.ground_image, built.top, parts);
    guest.settle(assembly.scene, &tile);
    assembly.add_lamps(&tile.lamps);
    assembly.add_posts(&parapets);
    assembly.add_dormers(&built.dormers, &mut tile.obstacles);
    assembly.add_chimneys(&built.roof_items, &mut tile.obstacles);
    let Assembly { look, .. } = assembly;
    let meshes = scene.meshes.claim_since(known);
    for &key in &meshes {
        let mesh = &mut scene.meshes[key];
        if mesh.reflection_distance.is_infinite() {
            mesh.reflection_distance = REFLECTION_DISTANCE;
        }
    }
    let drawn = DrawnTile { origin: built.origin, top: built.top, meshes, wall: look.wall, ..DrawnTile::default() };
    show_tile(scene, TileLayer::City, built.tile, drawn, !look.props.groups.is_empty());
    let fences = built.fences.iter().map(|fence| [fence.from[0], fence.from[1], fence.to[0], fence.to[1], fence.top].map(round));
    (TownTile { look, ..tile }, Barriers { parapets: EmbankmentWall::unpack(&parapets), fences: fences.collect() })
}

fn pack_parapet(Parapet { from, to, thickness, height, normal }: &Parapet) -> [f32; 8] {
    [from[0], from[1], to[0], to[1], *thickness, *height, normal[0], normal[1]].map(|number| number as f32)
}

fn pack_lamp(lamp: &Lamp) -> [f32; 5] {
    [lamp.at[0], lamp.at[1], lamp.at[2], lamp.packed_angle(), f64::from(lamp.kind as u8)].map(|number| number as f32)
}

fn draw_parts(end: usize, sizes: &SizeSplit, compact_end: Option<usize>) -> DrawParts {
    DrawParts { end, middle_start: sizes.tiny_end, far_start: sizes.small_end, compact_end }
}

fn lists_of(rows: &[([f64; 4], [f64; 4])]) -> InstanceLists {
    let mut lists = InstanceLists::default();
    rows.iter().for_each(|&(place, params)| lists.push(place, params));
    lists
}

impl Assembly<'_> {
    fn acquire(&mut self, shaders: (ShaderText, ShaderText), uniforms: &Uniforms, defines: &str) -> gpu::scene::MaterialKey {
        let Scene { store, materials, .. } = &mut *self.scene;
        materials.acquire(store, shaders.0, shaders.1, uniforms, &MaterialOptions::with_defines(defines))
    }

    fn add_wall_mesh(&mut self, set: WallSet, index: &Buffer, count: usize, top: f64, defines: &str) -> MeshKey {
        let mut geometry = Geometry::new();
        for (name, attribute) in wall_attributes(set) {
            geometry.set(name, owned(attribute));
        }
        geometry.set_index(Some(index.clone()));
        geometry.instances = Some(count);
        geometry.sphere = tile_sphere(self.corner, top / 2.0, 430.0 + top / 2.0);
        let geometry = self.scene.store.add_geometry(geometry);
        self.scene.add_mesh(geometry, WALL, &Uniforms::new().with_shared("uO", &self.origin), &MaterialOptions::with_defines(defines))
    }

    fn add_walls(&mut self, shader: WallShader, walls: WallSet, cornices: WallSet, top: f64) {
        let count = walls.count();
        if count == 0 {
            return;
        }
        let device = self.scene.graphics.device;
        let index = self.kit.wall_index.clone();
        let wall = self.add_wall_mesh(walls, &index, count, top, shader.defines());
        self.look.wall = Some(wall);
        if shader.is_full() {
            self.scene.meshes[wall].alternate = Some(self.acquire(WALL, &Uniforms::new(), LITE_DEFINE));
        }
        if device.is_integrated {
            self.scene.meshes[wall].far = Some(self.acquire((FAR_FACADE_VERT, FAR_FACADE_FRAG), &Uniforms::new(), ""));
        }
        let count = cornices.count();
        if count == 0 {
            return;
        }
        let index = self.kit.cornice_index.clone();
        let is_near_only = device.is_mobile || device.is_integrated;
        let cornice = if is_near_only {
            let cornice = self.add_wall_mesh(blank_walls(), &index, 0, top, "#define CORN\n");
            self.look.near_cornices = Some(NearCornices::new(cornice, cornices));
            cornice
        } else {
            self.add_wall_mesh(cornices, &index, count, top, "#define CORN\n")
        };
        self.scene.meshes[cornice].last_shadow_cascade = Some(if is_near_only { 0 } else { 1 });
        self.look.cornice = Some(cornice);
    }

    /// Крыши с землёй и суша под ними.
    fn add_ground(&mut self, roof: Option<TileMesh>, land: Option<TileMesh>, image: Vec<u16>, top: f64, parts: DrawParts) {
        let is_integrated = self.scene.graphics.device.is_integrated;
        let corner = self.corner;
        let roof = roof.map(|mesh| {
            let geometry = self.scene.store.add_geometry(tile_geometry(mesh, corner, top));
            let roof = self.scene.add_mesh(geometry, SURFACE, &self.own, &MaterialOptions::default());
            self.scene.meshes[roof].parts = Some(parts);
            self.scene.meshes[roof].reflection_distance = ROOF_REFLECTION;
            roof
        });
        let picture = add_ground_picture(&mut self.scene.store, 256, image);
        self.look.props.pictures.push(picture);
        let textured = self.own.clone().with("uRas", Some(picture));
        let far = (FAR_DETAIL_VERT, FAR_DETAIL_FRAG);
        if let Some(mesh) = land {
            let geometry = self.scene.store.add_geometry(tile_geometry(mesh, corner, 1.0));
            let options = MaterialOptions { casts_shadow: false, ..unreflected(WET_GROUND_DEFINE) };
            let land = self.scene.add_mesh(geometry, SURFACE, &textured, &options);
            let is_outside = corner.iter().any(|place| (place + HALF).abs() > CENTER_REACH);
            if let Some(roof) = roof.filter(|_| is_outside) {
                self.scene.meshes[roof].alternate = Some(self.acquire(SURFACE, &textured, ""));
            }
            if is_integrated {
                self.scene.meshes[land].is_ground = true;
                self.scene.meshes[land].far = Some(self.acquire(far, &textured, ""));
            }
            self.look.land = Some(land);
        }
        if let Some(roof) = roof {
            if is_integrated {
                self.scene.meshes[roof].far = Some(self.acquire(far, &textured, ""));
            }
            self.look.roof = Some(roof);
        }
    }

    /// Предметы, которые видны и вдали.
    fn add_levels(&mut self, levels: Vec<Level>, lists: InstanceLists) -> LevelGroup {
        LevelGroup::new(levels, lists, &self.origin, self.corner)
    }

    /// Предметы одной сеткой, которую прячут целиком.
    fn add_still(&mut self, model: PropModel, lists: InstanceLists, height: f64, radius: f64, options: &MaterialOptions) -> MeshKey {
        let placing = Placing { origin: &self.origin, sphere: tile_sphere(self.corner, height, radius), options };
        self.kit.add_still(self.scene, Shape::Model(model), lists, &placing)
    }

    fn add_lamps(&mut self, packed: &[f32]) {
        let mut kinds: [Vec<([f64; 4], [f64; 4])>; 4] = Default::default();
        for (number, lamp) in packed.as_chunks::<5>().0.iter().enumerate() {
            let [x, y, z, angle, kind] = lamp.map(f64::from);
            kinds[kind as usize].push(([x, y, z, angle], [1.0, 1.0, 1.0, hash01(number as f64, self.index as f64)]));
        }
        let is_mobile = self.scene.graphics.device.is_mobile;
        for (kind, model, far) in [
            (LampKind::Central, PropModel::OldLamp, Some(PropModel::OldLampFar)),
            (LampKind::Outer, PropModel::ModernLamp, is_mobile.then_some(PropModel::ModernLamp)),
            (LampKind::Ornate, PropModel::NevskyLamp, Some(PropModel::NevskyLampFar)),
        ] {
            let lists = lists_of(&kinds[kind as usize]);
            if lists.is_empty() {
                continue;
            }
            if let Some(far) = far {
                let middle = if far == model { 340.0 } else { 520.0 };
                let levels = vec![Level::new(model, [40.0, 110.0, 300.0], 0), Level::new(far, [middle, 900.0, 901.0], 0)];
                let group = self.add_levels(levels, lists).of_lamps();
                self.look.props.groups.push(group);
            } else {
                let mesh = self.add_still(model, lists, 5.0, 370.0, &unreflected(""));
                self.scene.meshes[mesh].last_shadow_cascade = Some(0);
                self.look.short_range.push(mesh);
            }
        }
    }

    fn add_posts(&mut self, parapets: &[f32]) {
        let posts = place_parapet_posts(self.corner, parapets);
        if posts.is_empty() {
            return;
        }
        let levels =
            vec![Level::new(PropModel::ParapetPost, [0.0, 45.0, 80.0], 0), Level::new(PropModel::ParapetPostFar, [180.0, 260.0, 420.0], 0)];
        let group = self.add_levels(levels, posts);
        self.look.props.groups.push(group);
    }

    /// Слуховые окна и антенны.
    fn add_dormers(&mut self, dormers: &[Dormer], obstacles: &mut Vec<RoofObstacle>) {
        let mut kinds: [Vec<([f64; 4], [f64; 4])>; 2] = Default::default();
        for dormer in dormers {
            let ([x, y, z], angle) = (dormer.at.map(round), round(dormer.angle));
            kinds[usize::from(dormer.is_antenna)].push(([x, y, z, angle], [1.0, 1.0, 1.0, hash01(x * 7.0, z * 7.0)]));
            obstacles.push(if dormer.is_antenna {
                RoofObstacle { at: [x, z], angle, half: [0.12, 0.12], top: y + 3.4 }
            } else {
                RoofObstacle { at: [x - js::sin(angle) * 0.75, z - js::cos(angle) * 0.75], angle, half: [0.8, 0.9], top: y + 1.2 }
            });
        }
        for (rows, model, reach) in [(&kinds[0], PropModel::Dormer, 260.0), (&kinds[1], PropModel::Antenna, 170.0)] {
            if rows.is_empty() {
                continue;
            }
            if self.scene.graphics.device.is_mobile {
                let group = self.add_levels(vec![Level::new(model, [reach, 900.0, 900.0], -1)], lists_of(rows));
                self.look.props.groups.push(group);
            } else {
                let mesh = self.add_still(model, lists_of(rows), 15.0, 400.0, &unreflected(""));
                self.scene.meshes[mesh].last_shadow_cascade = Some(1);
                self.look.short_range.push(mesh);
            }
        }
    }

    fn add_chimneys(&mut self, items: &[RoofItem], obstacles: &mut Vec<RoofObstacle>) {
        if items.is_empty() {
            return;
        }
        let rows: Vec<_> = items.iter().map(|item| chimney(item, obstacles)).collect();
        if self.scene.graphics.device.is_mobile {
            let group = self.add_levels(vec![Level::new(PropModel::Chimney, [420.0, 1600.0, 2500.0], -1)], lists_of(&rows));
            self.look.props.groups.push(group);
            return;
        }
        let chimneys = self.add_still(PropModel::Chimney, lists_of(&rows), 15.0, 400.0, &MaterialOptions::default());
        let mesh = &mut self.scene.meshes[chimneys];
        mesh.last_shadow_cascade = Some(1);
        mesh.reflection_distance = 800.0;
        self.look.chimneys = Some(chimneys);
    }
}

/// Место и размеры трубы, шахты лифта или вытяжки.
fn chimney(item: &RoofItem, obstacles: &mut Vec<RoofObstacle>) -> ([f64; 4], [f64; 4]) {
    let ([x, y, z], packed) = (item.at.map(round), round(item.packed()));
    let kind = js::round(packed);
    let angle = (packed - kind) * 20.0;
    let jitter = hash01(x * 9.0, z * 9.0);
    let (is_shaft, is_vent) = (kind == 4.0 || kind == 5.0, kind > 5.0);
    let [width, height, depth] = if is_shaft {
        [4.0 + jitter * 3.0, 2.4 + jitter, 3.2 + jitter * 2.0]
    } else if is_vent {
        [1.7, 1.3 + jitter * 0.5, 0.8]
    } else {
        [if kind == 1.0 { 1.9 } else { 0.9 }, 1.5 + jitter * 1.2, 0.7]
    };
    let shade = match kind as i32 {
        5 | 6 => 0.97,
        4 => 0.9,
        _ => jitter * 0.8,
    };
    obstacles.push(RoofObstacle { at: [x, z], angle, half: [width / 2.0 + 0.28, depth / 2.0 + 0.28], top: y + height * 1.08 });
    ([x, y, z, angle], [width, height, depth, shade])
}
