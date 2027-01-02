use shared::js::{atan2, cos, int32, max, min, or, sign, sin};
use shared::math::{clamp, length2, lerp};
use shared::random::Random;

use super::car_detour::{is_car_coming, push_off_cars, shift_around_cars};
use super::{MakeWay, StreetMoment, Walkers, make_way_for_player};
use crate::people::crowd::companions::follow_leader;
use crate::people::crowd::person::{People, Person, PersonId, Route, WalkRoad};
use crate::people::crowd::reactions::Reactions;
use crate::people::sidewalks::{SidewalkPoint, SidewalkSpot};
use crate::people::street::StreetWorld;

/// Полный круг светофора, с.
const TRAFFIC_LIGHT_PERIOD: f64 = 30.0;

/// Шаг одного пешехода.
struct Stride {
    dt: f64,
    /// Ноль, когда человек занят или ждёт.
    walk_speed: f64,
    /// Близко к игроку: стены проверяются на каждом шаге.
    is_near_player: bool,
}

impl Stride {
    fn is_walking(&self) -> bool {
        self.walk_speed != 0.0
    }
}

/// Останется ли пешеход после проверки места.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Stays,
    /// Переходит на другую сторону, остальное в следующем кадре.
    Crosses,
    Leaves,
}

/// Свободно ли место сбоку, куда обходят стол или лавку.
fn is_detour_free(world: &dyn StreetWorld, [x, y]: [f64; 2], [direction_x, direction_y]: [f64; 2], offset: f64) -> bool {
    let is_free = |offset: f64| !world.is_inside_building(x - direction_y * offset, y + direction_x * offset);
    is_free(offset) && is_free(offset + sign(offset) * 0.3)
}

/// Сдвиг цели вбок от столов и лавок.
fn shift_around_obstacles(route: &mut Route, point: &SidewalkPoint, world: &dyn StreetWorld) -> [f64; 2] {
    let ([x, y], [direction_x, direction_y]) = (point.place, point.direction);
    let (mut left, mut right) = (0.0, 0.0);
    for [obstacle_x, obstacle_y, radius] in &route.obstacles {
        let (dx, dy) = (x - obstacle_x, y - obstacle_y);
        let along = dx * direction_x + dy * direction_y;
        let across = -dx * direction_y + dy * direction_x;
        let clearance = radius + 0.38;
        if along.abs() < clearance + 1.3 && across.abs() < clearance {
            left = max(left, clearance - across);
            right = min(right, -clearance - across);
        }
    }
    if left == 0.0 && right == 0.0 {
        route.detour_side = 0.0;
        return [0.0; 2];
    }
    if route.detour_side == 0.0 {
        let (nearest, side) = if left < -right { (left, 1.0) } else { (right, -1.0) };
        route.detour_side = if is_detour_free(world, point.place, point.direction, nearest) { side } else { -side };
    }
    let shift = if route.detour_side > 0.0 { left } else { right };
    [-direction_y * shift, direction_x * shift]
}

