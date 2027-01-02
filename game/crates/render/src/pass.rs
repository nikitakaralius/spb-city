use crate::occlusion::HorizonOcclusion;
use crate::shadows::ShadowSplit;
use crate::sight::Sides;
use gpu::scene::View;
use shared::math::{Sphere, Vec3};

/// Что рисует проход.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassKind {
    /// глубину от солнца в карту теней
    Shadow,
    /// мир, отражённый в воде или луже
    Mirror,
    /// картинку для игрока
    Main,
}

/// Какие предметы отбрасывают тень в этом проходе.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Casters {
    #[default]
    All,
    /// только то, что стоит на месте
    Still,
    Moving,
}

/// Один проход по сетке города.
pub struct Pass<'a> {
    pub kind: PassKind,
    pub view: &'a View,
    /// угол обзора по высоте в градусах: по нему пропускают то, что меньше точки
    pub fov: f64,
    /// глаз игрока: в отражении камера не там, где он
    pub eye: Vec3,
    /// карта теней: 0 ближняя, 2 дальняя
    pub cascade: usize,
    pub casters: Casters,
    /// низ отрезан косой плоскостью по воде
    pub has_water_cut: bool,
    /// рисовать только очередную часть карты теней
    pub split: Option<&'a mut ShadowSplit>,
}

impl<'a> Pass<'a> {
    pub fn main(view: &'a View, fov: f64) -> Self {
        Self {
            kind: PassKind::Main,
            view,
            fov,
            eye: view.world.position(),
            cascade: 0,
            casters: Casters::All,
            has_water_cut: false,
            split: None,
        }
    }

    pub fn mirror(view: &'a View, fov: f64, eye: Vec3) -> Self {
        Self { kind: PassKind::Mirror, eye, ..Self::main(view, fov) }
    }

    pub fn shadow(view: &'a View, cascade: usize) -> Self {
        Self { kind: PassKind::Shadow, cascade, ..Self::main(view, 0.) }
    }
}

/// Взгляд прохода: чем сетка проверяет, видно ли её.
pub struct PassLook<'a> {
    pub kind: PassKind,
    pub cascade: usize,
    pub sides: Sides,
    pub occlusion: &'a HorizonOcclusion,
}

impl PassLook<'_> {
    /// Виден ли предмет радиуса radius: он в поле зрения и не за домами. Координаты сцены.
    pub fn is_in_sight(&self, x: f64, y: f64, z: f64, radius: f64) -> bool {
        self.sides.see_sphere(&Sphere { center: Vec3::new(x, y, z), radius })
            && (self.kind == PassKind::Shadow
                || !self.occlusion.is_box_hidden([x - radius, -z - radius], [x + radius, -z + radius], y + radius))
    }

    /// Коробка за домами: от и до по x, по высоте, по z.
    pub(crate) fn is_hidden(&self, [min_x, max_x, _, max_y, min_z, max_z]: [f64; 6]) -> bool {
        self.occlusion.is_box_hidden([min_x, -max_z], [max_x, -min_z], max_y + 1.)
    }
}
