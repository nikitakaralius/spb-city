use std::f64::consts::PI;

use shared::js::{atan2, cos, sin};
use shared::random::Random;

use super::{InSight, StreetMoment, Walkers};
use crate::people::clips::Clip;
use crate::people::crowd::companions::make_companions;
use crate::people::crowd::person::{Act, People, Person, Route};
use crate::people::crowd::water_edge::place_at_water_edge;
use crate::people::sidewalks::{SidewalkManner, SidewalkPoint, SidewalkSpot};
use crate::people::street::{SpawnPlaces, SpawnSpot};

/// Ближе этого пешеходов держим больше.
pub const NEAR_RADIUS: f64 = 70.0;

/// Где искать место новому пешеходу.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpawnArea {
    Anywhere,
    Near,
    Ahead,
}

impl Walkers {
    /// Добавляет людей, пока их меньше нужного: сначала впереди игрока, потом рядом, потом где угодно.
    pub(super) fn fill(
        &mut self,
        people: &mut People,
        places: &mut dyn SpawnPlaces,
        moment: &StreetMoment<'_>,
        seen: &mut InSight,
        [wanted_ahead, wanted_near]: [f64; 2],
        random: &mut dyn Random,
    ) {
        let attempts = if (self.list.len() as f64) < self.wanted as f64 * 0.7 { 40 } else { 2 };
        let start = (moment.clock)();
        for _ in 0..attempts {
            if self.list.len() >= self.wanted || (moment.clock)() - start >= 3.0 {
                break;
            }
            let previous_count = self.list.len();
            let area = if self.cooldown > 0.0 {
                SpawnArea::Anywhere
            } else if (seen.ahead as f64) < wanted_ahead {
                SpawnArea::Ahead
            } else if (seen.near as f64) < wanted_near {
                SpawnArea::Near
            } else {
                SpawnArea::Anywhere
            };
            self.add_walker(people, places, moment, area, random);
            let added = self.list.len() - previous_count;
            if area == SpawnArea::Anywhere {
                continue;
            }
            if added == 0 {
                self.cooldown = 3.0;
                self.add_walker(people, places, moment, SpawnArea::Anywhere, random);
            } else {
                seen.near += added;
                seen.ahead += if area == SpawnArea::Ahead { added } else { 0 };
            }
        }
    }

    /// Годится ли место рядом с игроком. Отдаёт, скрыто ли оно от него.
    fn check_near(&self, moment: &StreetMoment<'_>, area: SpawnArea, [x, y]: [f64; 2]) -> Option<bool> {
        let distance = moment.distance(x, y);
        if distance > if self.is_warm { 115.0 } else { NEAR_RADIUS } {
            return None;
        }
        if self.is_warm {
            return Some(moment.is_out_of_view(x, y, distance) || !moment.is_in_sight(x, y));
        }
        let is_misplaced = distance < 5.0 || (area == SpawnArea::Ahead && !moment.is_ahead(x, y, distance)) || !moment.is_in_sight(x, y);
        (!is_misplaced).then_some(false)
    }

    /// Насколько близко к игроку ещё нельзя появиться.
    fn nearest_spawn(&self, moment: &StreetMoment<'_>, is_near: bool, is_unseen: bool, class: u8, [x, y]: [f64; 2]) -> f64 {
        if !self.is_warm {
            3.0
        } else if moment.is_out_of_view(x, y, moment.distance(x, y)) || is_unseen {
            if is_near { 12.0 } else { 25.0 }
        } else if is_near {
            78.0
        } else if class == 4 {
            85.0
        } else {
            135.0
        }
    }