/// Шагает к цели; у стены ищет, куда повернуть.
fn walk_to(person: &mut Person, route: &mut Route, target: [f64; 2], point: &SidewalkPoint, stride: &Stride, world: &dyn StreetWorld) {
    let dt = stride.dt;
    let (dx, dy) = (target[0] - person.x, target[1] - person.y);
    let distance = length2(dx, dy);
    let step = min(distance, stride.walk_speed * 1.35 * dt);
    person.speed = if distance > 0.02 { step / dt } else { 0.0 };
    if person.speed > 1.8 {
        person.speed = 1.8;
    }
    let mut heading = [dx / or(distance, 1.0), dy / or(distance, 1.0)];
    if step > 0.0001 {
        let reach = step + 0.22;
        let is_wall = |[x, y]: [f64; 2]| world.is_inside_building(person.x + x * reach, person.y + y * reach);
        if stride.is_near_player && is_wall(heading) && !world.is_inside_building(person.x, person.y) {
            let side = or(route.wall_turn_side, 1.0);
            let turns = [0.7 * side, -0.7 * side, 1.4 * side, -1.4 * side, 2.0 * side, -2.0 * side];
            let way = turns.into_iter().find_map(|angle| {
                let (turn_sin, turn_cos) = (sin(angle), cos(angle));
                let [x, y] = heading;
                let turned = [x * turn_cos - y * turn_sin, x * turn_sin + y * turn_cos];
                let is_free = !is_wall(turned) && !world.is_water(person.x + turned[0] * reach, person.y + turned[1] * reach);
                is_free.then_some((angle, turned))
            });
            route.blocked_time += dt;
            if let Some((angle, turned)) = way {
                heading = turned;
                route.wall_turn_side = if angle < 0.0 { -1.0 } else { 1.0 };
                person.x += heading[0] * step;
                person.y += heading[1] * step;
            } else {
                person.speed = 0.0;
            }
            if route.blocked_time > 3.0 {
                route.blocked_time = 0.0;
                route.direction *= -1.0;
            }
        } else {
            route.blocked_time = max(0.0, route.blocked_time - dt * 0.5);
            person.x += heading[0] * step;
            person.y += heading[1] * step;
        }
    }
    let goal = if !stride.is_walking() {
        person.act.and_then(|act| act.yaw)
    } else if distance > 0.5 {
        Some(atan2(heading[0], heading[1]))
    } else {
        Some(atan2(point.direction[0] * route.direction, point.direction[1] * route.direction))
    };
    if let Some(goal) = goal {
        let yaw = person.heading();
        let gap = atan2(sin(goal - yaw), cos(goal - yaw));
        person.yaw = Some(yaw + gap * min(1.0, dt * 4.0));
    }
    let [shove_x, shove_y] = person.shove.step;
    let (x, y) = (person.x + shove_x, person.y + shove_y);
    if person.shove.speed[0] != 0.0 && !world.is_inside_building(x, y) && !world.is_water(x, y) {
        (person.x, person.y) = (x, y);
    }
}

/// Перед выходом на проезжую часть ждёт машину и зелёный.
fn look_before_crossing(person: &mut Person, route: &mut Route, moment: &StreetMoment<'_>, dt: f64, random: &mut dyn Random) {
    if person.is_on_road {
        return;
    }
    let timer = route.road_check_timer.unwrap_or_else(|| random.unit() * 0.3) - dt;
    route.road_check_timer = Some(timer);
    if timer >= 0.0 {
        return;
    }
    route.road_check_timer = Some(0.3);
    let (yaw_sin, yaw_cos) = (sin(person.heading()), cos(person.heading()));
    let (far_x, far_y) = (person.x + yaw_sin * 4.0, person.y + yaw_cos * 4.0);
    let world = moment.world;
    person.is_road_ahead = world.road_direction(person.x + yaw_sin * 1.3, person.y + yaw_cos * 1.3).is_some();
    let is_red = || {
        let phase = world.crossing_phase(far_x, far_y, [yaw_sin, yaw_cos]);
        phase.is_some_and(|phase| (moment.now / TRAFFIC_LIGHT_PERIOD + phase) % 1.0 > 0.3)
    };
    let waits = person.is_road_ahead && (is_car_coming(world.cars(), far_x, far_y) || is_red());
    person.wait_time = if waits { person.wait_time + 0.3 } else { 0.0 };
    if person.wait_time > 25.0 {
        person.wait_time = -4.0;
    }
}

impl Walkers {
    /// Переводит пешехода на другую дорогу в узле.
    fn turn_to_next_road(&mut self, person: &Person, route: &mut Route, moment: &StreetMoment<'_>, random: &mut dyn Random) -> bool {
        let world = moment.world;
        let streets = world.streets();
        let road = route.road.road(streets);
        let node = if route.direction > 0.0 { road.last_point() } else { road.first_point() };
        let options: Vec<(WalkRoad, usize)> = if road.class == 4 {
            self.sidewalks.yards_at(node, &route.road)
        } else {
            let others = world.roads_at_node(node[0], node[1]).iter().map(|&(road, point)| (WalkRoad::Street(road), point));
            others.filter(|(road, _)| *road != route.road && (1..=3).contains(&road.road(streets).class)).collect()
        };
        if options.is_empty() {
            return false;
        }
        let (next, point) = options[(random.unit() * options.len() as f64) as usize].clone();
        let road = next.road(streets);
        let direction = if point == 0 {
            1.0
        } else if point == road.point_count() - 1 {
            -1.0
        } else {
            -random.side()
        };
        let segment = if direction > 0.0 { point } else { point - 1 };
        let ([start_x, start_y], [end_x, end_y]) = (road.point(segment), road.point(segment + 1));
        let along = if direction > 0.0 { 0.0 } else { length2(end_x - start_x, end_y - start_y) };
        (route.segment, route.along, route.direction, route.is_bridge) = (segment, along, direction, road.is_bridge);
        route.road = next;
        let mut distance_on = |side: f64| {
            route.side = side;
            let [x, y] = self.sidewalk_point(moment, route).place;
            length2(x - person.x, y - person.y)
        };
        let nearest = if distance_on(1.0) < distance_on(-1.0) { 1.0 } else { -1.0 };
        route.side = if random.unit() < 0.8 { nearest } else { -nearest };
        if self.sidewalk_room(moment, route, route.side) == 0.0 {
            route.side *= -1.0;
        }
        true
    }

