//! Собирает модели оружия из исходных файлов `client/models`.

mod glb;
mod guns;
mod pieces;
mod recipe;
mod slicing;

use std::collections::HashMap;

use indexmap::IndexMap;
use shared::js;
use shared::math::Vec3;

use super::packed::{GunModel, GunModels, Packed, SCALE};
use crate::weapon::names::{Part, WeaponName};
use glb::Glb;
use guns::gun_source;
use pieces::{HOLLOW, palette_color, shared_modules};
use recipe::{Bones, GunSource, Piece};
use slicing::sliced;

pub type Rgb = [f64; 3];

/// Почему модели не собрались.
#[derive(Debug)]
pub enum ModelError {
    Read(String, std::io::Error),
    Broken(String),
}

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(file, error) => write!(f, "Не прочитать модель {file}: {error}"),
            Self::Broken(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for ModelError {}

#[derive(Clone, Copy, Debug)]
struct Triangle {
    part: Part,
    color: Rgb,
    points: [Vec3; 3],
}

/// Читает файл по имени без расширения.
type ReadFile<'a> = &'a dyn Fn(&str) -> std::io::Result<Vec<u8>>;

struct Workshop<'a> {
    read: ReadFile<'a>,
    files: HashMap<&'static str, Glb>,
}

impl Workshop<'_> {
    fn open(&mut self, file: &'static str) -> Result<&Glb, ModelError> {
        if !self.files.contains_key(file) {
            let bytes = (self.read)(file).map_err(|error| ModelError::Read(file.to_owned(), error))?;
            let glb = Glb::parse(&bytes).ok_or_else(|| ModelError::Broken(format!("Модель {file} не разобрать")))?;
            self.files.insert(file, glb);
        }
        Ok(&self.files[file])
    }

    fn triangles(&mut self, piece: &Piece, bones: &Bones) -> Result<Vec<Triangle>, ModelError> {
        let glb = self.open(piece.file)?;
        let mut triangles = Vec::new();
        for primitive in &glb.primitives {
            if let Some(owner) = primitive.owner.as_deref().filter(|owner| !owner.is_empty())
                && !piece.only.as_ref().map_or_else(|| bones.keeps(owner), |only| only.contains(&owner))
            {
                continue;
            }
            let material = primitive.material.as_str();
            let own = piece.color(material);
            if own.is_none() && HOLLOW.contains(&material) {
                continue;
            }
            let painted = own
                .or_else(|| palette_color(material))
                .or(primitive.base_color)
                .ok_or_else(|| ModelError::Broken(format!("Нет цвета для материала {material}")))?;
            let points: Vec<Vec3> = primitive.points.iter().map(|&point| piece.place(point)).collect();
            for corners in primitive.order.as_chunks::<3>().0 {
                let Some(part) = piece.part_of(primitive.bone_of(corners[0]), bones) else { continue };
                let points = [corners[0], corners[1], corners[2]].map(|index| points[index as usize]);
                if piece.drops_dot && is_painted_dot(points) {
                    continue;
                }
                let color = piece.color(&format!("{}/{material}", part.key())).unwrap_or(painted);
                triangles.push(Triangle { part, color, points });
            }
        }
        Ok(triangles)
    }

    fn modules(&mut self, modules: &[(Part, Vec<Piece>)], bones: &Bones) -> Result<Vec<Triangle>, ModelError> {
        let everything = Bones::default();
        let mut all = Vec::new();
        for (part, pieces) in modules {
            for piece in pieces {
                let whole = Piece { part: Some(*part), ..piece.clone() };
                let own = self.triangles(&whole, if piece.only.is_some() { &everything } else { bones })?;
                if own.is_empty() {
                    return Err(ModelError::Broken(format!("Пустая деталь {} из {}", part.key(), piece.file)));
                }
                all.extend(if let Some(range) = piece.slice { sliced(&own, range, false) } else { own });
            }
        }
        Ok(all)
    }

    fn gun(&mut self, source: &GunSource) -> Result<GunModel, ModelError> {
        let GunSource { bones, pieces, trim, modules } = source;
        let mut body = Vec::new();
        for piece in pieces {
            body.extend(self.triangles(piece, bones)?);
        }
        if let Some([from, to]) = *trim {
            let of = |part: Part| body.iter().filter(|one| one.part == part).copied().collect::<Vec<_>>();
            let rest = body.iter().filter(|one| one.part != Part::Frame && one.part != Part::Slide).copied();
            body = [sliced(&of(Part::Frame), [from, to], true), sliced(&of(Part::Slide), [from, pieces::TAIL], false), rest.collect()]
                .concat();
        }
        body.extend(self.modules(modules, bones)?);
        let names = [Part::Frame, Part::Slide, Part::Magazine];
        let Packed { palette, mut parts } = pack(&body, names.into_iter().chain(modules.iter().map(|(part, _)| *part)), &[]);
        let own = parts.split_off(names.len());
        Ok(GunModel { modules: Packed { palette: palette.clone(), parts: own }, body: Packed { palette, parts } })
    }
}

fn is_painted_dot(points: [Vec3; 3]) -> bool {
    points.iter().all(|point| point.x.abs() < 0.0055 && point.y > 0.017 && point.y < 0.037)
}

/// `first`: цвета, у которых номер в палитре постоянный.
fn pack(triangles: &[Triangle], names: impl Iterator<Item = Part>, first: &[Rgb]) -> Packed {
    let mut palette = first.to_vec();
    let mut parts: IndexMap<Part, Vec<i16>> = names.map(|name| (name, Vec::new())).collect();
    for Triangle { part, color, points } in triangles {
        let index = palette.iter().position(|one| one == color).unwrap_or_else(|| {
            palette.push(*color);
            palette.len() - 1
        });
        if let Some(values) = parts.get_mut(part) {
            values.push(index as i16);
            values.extend(points.iter().flat_map(|point| point.to_array()).map(|value| js::to_i16(js::round(value * SCALE))));
        }
    }
    Packed { palette, parts }
}

/// Собирает все модели. `read` отдаёт файл из `client/models` по имени без `.glb`.
pub fn pack_guns(read: ReadFile) -> Result<GunModels, ModelError> {
    let mut workshop = Workshop { read, files: HashMap::new() };
    // пистолет первым: значок модуля берут с первого оружия, куда он встаёт
    let mut names = WeaponName::ALL.to_vec();
    names.sort_by_key(|&name| name != WeaponName::Pistol);
    let guns = names.into_iter().map(|name| Ok((name, workshop.gun(&gun_source(name))?))).collect::<Result<_, ModelError>>()?;
    let modules = shared_modules();
    let triangles = workshop.modules(&modules, &Bones::default())?;
    let shared = pack(&triangles, modules.iter().map(|(part, _)| *part), &[pieces::ACCENT, pieces::SHADE]);
    Ok(GunModels { guns, shared: Some(shared) })
}
