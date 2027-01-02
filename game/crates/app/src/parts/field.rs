//! Настоящий город для оружия, людей под огнём и полиции.

use crate::parts::people::{Crowded, among_people};
use crate::parts::player::{Blocks, Traffic};
use crate::parts::weapon::Noise;
use crate::world::World;
use play::health::car_contact::PassingCar;
use play::people::{Man, Seen, Who};
use play::police::patrol::{Cop, PoliceShot};
use play::police::suspect::{Fugitive, FugitiveCar};
use play::police::world::{CarId, PoliceCar, PoliceWorld, StreetCar};
use play::police::{Beat, Police, Witnessed, squad};
use play::road::driver::Driven;
use play::road::graph;
use play::shots::{self, Aftermath, Blow, BodyId, LooseThing, PersonId, Push, ShotMap, SolidCar, Spill, Target, Terrain, Thud, Trace};
use play::weapon::city::{City, Heard};
use play::weapon::crates::{self, Cell};
use play::weapon::far_shot::{FarShot, Listener, show_far_shot};
use play::weapon::names::WeaponName;
use play::weapon::pack::Pack;
use render::particles::Puff;
use shared::math::Vec3;
use shared::random::{Random, SeededRandom};
use world::physics::ground::CityGround;
use world::physics::standing::{StandingCar, StruckBody};
use world::player::{Streets as _, find_clear_ground};
use world::traffic::cars::BodyScale;
use world::traffic::street::is_road_shut;

/// Как бьёт в город пуля полицейского.
const POLICE_BLOW: Blow = Blow { punch: 4., force: 1., pellets: 1 };

/// Город в руках той части, которая сейчас стреляет, падает или гонится.
/// Сама эта часть на время шага вынута из мира.
pub struct Field<'a> {
    pub world: &'a mut World,
    passing: Vec<PassingCar>,
}

/// Свой источник случая: город тратит общий, пока часть занята своим.
pub fn fork(random: &mut SeededRandom) -> SeededRandom {
    SeededRandom::new((random.unit() * 4_294_967_296.) as u32)
}

/// Игрок глазами полиции.
pub fn fugitive(world: &World) -> Fugitive {
    let (player, car) = (&world.player, &world.car.vehicle.state);
    Fugitive {
        mode: player.mode,
        x: player.x,
        y: player.y,
        ground: player.ground,
        eyes: player.eye_height - player.feet.lowered(),
        yaw: player.yaw,
        car: FugitiveCar { x: car.x, y: car.y, height: car.ground, yaw: car.heading, speed: car.speed, side_speed: car.side_speed },
    }
}

impl<'a> Field<'a> {
    pub fn new(world: &'a mut World) -> Self {
        let passing = Traffic::of(&world.streets).cars;
        Self { world, passing }
    }

    fn blocks(&self) -> Blocks<'_> {
        let World { town, ground, outdoors, streets, car, props, .. } = &*self.world;
        let water_level = outdoors.flood.water_level();
        Blocks { town: &town.around, ground, water_level, passing: &self.passing, streets, car, props }
    }

    fn ground(&self) -> &CityGround {
        &self.world.ground
    }

    /// Дело полиции: она на это время вынута из мира. Пусто, если её нет или она сама сейчас ходит.
    pub fn with_police<T>(&mut self, random: &mut dyn Random, work: impl FnOnce(&mut Police, &mut Beat<'_>) -> T) -> Option<T> {
        let mut police = self.world.police.police.take()?;
        let player = fugitive(self.world);
        let rivals = std::mem::take(&mut self.world.police.rivals);
        let mut shots = std::mem::take(&mut self.world.police.shots);
        let answer = work(&mut police, &mut Beat { world: self, player: &player, rivals: &rivals, random, shots: &mut shots });
        let part = &mut self.world.police;
        (part.police, part.rivals, part.shots) = (Some(police), rivals, shots);
        Some(answer)
    }

    fn cop_slot(&self, person: PersonId) -> Option<usize> {
        let Who::Man(Man::Cop(id)) = person.into() else { return None };
        let stage = &self.world.people.around.stage;
        (0..stage.people().len()).find(|&slot| stage.person_id(slot) == id)
    }

    /// Номер полицейского, который гонится за игроком. Пусто, если это не он.
    pub fn officer_number(&self, person: PersonId) -> Option<u8> {
        let slot = self.cop_slot(person)?;
        let police = self.world.police.police.as_ref()?;
        police.patrol.cops.get(slot)?.as_ref().map(|cop| cop.number)
    }

    fn listener(&self) -> Listener {
        let player = &self.world.player;
        Listener { x: player.x, y: player.y, eye_height: player.eye_height, yaw: player.yaw }
    }

    /// Чужой выстрел: след, вспышка и звук.
    pub fn show_far_shot(&mut self, shot: &FarShot, random: &mut dyn Random) {
        let listener = self.listener();
        let tracers = show_far_shot(self, shot, &listener, random);
        self.world.weapon.add_tracers(tracers);
    }
}