    fn sidewalk_room(&mut self, moment: &StreetMoment<'_>, route: &Route, side: f64) -> f64 {
        self.sidewalks.offset(moment.world, &route.road, SidewalkSpot { segment: route.segment, along: route.along, side })
    }

    /// Прижимает пешехода к дороге, если впереди стена.
    fn keep_off_walls(&mut self, route: &mut Route, moment: &StreetMoment<'_>) {
        let mut inset = route.wall_inset;
        let mut hits_wall = |inset: f64| {
            route.wall_inset = inset;
            let SidewalkPoint { place, direction, .. } = self.sidewalk_point(moment, route);
            let (forward, sideways) = (route.direction * 1.3, 0.4 * route.side);
            let x = place[0] + direction[0] * forward - direction[1] * sideways;
            let y = place[1] + direction[1] * forward + direction[0] * sideways;
            moment.world.is_inside_building(x, y)
        };
        if hits_wall(inset) {
            let mut attempts = 1;
            while attempts < 9 {
                inset += 0.35;
                if !hits_wall(inset) {
                    break;
                }
                attempts += 1;
            }
            if attempts == 9 {
                inset = 0.0;
            }
        } else if inset > 0.0 && !hits_wall(max(0.0, inset - 0.35)) {
            inset = max(0.0, inset - 0.35);
        }
        route.wall_inset = inset;
    }

    /// Двигает цель вдоль дороги, в конце отрезка переходит на следующий.
    fn advance(
        &mut self,
        person: &Person,
        route: &mut Route,
        stride: &Stride,
        moment: &StreetMoment<'_>,
        random: &mut dyn Random,
    ) -> SidewalkPoint {
        let point = self.sidewalk_point(moment, route);
        let [x, y] = point.place;
        let lag = if person.yaw.is_none() { 0.0 } else { length2(x + route.shift[0] - person.x, y + route.shift[1] - person.y) };
        if lag >= 1.1 {
            return point;
        }
        route.along += stride.walk_speed * stride.dt * route.direction;
        if (0.0..=point.length).contains(&route.along) {
            return point;
        }
        let road = route.road.road(moment.world.streets());
        let next = if route.direction > 0.0 { Some(route.segment + 1) } else { route.segment.checked_sub(1) };
        if let Some(next) = next.filter(|next| next + 1 < road.point_count()) {
            let overshoot = if route.along < 0.0 { -route.along } else { route.along - point.length };
            let ([start_x, start_y], [end_x, end_y]) = (road.point(next), road.point(next + 1));
            route.segment = next;
            route.along = if route.direction > 0.0 { overshoot } else { length2(end_x - start_x, end_y - start_y) - overshoot };
        } else if !self.turn_to_next_road(person, route, moment, random) {
            route.direction *= -1.0;
            route.along = clamp(route.along, 0.0, point.length);
        }
        self.sidewalk_point(moment, route)
    }