    fn add_walker(
        &mut self,
        people: &mut People,
        places: &mut dyn SpawnPlaces,
        moment: &StreetMoment<'_>,
        area: SpawnArea,
        random: &mut dyn Random,
    ) {
        let world = moment.world;
        let is_near = area != SpawnArea::Anywhere;
        for _ in 0..if is_near { 70 } else { 10 } {
            let Some(SpawnSpot { road, segment, along, place }) = places.pick(random) else { return };
            let is_unseen = match is_near.then(|| self.check_near(moment, area, place)) {
                None => false,
                Some(Some(is_unseen)) => is_unseen,
                Some(None) => continue,
            };
            let (class, is_bridge) = (road.road(world.streets()).class, road.road(world.streets()).is_bridge);
            let mut route = Route::new(road, is_bridge, segment, along);
            route.direction = -random.side();
            let speed = 0.95 + random.unit() * 0.6;
            let seed = random.unit();
            route.side = -random.side();
            route.lateral_offset = random.unit() * 1.6;
            let mut person = Person::new(seed, 0.92 + random.unit() * 0.14);
            (person.speed, person.walk_speed) = (speed, speed);
            let point = self.sidewalk_point(moment, &route);
            let [x, y] = point.place;
            let spot = SidewalkSpot { segment, along, side: route.side };
            if moment.distance(x, y) < self.nearest_spawn(moment, is_near, is_unseen, class, [x, y])
                || self.sidewalks.offset(world, &route.road, spot) == 0.0
                || world.is_inside_building(x, y)
                || world.cars().iter().any(|car| (car.x - x).abs() < 4.0 && (car.y - y).abs() < 4.0)
            {
                continue;
            }
            (person.x, person.y) = (x, y);
            let [direction_x, direction_y] = point.direction;
            if is_near && self.is_warm {
                let goal_x = moment.viewer.x + sin(moment.viewer.yaw) * 18.0;
                let goal_y = moment.viewer.y + cos(moment.viewer.yaw) * 18.0;
                route.direction = if direction_x * (goal_x - x) + direction_y * (goal_y - y) > 0.0 { 1.0 } else { -1.0 };
            }
            let side = route.side;
            if class == 4 && random.unit() < 0.15 {
                self.add_talk(people, person, route, &point, moment, random);
                return;
            }
            person.route = Some(route);
            let to_water = [-direction_y * side, direction_x * side];
            let is_at_water = class < 4 && !is_bridge && place_at_water_edge(&mut person, to_water, &|x, y| world.is_water(x, y), random);
            let id = people.add(person);
            self.list.push(id);
            if !is_at_water {
                self.list.extend(make_companions(people, id, random));
            }
            return;
        }
    }

    pub(super) fn sidewalk_point(&mut self, moment: &StreetMoment<'_>, route: &Route) -> SidewalkPoint {
        let spot = SidewalkSpot { segment: route.segment, along: route.along, side: route.side };
        let manner = SidewalkManner { lateral_offset: route.lateral_offset, wall_inset: route.wall_inset };
        self.sidewalks.point(moment.world, &route.road, spot, manner)
    }

    /// Во дворе человек иногда не идёт, а стоит и разговаривает с другим.
    fn add_talk(
        &mut self,
        people: &mut People,
        mut person: Person,
        route: Route,
        point: &SidewalkPoint,
        moment: &StreetMoment<'_>,
        random: &mut dyn Random,
    ) {
        let mut friend_route = route.clone();
        friend_route.along += 0.95;
        let has_room = friend_route.along < point.length;
        person.route = Some(route);
        if !has_room {
            let id = people.add(person);
            self.list.push(id);
            return;
        }
        let seed = random.unit();
        let mut friend = Person::new(seed, 0.92 + random.unit() * 0.14);
        [friend.x, friend.y] = self.sidewalk_point(moment, &friend_route).place;
        (person.speed, person.walk_speed) = (0.0, 0.0);
        (person.is_stationary, friend.is_stationary) = (true, true);
        person.act = Some(Act::forever(Clip::Talk));
        friend.act = Some(Act::forever(if random.unit() < 0.4 { Clip::Laugh } else { Clip::CrossedStand }));
        let yaw = atan2(point.direction[0], point.direction[1]);
        person.yaw = Some(yaw);
        friend.yaw = Some(yaw + PI);
        friend.route = Some(friend_route);
        self.list.push(people.add(person));
        if !moment.world.is_inside_building(friend.x, friend.y) {
            self.list.push(people.add(friend));
        }
    }
}
