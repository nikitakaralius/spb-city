use crate::people::accessories::Thing;
use crate::people::body::build_person;
use crate::people::body::cloth::Wear;
use crate::people::body::outfit::{Bag, BodyOptions, CoatLength, Dog, HairStyle, Hat, Scarf};
use crate::people::mesh_builder::{PersonMesh, Slot, VertexPaint};

/// Добавляет к общей модели вершины другой одежды: они видны только с её признаком.
fn add_optional_part(combined: &mut PersonMesh, options: &BodyOptions, thing: Thing, keeps: impl Fn(Slot, f64) -> bool) {
    let model = build_person(options, false);
    let is_kept = |index: u32| keeps(model.paint[index as usize].slot, model.positions[index as usize][1]);
    let mut places = vec![None; model.positions.len()];
    for face in model.indices.as_chunks::<3>().0.iter().filter(|face| face.iter().all(|&index| is_kept(index))) {
        for &old in face {
            let old = old as usize;
            let place = *places[old].get_or_insert_with(|| {
                combined.positions.push(model.positions[old]);
                combined.normals.push(model.normals[old]);
                combined.paint.push(VertexPaint { part: thing as u8, ..model.paint[old] });
                combined.bones.push(model.bones[old]);
                combined.positions.len() as u32 - 1
            });
            combined.indices.push(place);
        }
    }
}

/// Одна модель на всех: со всеми вещами сразу, лишние прячет шейдер. Вблизи ещё и крупные вещи.
pub fn build_combined_person(has_bulky_things: bool) -> PersonMesh {
    let person = BodyOptions {
        face_seed: if has_bulky_things { 4759.0 / 9973.0 } else { 5529.0 / 9973.0 },
        is_for_crowd: true,
        style: Some(HairStyle::Short),
        has_backpack: true,
        bag: Bag::CrossBody,
        has_umbrella: true,
        has_phone: true,
        has_stick: true,
        scarf: Scarf::Hanging,
        has_camera: true,
        has_headphones: true,
        has_delivery_box: has_bulky_things,
        has_cart: has_bulky_things,
        has_pram: has_bulky_things,
        dog: if has_bulky_things { Dog::Big } else { Dog::None },
        ..BodyOptions::PLAIN
    };
    let mut combined = build_person(&person, false);
    let hat = BodyOptions { face_seed: 5264.0 / 9973.0, hat: Some(Hat::Beanie), wear: Wear::Tee, ..BodyOptions::PLAIN };
    add_optional_part(&mut combined, &hat, Thing::Hat, |slot, _| slot == Slot::Hat);
    let hair = BodyOptions { face_seed: 7331.0 / 9973.0, is_female: true, has_long_hair: true, wear: Wear::Tee, ..BodyOptions::PLAIN };
    add_optional_part(&mut combined, &hair, Thing::LongHair, |slot, _| slot == Slot::Hair);
    let coat = BodyOptions { face_seed: 3333.0 / 9973.0, wear: Wear::Coat, coat: CoatLength::Hip, ..BodyOptions::PLAIN };
    add_optional_part(&mut combined, &coat, Thing::Coat, |slot, height| slot == Slot::Top && height < 1.06);
    combined
}