    /// Раз в полсекунды проверяет, не на проезжей ли части человек и есть ли под ним тротуар.
    fn check_place(
        &mut self,
        person: &mut Person,
        route: &mut Route,
        direction: [f64; 2],
        moment: &StreetMoment<'_>,
        dt: f64,
        random: &mut dyn Random,
    ) -> Verdict {
        let timer = route.check_timer.unwrap_or(-1.0) - dt;
        route.check_timer = Some(timer);
        if timer >= 0.0 {
            return Verdict::Stays;
        }
        route.check_timer = Some(0.4 + random.unit() * 0.4);
        let world = moment.world;
        let (x, y) = (person.x, person.y);
        let distance = moment.distance(x, y);
        let is_unseen = distance > 150.0 || (distance > 12.0 && moment.is_out_of_view(x, y, distance)) || !route.is_settled;
        let is_on_other_bridge = match route.road {
            WalkRoad::Street(street) => route.is_bridge && world.is_on_another_road(street, [x, y], person.z, direction),
            WalkRoad::Yard(_) => false,
        };
        if is_on_other_bridge || (!route.is_settled && (world.is_on_tram_rails(x, y) || world.is_inside_building(x, y))) {
            if route.flipped_road.as_ref() != Some(&route.road) && !route.is_settled {
                route.flipped_road = Some(route.road.clone());
                route.side *= -1.0;
                route.check_timer = Some(0.0);
                person.yaw = None;
                return Verdict::Crosses;
            }
            if is_unseen {
                return Verdict::Leaves;
            }
        }
        if self.sidewalk_room(moment, route, route.side) == 0.0 {
            if self.sidewalk_room(moment, route, -route.side) != 0.0 {
                route.side *= -1.0;
            } else if is_unseen {
                return Verdict::Leaves;
            }
        }
        let road_direction = world.road_direction(x, y);
        person.is_on_road = road_direction.is_some() || world.is_on_tram_rails(x, y);
        if !person.is_on_road {
            route.road_checks = 0;
            route.is_settled = true;
            return Verdict::Stays;
        }
        let (yaw_sin, yaw_cos) = (sin(person.heading()), cos(person.heading()));
        let is_crossing = road_direction.is_none_or(|[road_x, road_y]| (road_x * yaw_cos - road_y * yaw_sin).abs() > 0.6);
        route.road_checks += 1;
        if !route.is_settled || (route.road_checks > if is_crossing { 60 } else { 8 } && is_unseen) {
            return Verdict::Leaves;
        }
        Verdict::Stays
    }

    /// Обходит препятствия: сдвиг цели копится и спадает плавно.
    fn shift_target(
        person: &Person,
        route: &mut Route,
        point: &SidewalkPoint,
        is_walking: bool,
        moment: &StreetMoment<'_>,
        dt: f64,
    ) -> [f64; 2] {
        let mut target = point.place;
        let avoid = if route.obstacles.is_empty() || !is_walking { [0.0; 2] } else { shift_around_obstacles(route, point, moment.world) };
        let is_by_road = person.is_on_road || person.is_road_ahead;
        if !is_by_road && route.shift == [0.0; 2] && avoid == [0.0; 2] {
            return target;
        }
        let around_cars = if is_by_road { shift_around_cars(route, target, point, moment.world.cars()) } else { None };
        let goal = around_cars.unwrap_or(avoid);
        let gap = [goal[0] - route.shift[0], goal[1] - route.shift[1]];
        let length = length2(gap[0], gap[1]);
        let share = if length > 0.001 { min(1.0, (dt * 2.4) / length) } else { 1.0 };
        for i in 0..2 {
            route.shift[i] += gap[i] * share;
            target[i] += route.shift[i];
        }
        target
    }

    /// Раз в полсекунды запоминает столы и лавки рядом.
    fn notice_obstacles(person: &Person, route: &mut Route, moment: &StreetMoment<'_>, dt: f64, random: &mut dyn Random) {
        route.obstacle_timer -= dt;
        if route.obstacle_timer >= 0.0 {
            return;
        }
        route.obstacle_timer = 0.5 + random.unit() * 0.4;
        route.obstacles.clear();
        if (person.x - moment.viewer.x).abs() + (person.y - moment.viewer.y).abs() < 90.0 {
            let near = moment.obstacles.iter().filter(|[x, y, _]| (x - person.x).abs() < 7.0 && (y - person.y).abs() < 7.0);
            route.obstacles.extend(near);
        }
    }

