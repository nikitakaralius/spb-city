//! Что рисовать: те же правила расстояний и поля зрения, что у игры на слабом компьютере.

use crate::city::{City, Mesh, Role, Tile};
use crate::geometry::Part;
use crate::view::Frustum;
use glam::{DVec2, Vec3};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub enum Material {
    Wall,
    WallFar,
    Cornice,
    Surface,
    SurfaceFar,
    Instanced,
    Ground,
    Decal,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pass {
    Main,
    Shadow(usize),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Draw {
    pub material: Material,
    pub group: u32,
    /// место сетки в списке частей
    pub part: usize,
    pub indices: Range<u32>,
    pub base_vertex: i32,
    pub instances: Range<u32>,
    order: u32,
}

impl Draw {
    pub fn triangles(&self) -> u32 {
        (self.indices.end - self.indices.start) / 3 * (self.instances.end - self.instances.start)
    }
}

/// Где стоит смотрящий, в метрах города.
#[derive(Clone, Copy)]
pub struct Viewer {
    pub place: DVec2,
    pub height: f32,
    pub screen_height: f32,
}

const FAR_MATERIAL: f32 = 260.;
const PREPASS: f32 = 500.;
const DETAIL_RADIUS: f64 = 500.;

fn gap(center: DVec2, place: DVec2, half: f64, up: f32) -> f32 {
    let side = ((center - place).abs() - half).max(DVec2::ZERO);
    DVec2::new(side.length(), up.into()).length() as f32
}

pub struct Chooser<'a> {
    pub city: &'a City,
    pub parts: &'a [Part],
    /// карнизы рядом со смотрящим: отобранный участок для каждой сетки
    pub cornices: &'a [Range<u32>],
    /// сугробы лежат только зимой
    pub is_winter: bool,
}

impl Chooser<'_> {
    fn shows_details(&self, tile: u32, viewer: &Viewer) -> bool {
        let Some(tile) = self.city.header.tiles.iter().find(|other| other.detail && other.index == tile) else {
            return false;
        };
        (tile.center() - viewer.place).abs().max_element() < DETAIL_RADIUS
    }

    pub fn choose(&self, viewer: &Viewer, frustum: &Frustum, pass: Pass) -> Vec<Draw> {
        let mut draws = Vec::new();
        for tile in &self.city.header.tiles {
            let [x, y, z, half_height] = tile.bounds;
            let sees = |half: f32| frustum.sees(Vec3::new(x, y, z), Vec3::new(half, half_height, half));
            let has_details = self.shows_details(tile.index, viewer);
            if (tile.detail && !has_details) || !sees(312.) {
                continue;
            }
            let near = sees(264.);
            let meshes = self.parts.iter().map(|part| (part, &self.city.header.meshes[part.mesh]));
            for (part, mesh) in meshes.filter(|(_, mesh)| mesh.tile == tile.index && mesh.detail == tile.detail) {
                self.add(&mut draws, Candidate { part, mesh, tile, has_details, near }, viewer, frustum, pass);
            }
        }
        draws.sort_by_key(|draw| (draw.material, draw.order));
        draws
    }

    fn add(&self, draws: &mut Vec<Draw>, candidate: Candidate, viewer: &Viewer, frustum: &Frustum, pass: Pass) {
        let Candidate { part, mesh, tile, has_details, near } = candidate;
        if let Pass::Shadow(cascade) = pass
            && mesh.casts_in < cascade as i32
        {
            return;
        }
        let above = (viewer.height - 30.).max(0.);
        let distance =
            if tile.detail { gap(tile.center(), viewer.place, 250., 0.) + 1. } else { gap(tile.center(), viewer.place, 250., above * 0.8) };
        let is_merged = mesh.can_merge && !has_details && distance > 200.;
        let mut push = |material, indices: Range<u32>, instances: Range<u32>| {
            if indices.is_empty() || instances.is_empty() {
                return;
            }
            let (start, order) = (part.indices.start, (distance * 50.) as u32);
            let indices = start + indices.start..start + indices.end;
            draws.push(Draw { material, group: part.group, part: part.number, indices, base_vertex: part.base_vertex, instances, order });
        };
        let whole = 0..part.indices.end - part.indices.start;
        let is_far = pass == Pass::Main && distance > FAR_MATERIAL;
        let all = part.instances.clone();
        match mesh.role {
            Role::Wall => push(if is_far { Material::WallFar } else { Material::Wall }, whole, all),
            Role::Cornice => push(Material::Cornice, whole, self.cornices[part.mesh].clone()),
            Role::Roof => {
                let indices = roof_range(mesh, whole.end, distance, is_merged, viewer, pass);
                push(if is_far { Material::SurfaceFar } else { Material::Surface }, indices, all);
            }
            Role::Land => {
                let is_hidden = has_details
                    || self.parts.iter().any(|other| {
                        let roof = &self.city.header.meshes[other.mesh];
                        roof.role == Role::Roof && roof.tile == mesh.tile && roof.can_merge && distance > 200.
                    });
                if !is_hidden {
                    push(if is_far { Material::SurfaceFar } else { Material::Ground }, whole, all);
                }
            }
            Role::Chimneys if near && distance < 380. => push(Material::Instanced, whole, all),
            Role::Short if near && distance < 180. => push(Material::Instanced, whole, all),
            Role::Props if near => {
                let limit = mesh.visible * 0.28;
                if limit == 0. || gap(tile.center(), viewer.place, 250., above) < limit {
                    push(Material::Instanced, whole, all);
                }
            }
            Role::Blocks => {
                for indices in near_blocks(mesh, tile, viewer, above, frustum) {
                    push(Material::Surface, indices, all.clone());
                }
            }
            Role::Snow if near && self.is_winter && gap(tile.center(), viewer.place, 250., above) < mesh.visible * 0.28 => {
                push(Material::Surface, whole, all);
            }
            Role::Sign => push(Material::Surface, whole, all),
            Role::Floor => push(Material::Ground, whole, all),
            Role::Decal => push(Material::Decal, whole, all),
            _ => {}
        }
    }

    /// Ближние стены: их глубину рисуют первой.
    pub fn prepass(&self, draws: &[Draw]) -> Vec<Draw> {
        let walls = draws.iter().filter(|draw| matches!(draw.material, Material::Wall | Material::WallFar));
        walls.filter(|draw| draw.order as f32 <= PREPASS * 50.).cloned().collect()
    }
}