impl Terrain for Field<'_> {
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64> {
        self.ground().height(x, y, below.unwrap_or(f64::INFINITY))
    }

    fn has_water(&self, x: f64, y: f64) -> bool {
        self.ground().is_water(x, y)
    }

    fn water_level(&self) -> f64 {
        self.world.outdoors.flood.water_level()
    }
}

impl ShotMap for Field<'_> {
    fn roof(&self, x: f64, y: f64) -> f64 {
        ShotMap::roof(&self.blocks(), x, y)
    }

    fn is_solid(&self, x: f64, y: f64) -> bool {
        ShotMap::is_solid(&self.blocks(), x, y)
    }

    fn push_off_cars(&self, x: f64, y: f64) -> [f64; 2] {
        self.blocks().push_off_cars(x, y)
    }

    /// Поток и машины других игроков: стоящие задевает [`ShotMap::push_off_cars`].
    fn cars(&self) -> Vec<SolidCar> {
        let streets = &self.world.streets;
        let moving = streets.traffic.cars().iter();
        let moving = moving.map(|car| SolidCar { x: car.x, y: car.y, yaw: car.yaw, is_bus: car.is_bus, remote_height: None });
        let foreign = streets.standing.iter().filter(|(_, car)| car.is_foreign);
        let foreign = foreign.map(|(_, car)| SolidCar { x: car.x, y: car.y, yaw: car.yaw, is_bus: false, remote_height: Some(car.z) });
        moving.chain(foreign).collect()
    }

    fn things(&self) -> Vec<LooseThing> {
        let bodies = self.world.props.loose.physics().bodies.iter().enumerate().filter(|(_, body)| body.is_present);
        bodies
            .map(|(index, body)| LooseThing {
                id: BodyId(index as u64),
                place: body.place,
                inverse_mass: 1. / body.kind.mass,
                radius: body.kind.bounding_radius,
            })
            .collect()
    }

    fn find_person(&self, from: Vec3, dir: Vec3, limit: f64) -> Option<(Target, f64)> {
        let Crowded { town, folk, crowd, stage, guests } = &self.world.people.around;
        let seen = Seen { ground: self, people: folk, crowd, stage, guests };
        town.trace(&seen, from.to_array(), dir.to_array(), limit).map(|(target, distance)| ((&target).into(), distance))
    }
}

impl Aftermath for Field<'_> {
    fn emit(&mut self, puff: &Puff) {
        self.world.props.particles.cloud.emit(puff, &mut self.world.random);
    }

    fn splash(&mut self, at: Vec3, strength: f64) {
        self.world.props.particles.cloud.splash(at, strength, &mut self.world.random);
    }

    fn sound(&mut self, thud: Thud, loudness: f64) {
        self.world.weapon.hear(Noise::Thud { thud, loudness });
    }

    fn push(&mut self, BodyId(index): BodyId, Push { velocity, spin_x, spin_z }: Push) {
        let bodies = &mut self.world.props.loose.physics_mut().bodies;
        if let Some(body) = bodies.get_mut(index as usize) {
            body.velocity += velocity;
            body.spin += Vec3::new(spin_x, 0., spin_z);
            body.wake();
        }
    }

    fn stain(&mut self, spill: Spill, random: &mut dyn Random) {
        let people = &mut self.world.people;
        people.pools.add(spill, people.clock, random);
    }

    fn hit_person(&mut self, target: &Target, dir: Vec3, force: f64, random: &mut dyn Random) {
        let target = target.into();
        among_people(self.world, random, |town, street| town.hit(street, &target, dir.to_array(), force));
    }

    fn is_down(&self, person: PersonId) -> bool {
        let Who::Man(man) = person.into() else { return false };
        self.world.people.around.town.fallen(man).is_some()
    }

    fn is_tough(&self, person: PersonId) -> bool {
        let Some(slot) = self.cop_slot(person) else { return false };
        self.world.police.police.as_ref().is_some_and(|police| police.patrol.has(slot))
    }

    fn endure(&mut self, person: PersonId, damage: f64) -> bool {
        let Some(slot) = self.cop_slot(person) else { return false };
        self.world.police.police.as_mut().is_some_and(|police| police.patrol.endure(slot, damage))
    }

    fn panic(&mut self, at: Vec3) {
        let mut random = fork(&mut self.world.random);
        among_people(self.world, &mut random, |town, street| town.panic(street, at.to_array()));
    }

    fn witness(&mut self, struck: &[PersonId], standing: &[PersonId]) {
        let men = struck.iter().filter(|&&person| matches!(person.into(), Who::Man(_)));
        let seen = |person: &PersonId| Witnessed { is_officer: self.cop_slot(*person).is_some(), has_survived: standing.contains(person) };
        let seen: Vec<_> = men.map(seen).collect();
        let killed = seen.iter().filter(|man| man.is_officer && !man.has_survived).count();
        let mut random = fork(&mut self.world.random);
        self.with_police(&mut random, |police, beat| police.witness(beat, &seen));
        self.world.police.killed += killed;
    }
}

