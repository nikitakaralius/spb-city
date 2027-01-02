use world::people::crowd::person::Person;

use super::PeopleWorld;

pub fn is_child(man: &Person) -> bool {
    man.is_kid || man.height_scale < 0.8 || man.look.is_some_and(|look| look.height_scale < 0.8)
}

/// Может ли человек сюда ступить: не в дом и не в воду.
pub fn can_stand(world: &dyn PeopleWorld, x: f64, y: f64) -> bool {
    !world.is_inside_building(x, y) && world.ground(x, y, Some(1.0)).is_some()
}

/// Сдвигает человека, вдоль стены он скользит.
pub fn shift(world: &dyn PeopleWorld, man: &mut Person, dx: f64, dy: f64) {
    if can_stand(world, man.x + dx, man.y + dy) {
        man.x += dx;
        man.y += dy;
    } else if can_stand(world, man.x + dx, man.y) {
        man.x += dx;
    } else if can_stand(world, man.x, man.y + dy) {
        man.y += dy;
    }
}
