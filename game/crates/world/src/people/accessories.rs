mod backpack;
mod bag;
mod dog;
mod hand_held;
mod head_and_neck;
mod wheeled;

use shared::js::min;

use super::body::outfit::{Bag, BodyOptions, Dog, Glasses, Scarf};
use super::body::torso_shape::torso_ellipse;
use super::mesh_builder::{Bones, PersonMesh};

const TORSO_BONES: Bones = [1.0, 1.0, 0.0];
const RIGHT_HAND_BONES: Bones = [21.0, 21.0, 0.0];
const ROLLING_BONES: Bones = [13.0, 13.0, 0.0];

/// Вещь с номером, по которому толпа прячет её у тех, у кого вещи нет.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Thing {
    Glasses = 1,
    Scarf,
    Headphones,
    Umbrella,
    Phone,
    Backpack,
    Bag,
    Camera,
    DeliveryBox,
    Cart,
    Pram,
    Dog,
    Hat,
    LongHair,
    Coat,
    Stick,
    Rod,
}

impl Thing {
    /// Бит вещи в маске видимых частей.
    pub const fn bit(self) -> u32 {
        1 << self as u8
    }
}

/// Высота одежды на груди: на неё ложатся ремни и камера.
fn chest_z(person: &BodyOptions, x: f64, y: f64, margin: f64) -> f64 {
    let [half_width, half_depth, center] = torso_ellipse(person, y);
    let thickness = person.wear.thickness();
    let ratio = min(0.94, x.abs() / (half_width + thickness));
    half_depth + (center + thickness) * (1.0 - ratio * ratio).sqrt() + margin
}

/// Очки, шарф, сумки, зонт, тележка, коляска, собака, удочка.
pub fn add_accessories(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool) {
    let mut add = |has: bool, thing: Thing, build: &dyn Fn(&mut PersonMesh)| {
        if has {
            mesh.part = if person.is_for_crowd { thing as u8 } else { 0 };
            build(mesh);
            mesh.part = 0;
        }
    };
    add(person.glasses != Glasses::None, Thing::Glasses, &|mesh| {
        head_and_neck::add_glasses(mesh, person.glasses == Glasses::Dark, is_low_detail);
    });
    add(person.scarf != Scarf::None, Thing::Scarf, &|mesh| head_and_neck::add_scarf(mesh, person, is_low_detail));
    add(person.has_headphones, Thing::Headphones, &|mesh| head_and_neck::add_headphones(mesh, is_low_detail));
    add(person.has_backpack, Thing::Backpack, &|mesh| backpack::add_backpack(mesh, person, is_low_detail));
    add(person.has_delivery_box, Thing::DeliveryBox, &|mesh| backpack::add_delivery_box(mesh, person, is_low_detail));
    add(person.bag != Bag::None, Thing::Bag, &|mesh| bag::add_bag(mesh, person, is_low_detail));
    add(person.has_camera, Thing::Camera, &|mesh| bag::add_camera(mesh, person, is_low_detail));
    add(person.has_phone, Thing::Phone, &|mesh| hand_held::add_phone(mesh, is_low_detail));
    add(person.has_umbrella, Thing::Umbrella, &|mesh| hand_held::add_umbrella(mesh, is_low_detail));
    add(person.has_stick, Thing::Stick, &|mesh| hand_held::add_stick(mesh, is_low_detail));
    add(person.has_cart, Thing::Cart, &|mesh| wheeled::add_cart(mesh, is_low_detail));
    add(person.has_pram, Thing::Pram, &|mesh| wheeled::add_pram(mesh, is_low_detail));
    add(person.dog != Dog::None, Thing::Dog, &|mesh| dog::add_dog(mesh, person.dog == Dog::Small, is_low_detail));
    add(person.has_rod, Thing::Rod, &|mesh| hand_held::add_fishing_rod(mesh));
}