impl crates::Streets for Field<'_> {
    fn free_at(&self, x: f64, y: f64, room: f64) -> Option<[f64; 2]> {
        find_clear_ground(self.ground(), [x, y], room, |_, _| false)
    }

    fn has_street(&self, x: f64, y: f64, reach: f64) -> bool {
        self.ground().street_name(x, y, reach).is_some()
    }
}

impl City for Field<'_> {
    fn gun_sound(&mut self, heard: Heard, _: &mut dyn Random) {
        self.world.weapon.hear(Noise::Gun(heard));
    }

    fn whizz(&mut self, closeness: f64, pan: f64) {
        self.world.weapon.hear(Noise::Whizz { closeness, pan });
    }

    fn ask_crate(&mut self, cell: Cell) -> bool {
        self.world.weapon.ask_crate(cell)
    }

    fn ask_things(&mut self, number: u32, pack: &Pack, left: Option<WeaponName>) -> bool {
        self.world.weapon.ask_things(number, pack, left)
    }
}

fn to_standing(car: &PoliceCar) -> StandingCar {
    let Driven { x, y, yaw, vx, vy, w: spin } = car.motion;
    StandingCar {
        x,
        y,
        z: car.height,
        yaw,
        vx,
        vy,
        spin,
        mass: PoliceCar::MASS,
        kind: Some(car.kind),
        color_seed: car.color_seed,
        lit: f64::from(car.is_lit),
        is_shown: true,
        scale: Some(BodyScale { height: PoliceCar::SIZE, length: PoliceCar::SIZE, width: PoliceCar::SIZE }),
        body: Some(StruckBody {
            sway: car.sway,
            damage: car.damage,
            is_awake: true,
            grip: f64::from(car.is_braked),
            ..StruckBody::default()
        }),
        ..StandingCar::default()
    }
}

fn to_police(car: &StandingCar) -> Option<PoliceCar> {
    let body = car.body.as_ref()?;
    Some(PoliceCar {
        motion: Driven { x: car.x, y: car.y, yaw: car.yaw, vx: car.vx, vy: car.vy, w: car.spin },
        height: car.z,
        kind: car.kind?,
        color_seed: car.color_seed,
        is_lit: car.lit > 0.,
        damage: body.damage,
        sway: body.sway,
        is_braked: body.grip > 0.,
    })
}