struct Candidate<'a> {
    part: &'a Part,
    mesh: &'a Mesh,
    tile: &'a Tile,
    has_details: bool,
    /// квартал виден целиком, а не краем с запасом
    near: bool,
}

/// Издали с крыш пропадают мелочи: они лежат в начале списка.
fn roof_range(mesh: &Mesh, whole: u32, distance: f32, is_merged: bool, viewer: &Viewer, pass: Pass) -> Range<u32> {
    let simple = (if viewer.height > 30. { 320. } else { 190. }) * (viewer.screen_height / 900.).clamp(1., 2.);
    match pass {
        Pass::Shadow(cascade) => (if cascade > 1 && !is_merged { mesh.far } else { 0 })..mesh.end.unwrap_or(whole),
        Pass::Main => {
            let end = if is_merged { mesh.merged.unwrap_or(whole) } else { mesh.end.unwrap_or(whole) };
            let start = if distance > simple * 1.5 {
                mesh.far
            } else if distance > simple {
                mesh.mid
            } else {
                0
            };
            start..end.max(start)
        }
    }
}

fn near_blocks(mesh: &Mesh, tile: &Tile, viewer: &Viewer, above: f32, frustum: &Frustum) -> Vec<Range<u32>> {
    let starts = mesh.blocks.as_deref().unwrap_or_default();
    let half_height = mesh.top.unwrap_or(0.) / 2. + 1.;
    let mut ranges: Vec<Range<u32>> = Vec::new();
    for block in 0..16.min(starts.len().saturating_sub(1)) {
        let step = DVec2::new((block % 4) as f64 * 125. - 187.5, 187.5 - (block / 4) as f64 * 125.);
        let center = tile.center() + step;
        let bounds = Vec3::new(center.x as f32, half_height, -center.y as f32);
        let indices = starts[block]..starts[block + 1];
        if indices.is_empty() || gap(center, viewer.place, 62.5, above) > 95. || !frustum.sees(bounds, Vec3::new(68., half_height, 68.)) {
            continue;
        }
        match ranges.last_mut() {
            Some(last) if last.end == indices.start => last.end = indices.end,
            _ => ranges.push(indices),
        }
    }
    ranges
}
