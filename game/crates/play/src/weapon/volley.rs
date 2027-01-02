//! Пули одного выстрела: в кого попали, кто упал, а кто остался на ногах.

use indexmap::{IndexMap, IndexSet};
use shared::math::{Vec3, clamp};
use shared::random::Random;

use super::catalog::Weapon;
use crate::shots::{Aftermath, Blow, Hit, PersonId, RANGE, Target, TargetKind, Trace, strike, trace};

const fn person_of(target: &Target) -> Option<PersonId> {
    match target.kind {
        TargetKind::Player { .. } => None,
        TargetKind::Crowd | TargetKind::Scene => Some(target.id),
    }
}

/// Люди, в которых попали, и расстояния до них. Упавшие и другие игроки не в счёт.
fn standing(hits: &[Hit]) -> impl Iterator<Item = (PersonId, f64)> {
    hits.iter().filter_map(|hit| Some((person_of(hit.target.as_ref().filter(|target| !target.is_down)?)?, hit.distance)))
}

pub fn struck_people(hits: &[Hit]) -> IndexSet<PersonId> {
    standing(hits).map(|(person, _)| person).collect()
}

/// Доля урона на этом расстоянии: полная до `full` метров, к `far` падает до `least`.
pub fn power_at(distance: f64, [full, far, least]: [f64; 3]) -> f64 {
    least + (1.0 - least) * clamp((far - distance) / (far - full), 0.0, 1.0)
}

fn sum_of(hits: impl Iterator<Item = (PersonId, f64)>, worth: impl Fn(f64) -> f64) -> IndexMap<PersonId, f64> {
    let mut sums = IndexMap::new();
    for (person, distance) in hits {
        *sums.entry(person).or_default() += worth(distance);
    }
    sums
}

/// Сколько здоровья выстрел отнимает у каждого, кто падает не с первой пули.
pub fn damage_of(hits: &[Hit], weapon: &Weapon, is_tough: impl Fn(PersonId) -> bool) -> IndexMap<PersonId, f64> {
    sum_of(standing(hits).filter(|(person, _)| is_tough(*person)), |distance| weapon.damage * power_at(distance, weapon.falloff))
}

/// Выживает тот, кому досталось меньше одной полной дробины.
pub fn survivors_of(hits: &[Hit], falloff: [f64; 3]) -> IndexSet<PersonId> {
    sum_of(standing(hits), |distance| power_at(distance, falloff))
        .into_iter()
        .filter(|(_, force)| *force < 1.0)
        .map(|(person, _)| person)
        .collect()
}

/// Выпускает пули одного выстрела и отдаёт, куда они попали.
pub fn volley<City: Aftermath + ?Sized>(
    city: &mut City,
    weapon: &Weapon,
    from: Vec3,
    directions: &[Vec3],
    random: &mut dyn Random,
) -> Vec<Hit> {
    let options = Trace { range: weapon.range.unwrap_or(RANGE), ..Trace::default() };
    let hits: Vec<Hit> = directions.iter().map(|&dir| trace(city, from, dir, options)).collect();
    let struck = struck_people(&hits);
    let damage = damage_of(&hits, weapon, |person| city.is_tough(person));
    let wounded: IndexSet<PersonId> =
        damage.into_iter().filter(|&(person, amount)| city.endure(person, amount)).map(|(person, _)| person).collect();
    let mut survivors = if weapon.pellets.is_some() { survivors_of(&hits, weapon.falloff) } else { IndexSet::new() };
    survivors.retain(|&person| !city.is_tough(person));
    if !struck.is_empty() {
        let standing: IndexSet<PersonId> = survivors.iter().chain(&wounded).copied().collect();
        city.witness(&struck.iter().copied().collect::<Vec<_>>(), &standing.into_iter().collect::<Vec<_>>());
    }
    let blow = Blow { punch: weapon.punch, force: weapon.force, pellets: weapon.pellets.unwrap_or(1) };
    for (hit, &dir) in hits.iter().zip(directions) {
        let person = hit.target.as_ref().and_then(person_of);
        if let Some((target, _)) = hit.target.zip(person).filter(|(_, person)| survivors.contains(person)) {
            city.panic(Vec3::new(target.x, 0.0, target.z));
            continue;
        }
        // Первая дробина уже могла уронить человека: остальные попадают в лежащего.
        let target = hit.target.map(|target| Target {
            is_down: target.is_down || person.is_some_and(|person| city.is_down(person)),
            is_grazed: person.is_some_and(|person| wounded.contains(&person)),
            ..target
        });
        strike(city, &Hit { target, ..*hit }, dir, blow, random);
    }
    hits
}
