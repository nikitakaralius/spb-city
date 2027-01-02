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

#[derive(Default)]
struct Workshop {
    files: HashMap<String, Glb>,
}

impl Workshop {
    fn open(&self, file: &str) -> Result<&Glb, ModelError> {
        let missing = || ModelError::Read(file.to_owned(), std::io::ErrorKind::NotFound.into());
        self.files.get(file).ok_or_else(missing)
    }

    fn triangles(&self, piece: &Piece, bones: &Bones) -> Result<Vec<Triangle>, ModelError> {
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

    fn modules(&self, modules: &[(Part, Vec<Piece>)], bones: &Bones) -> Result<Vec<Triangle>, ModelError> {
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

    fn gun(&self, source: &GunSource) -> Result<GunModel, ModelError> {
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

/// Собирает модели по одной за раз: вся работа сразу задержала бы кадр.
pub struct GunAssembly {
    workshop: Workshop,
    shared: Vec<(Part, Vec<Piece>)>,
    /// ещё не собранные, следующее последним
    left: Vec<(WeaponName, GunSource)>,
    guns: IndexMap<WeaponName, GunModel>,
}

impl Default for GunAssembly {
    fn default() -> Self {
        // пистолет первым: значок модуля берут с первого оружия, куда он встаёт
        let mut names = WeaponName::ALL.to_vec();
        names.sort_by_key(|&name| name != WeaponName::Pistol);
        let left = names.into_iter().rev().map(|name| (name, gun_source(name))).collect();
        Self { workshop: Workshop::default(), shared: shared_modules(), left, guns: IndexMap::new() }
    }
}

impl GunAssembly {
    /// Имена нужных файлов из `client/models`, без расширения.
    pub fn files(&self) -> Vec<&'static str> {
        let own = self.left.iter().flat_map(|(_, source)| source.pieces.iter().chain(source.modules.iter().flat_map(|(_, pieces)| pieces)));
        let mut files: Vec<_> = own.chain(self.shared.iter().flat_map(|(_, pieces)| pieces)).map(|piece| piece.file).collect();
        files.sort_unstable();
        files.dedup();
        files
    }

    pub fn add(&mut self, file: &str, bytes: &[u8]) -> Result<(), ModelError> {
        let glb = Glb::parse(bytes).ok_or_else(|| ModelError::Broken(format!("Модель {file} не разобрать")))?;
        self.workshop.files.insert(file.to_owned(), glb);
        Ok(())
    }

    /// Собирает одно оружие, в конце общие модули. Все файлы уже должны быть здесь. Отдаёт модели, когда готовы все.
    pub fn step(&mut self) -> Result<Option<GunModels>, ModelError> {
        if let Some((name, source)) = self.left.pop() {
            self.guns.insert(name, self.workshop.gun(&source)?);
            return Ok(None);
        }
        let triangles = self.workshop.modules(&self.shared, &Bones::default())?;
        let shared = pack(&triangles, self.shared.iter().map(|(part, _)| *part), &[pieces::ACCENT, pieces::SHADE]);
        Ok(Some(GunModels { guns: std::mem::take(&mut self.guns), shared: Some(shared) }))
    }
}

/// Собирает все модели сразу. `read` читает файл по имени без расширения.
pub fn pack_guns(read: &dyn Fn(&str) -> std::io::Result<Vec<u8>>) -> Result<GunModels, ModelError> {
    let mut assembly = GunAssembly::default();
    for file in assembly.files() {
        assembly.add(file, &read(file).map_err(|error| ModelError::Read(file.to_owned(), error))?)?;
    }
    loop {
        if let Some(models) = assembly.step()? {
            return Ok(models);
        }
    }
}
