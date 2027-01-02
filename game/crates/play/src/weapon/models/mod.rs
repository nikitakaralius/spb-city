//! Сетки оружия, модулей и ящиков. Собираются при запуске из `client/models`.

mod boxes;
mod guns;
mod hands;
mod mesh;
mod modules;
mod packed;
mod source;

use std::path::Path;

pub use boxes::{build_bag, build_crate, build_medkit, build_module_crate, lay_on_crate};
pub use guns::build_gun;
pub use mesh::{Bar, Mesh, MeshBuilder, MeshParts, Rgb, Vertex};
pub use modules::{module_mesh, some_modules};
pub use packed::{GunModel, GunModels, Packed, SCALE};
pub use source::{GunAssembly, ModelError, pack_guns};

use crate::weapon::crates::CrateKind;
use crate::weapon::modules::{find_options, rack, standard_magazine, standard_parts};
use crate::weapon::names::{Find, Part, WeaponName};

/// Модуль сам по себе, для значка. `behind`: показывать со спины.
pub struct Pictured {
    pub mesh: Mesh,
    pub behind: bool,
}

impl GunModels {
    /// Читает `.glb` из папки `client/models`.
    pub fn load(folder: &Path) -> Result<Self, ModelError> {
        pack_guns(&|name| std::fs::read(folder.join(format!("{name}.glb"))))
    }

    /// Оружие в руках со всеми сменными модулями.
    pub fn parts(&self, name: WeaponName) -> MeshParts {
        build_gun(name, &self.guns[&name], self.shared.as_ref())
    }

    /// Ящик, на крышке которого лежит то, что внутри.
    pub fn crate_mesh(&self, kind: CrateKind) -> Mesh {
        match kind {
            CrateKind::Medkit => build_medkit(),
            CrateKind::Module => [build_module_crate(), lay_on_crate(&some_modules(self.shared.as_ref()))].concat(),
            CrateKind::Weapon(name) => [build_crate(), lay_on_crate(&self.found(name))].concat(),
        }
    }

    /// Оружие без рук с модулями, с которыми его находят.
    fn found(&self, name: WeaponName) -> Mesh {
        let gun = &self.guns[&name];
        let bare = gun.body.unpack();
        let module = |part: Part| module_mesh(name, gun, self.shared.as_ref(), &bare[&Part::Magazine], part);
        let mut mesh = Mesh::new();
        for (&part, own) in &bare {
            let other = match standard_magazine(name) {
                magazine if part == Part::Magazine && magazine != Part::Magazine => module(magazine),
                _ => None,
            };
            mesh.extend(other.as_ref().unwrap_or(own));
        }
        let parts = standard_parts(name).into_iter().filter(|&part| part != Part::Magazine);
        mesh.extend(parts.filter_map(|part| if part == Part::Irons { gun.modules.unpack_part(part) } else { module(part) }).flatten());
        mesh
    }

    /// Модуль с первого оружия, куда он встаёт.
    pub fn picture(&self, find: Find) -> Option<Pictured> {
        let (name, option, part) = self.guns.keys().find_map(|&name| {
            let others = rack(name).values().flat_map(|row| row.options.iter().skip(1));
            others.filter(|option| find_options(find).contains(&option.name)).find_map(|option| Some((name, option, option.part.detail()?)))
        })?;
        let gun = &self.guns[&name];
        let magazine = gun.body.unpack_part(Part::Magazine)?;
        let mesh = if part == Part::Magazine { Some(magazine) } else { module_mesh(name, gun, self.shared.as_ref(), &magazine, part) };
        Some(Pictured { mesh: mesh?, behind: option.behind })
    }
}
