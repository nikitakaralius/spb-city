use shared::js::or;
use world::people::crowd::person::{People, PersonId, Route};

/// Без одного из компании остальные идут дальше сами по пути ведущего.
pub fn break_group(people: &mut People, man: PersonId, crowd: &[PersonId]) {
    let leader_id = people.get(man).and_then(|man| man.following).map_or(man, |following| following.leader);
    let Some(leader) = people.get(leader_id) else { return };
    let (route, target, walk_speed) = (leader.route.clone(), leader.stroll.target, or(leader.walk_speed, 1.0));
    for &id in crowd {
        let Some(member) = people.get_mut(id) else { continue };
        if id != leader_id && member.following.is_none_or(|following| following.leader != leader_id) {
            continue;
        }
        if id != leader_id {
            member.route = route.as_ref().map(|route| {
                let own = Route::new(route.road.clone(), route.is_bridge, route.segment, route.along);
                let lateral_offset = route.lateral_offset;
                Route { side: route.side, direction: route.direction, lateral_offset, ..own }
            });
            member.walk_speed = walk_speed;
        }
        member.stroll.target = target.or(member.stroll.target);
        (member.following, member.mate, member.hand_companion, member.hand) = (None, None, None, None);
    }
}