impl PoliceWorld for Field<'_> {
    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground().is_inside_building(x, y)
    }

    fn is_solid(&self, x: f64, y: f64) -> bool {
        self.ground().landmark_walls.contains(x, y)
    }

    fn walk_past_cars(&self, from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
        self.blocks().push_from_cars(from, to, 0.)
    }

    fn is_clear(&self, from: Vec3, dir: Vec3, reach: f64) -> bool {
        shots::trace(self, from, dir, Trace { range: reach, sees_people: false, ..Trace::default() }).surface.is_none()
    }

    fn streets_version(&self) -> u64 {
        self.world.police.streets_version
    }

    fn streets(&self) -> Vec<graph::Street<'_>> {
        let (ground, roads) = (self.ground(), &self.world.streets.roads);
        let roads = roads.drivable().iter().map(|&road| &ground.city.roads[road]);
        let open = roads.filter(|road| !is_road_shut(&ground.city, road, ground.palace_bridge.raise()));
        open.map(|road| graph::Street { points: &road.points, width: road.width, class: road.class }).collect()
    }

    fn street_cars(&self) -> Vec<StreetCar> {
        let streets = &self.world.streets;
        let moving = streets.traffic.cars().iter().map(|car| StreetCar { id: None, x: car.x, y: car.y, is_bus: car.is_bus });
        let standing = streets.standing.iter().map(|(id, car)| StreetCar { id: Some(id), x: car.x, y: car.y, is_bus: false });
        moving.chain(standing).collect()
    }

    fn trams(&self) -> Vec<Vec<[f64; 3]>> {
        let places = self.world.streets.trams.trams.iter().filter_map(|tram| tram.place.as_ref());
        places.map(|place| place.sections.iter().map(|car| [car.x, car.y, car.yaw]).collect()).collect()
    }

    fn milliseconds(&self) -> f64 {
        self.world.platform.clock.now()
    }

    fn add_car(&mut self, car: PoliceCar) -> CarId {
        let id = self.world.streets.standing.add(to_standing(&car));
        self.world.car.crash.enlist(id);
        id
    }

    fn car(&self, id: CarId) -> Option<PoliceCar> {
        self.world.streets.standing.get(id).and_then(to_police)
    }

    fn set_car(&mut self, id: CarId, car: PoliceCar) {
        let Some(standing) = self.world.streets.standing.get_mut(id) else { return };
        let Driven { x, y, yaw, vx, vy, w } = car.motion;
        (standing.x, standing.y, standing.z, standing.yaw) = (x, y, car.height, yaw);
        (standing.vx, standing.vy, standing.spin) = (vx, vy, w);
        standing.lit = f64::from(car.is_lit);
        if let Some(body) = &mut standing.body {
            (body.sway, body.damage, body.grip) = (car.sway, car.damage, f64::from(car.is_braked));
            body.is_awake = true;
        }
    }

    fn remove_car(&mut self, id: CarId) {
        self.world.car.crash.dismiss(id);
        self.world.streets.standing.remove(id);
    }

    fn are_figures_ready(&self) -> bool {
        self.world.people.around.stage.is_ready()
    }

    fn muzzle(&self, cop: &Cop) -> Vec3 {
        squad::muzzle(&self.world.people.around.stage, cop.slot, cop.yaw)
    }

    fn is_down(&self, slot: usize) -> bool {
        let Crowded { town, stage, .. } = &self.world.people.around;
        town.is_cop_down(stage, slot)
    }

    fn is_buried(&self, slot: usize) -> bool {
        let Crowded { town, stage, .. } = &self.world.people.around;
        town.is_cop_buried(stage, slot)
    }

    fn revive(&mut self, slot: usize) {
        let Crowded { town, stage, .. } = &mut self.world.people.around;
        town.revive(stage, slot);
    }

    fn fell(&mut self, slot: usize, dir: Vec3) {
        let mut random = fork(&mut self.world.random);
        among_people(self.world, &mut random, |town, street| town.fell_cop(street, slot, dir.to_array(), 2.));
    }

    fn strike_town(&mut self, from: Vec3, dir: Vec3, reach: f64, random: &mut dyn Random) -> Vec3 {
        let hit = shots::trace(self, from, dir, Trace { range: reach, sees_people: false, ..Trace::default() });
        shots::strike(self, &hit, dir, POLICE_BLOW, random);
        hit.point
    }

    fn show_shot(&mut self, shot: &PoliceShot, shooter: &Cop, distance: f64, random: &mut dyn Random) {
        let shooter = shooter.place();
        let shot = FarShot { name: WeaponName::Pistol, shooter, distance, from: shot.from, ends: vec![shot.to], is_quiet: false };
        self.show_far_shot(&shot, random);
    }

    fn hurt_player(&mut self, wound: f64, cause: &'static str, from: [f64; 2]) {
        if self.world.player.change(|body, health, scene| health.hurt(body, scene, wound, cause)) {
            self.world.police.arrow.struck(from);
        }
    }

    fn player_dead(&self) -> f64 {
        self.world.player.health.life.dead_time()
    }
}