    /// Шаг идущего сам по себе. Отдаёт, остаётся ли он на улице.
    fn step_alone(&mut self, person: &mut Person, route: &mut Route, dt: f64, moment: &StreetMoment<'_>, random: &mut dyn Random) -> bool {
        let world = moment.world;
        let viewer = &moment.viewer;
        let is_busy = person.act.is_some() || (person.wait_time > 0.0 && !person.is_on_road);
        let road = route.road.road(world.streets());
        let (dx, dy) = (person.x - viewer.x, person.y - viewer.y);
        let stride = Stride {
            dt,
            walk_speed: if is_busy { 0.0 } else { person.walk_speed },
            is_near_player: moment.dt <= dt && !road.is_bridge && road.nevsky_half == 0 && dx * dx + dy * dy < 14400.0,
        };
        if stride.is_walking() && stride.is_near_player {
            route.wall_check_timer -= dt;
            if route.wall_check_timer < 0.0 {
                route.wall_check_timer = 0.3;
                self.keep_off_walls(route, moment);
            }
        }
        let previous = [person.x, person.y];
        let point = self.advance(person, route, &stride, moment, random);
        Self::notice_obstacles(person, route, moment, dt, random);
        let target = Self::shift_target(person, route, &point, stride.is_walking(), moment, dt);
        if person.yaw.is_none() {
            [person.x, person.y] = target;
            person.yaw = Some(atan2(point.direction[0] * route.direction, point.direction[1] * route.direction));
        }
        walk_to(person, route, target, &point, &stride, world);
        push_off_cars(person, route, world, stride.is_walking(), dt);
        let way = MakeWay { previous: Some(previous), ..moment.make_way(stride.is_walking(), dt) };
        let is_bridge = route.is_bridge;
        make_way_for_player(person, world, is_bridge, way);
        let road = route.road.road(world.streets());
        let share = clamp(route.along / point.length, 0.0, 1.0);
        person.z = if road.heights.is_some() { lerp(road.height(route.segment), road.height(route.segment + 1), share) } else { 0.0 };
        let reach = if road.class == 4 { 160.0 } else { 230.0 };
        match self.check_place(person, route, point.direction, moment, dt, random) {
            Verdict::Crosses => return true,
            Verdict::Leaves => return false,
            Verdict::Stays => {}
        }
        look_before_crossing(person, route, moment, dt, random);
        moment.distance(person.x, person.y) <= reach && !world.is_road_shut(route.road.road(world.streets()))
    }

    /// Шаг спутника: держится рядом с ведущим.
    fn step_companion(
        &mut self,
        people: &mut People,
        reactions: &Reactions,
        [id, leader]: [PersonId; 2],
        dt: f64,
        moment: &StreetMoment<'_>,
        random: &mut dyn Random,
    ) -> bool {
        if !people.is_present(leader) {
            return false;
        }
        let world = moment.world;
        let obstacles = match people.get_mut(leader).and_then(|leader| leader.route.as_mut()) {
            Some(route) => std::mem::take(&mut route.obstacles),
            None => Vec::new(),
        };
        let is_walkable = |x: f64, y: f64| {
            let hits = |[obstacle_x, obstacle_y, radius]: &[f64; 3]| {
                let (dx, dy, radius) = (x - obstacle_x, y - obstacle_y, radius + 0.2);
                dx * dx + dy * dy < radius * radius
            };
            !obstacles.iter().any(hits) && !world.is_inside_building(x, y) && !world.is_water(x, y)
        };
        follow_leader(people, id, dt, &is_walkable);
        if let Some(route) = people.get_mut(leader).and_then(|leader| leader.route.as_mut()) {
            route.obstacles = obstacles;
        }
        reactions.update_person(people, id, &moment.viewer, moment.now, dt, random);
        if let Some(person) = people.get_mut(id) {
            let is_bridge = person.route.as_ref().is_some_and(|route| route.is_bridge);
            make_way_for_player(person, world, is_bridge, moment.make_way(false, dt));
        }
        true
    }

    pub(super) fn step_one(
        &mut self,
        people: &mut People,
        reactions: &Reactions,
        index: usize,
        moment: &StreetMoment<'_>,
        random: &mut dyn Random,
    ) {
        let id = self.list[index];
        let leader = people.get(id).and_then(|person| person.following).map(|following| following.leader);
        let turn = people.get(leader.unwrap_or(id)).map(|leader| {
            let (dx, dy) = (leader.x - moment.viewer.x, leader.y - moment.viewer.y);
            (dx * dx + dy * dy > 3600.0).then(|| int32((leader.seed * 999.0) % 3.0))
        });
        let Some(person) = people.get_mut(id) else { return };
        // далёкие ходят по очереди и копят время
        let dt = match turn.flatten() {
            Some(turn) => {
                person.pending_time += moment.dt;
                if turn != self.far_turn {
                    return;
                }
                min(person.pending_time, 0.2)
            }
            None => moment.dt + person.pending_time,
        };
        person.pending_time = 0.0;
        let stays = if let Some(leader) = leader {
            self.step_companion(people, reactions, [id, leader], dt, moment, random)
        } else {
            reactions.update_person(people, id, &moment.viewer, moment.now, dt, random);
            let Some(person) = people.get_mut(id) else { return };
            let Some(mut route) = person.route.take() else { return };
            let stays = self.step_alone(person, &mut route, dt, moment, random);
            person.route = Some(route);
            stays
        };
        if !stays {
            self.retire(people, index);
        }
    }
}
