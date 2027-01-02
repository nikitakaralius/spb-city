//! Весь город в руках сети и боя. Им нужно несколько его сторон сразу: улица под пули, своя машина, погода, общие машины.
//! Каждая сторона берёт мир на один короткий вопрос, поэтому друг другу они не мешают.

use crate::parts::bridge;
use crate::parts::car::fleet::with_fleet;
use crate::parts::car::seats;
use crate::parts::field::Field;
use crate::world::World;
use play::battle::BattleTown;
use play::battle::garage::{Fleet, SharedCar};
use play::battle::orders::Spot;
use play::jet::JetTown;
use play::net::cabin::OwnCar;
use play::net::city::{SharedCity, time_of_day};
use play::net::guest_cars::Yard;
use play::net::protocol::{Daytime, Scene, Weather};
use play::people::Seen;
use play::police::world::PoliceWorld;
use play::shots::{Aftermath, BodyId, LooseThing, PersonId, Push, ShotMap, SolidCar, Spill, Target, Terrain, Thud};
use play::weapon::city::{City, Heard};
use play::weapon::crates::{self, Cell};
use play::weapon::names::WeaponName;
use play::weapon::pack::Pack;
use render::particles::Puff;
use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use shared::math::Vec3;
use shared::random::Random;
use std::cell::RefCell;
use world::physics::driving::CabinPose;
use world::physics::standing::StandingCars;

/// Одна из сторон города. Копии смотрят на один и тот же мир.
#[derive(Clone, Copy)]
pub struct Commons<'b, 'a>(pub &'b RefCell<Field<'a>>);

impl Commons<'_, '_> {
    fn ask<T>(&self, work: impl FnOnce(&Field<'_>) -> T) -> T {
        work(&self.0.borrow())
    }

    fn change<T>(&self, work: impl FnOnce(&mut Field<'_>) -> T) -> T {
        work(&mut self.0.borrow_mut())
    }

    fn in_world<T>(&self, work: impl FnOnce(&mut World) -> T) -> T {
        work(self.0.borrow_mut().world)
    }

    /// Номер своего полицейского, если это он.
    pub fn own_officer(&self, person: PersonId) -> Option<u8> {
        self.ask(|field| field.officer_number(person))
    }
}

impl Terrain for Commons<'_, '_> {
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64> {
        self.ask(|field| field.ground(x, y, below))
    }

    fn has_water(&self, x: f64, y: f64) -> bool {
        self.ask(|field| field.has_water(x, y))
    }

    fn water_level(&self) -> f64 {
        self.ask(|field| field.water_level())
    }
}

impl ShotMap for Commons<'_, '_> {
    fn roof(&self, x: f64, y: f64) -> f64 {
        self.ask(|field| ShotMap::roof(field, x, y))
    }

    fn is_solid(&self, x: f64, y: f64) -> bool {
        self.ask(|field| ShotMap::is_solid(field, x, y))
    }

    fn push_off_cars(&self, x: f64, y: f64) -> [f64; 2] {
        self.ask(|field| field.push_off_cars(x, y))
    }

    fn cars(&self) -> Vec<SolidCar> {
        self.ask(|field| field.cars())
    }

    fn things(&self) -> Vec<LooseThing> {
        self.ask(|field| field.things())
    }

    fn find_person(&self, from: Vec3, dir: Vec3, limit: f64) -> Option<(Target, f64)> {
        self.ask(|field| field.find_person(from, dir, limit))
    }
}

impl Aftermath for Commons<'_, '_> {
    fn emit(&mut self, puff: &Puff) {
        self.change(|field| field.emit(puff));
    }

    fn splash(&mut self, at: Vec3, strength: f64) {
        self.change(|field| field.splash(at, strength));
    }

    fn sound(&mut self, thud: Thud, loudness: f64) {
        self.change(|field| field.sound(thud, loudness));
    }

    fn push(&mut self, body: BodyId, push: Push) {
        self.change(|field| field.push(body, push));
    }

    fn stain(&mut self, spill: Spill, random: &mut dyn Random) {
        self.change(|field| field.stain(spill, random));
    }

    fn hit_person(&mut self, target: &Target, dir: Vec3, force: f64, random: &mut dyn Random) {
        self.change(|field| field.hit_person(target, dir, force, random));
    }

    fn is_down(&self, person: PersonId) -> bool {
        self.ask(|field| Aftermath::is_down(field, person))
    }

    fn is_tough(&self, person: PersonId) -> bool {
        self.ask(|field| field.is_tough(person))
    }

    fn endure(&mut self, person: PersonId, damage: f64) -> bool {
        self.change(|field| field.endure(person, damage))
    }

    fn panic(&mut self, at: Vec3) {
        self.change(|field| field.panic(at));
    }

    fn witness(&mut self, struck: &[PersonId], standing: &[PersonId]) {
        self.change(|field| field.witness(struck, standing));
    }
}

impl crates::Streets for Commons<'_, '_> {
    fn free_at(&self, x: f64, y: f64, room: f64) -> Option<[f64; 2]> {
        self.ask(|field| field.free_at(x, y, room))
    }

    fn has_street(&self, x: f64, y: f64, reach: f64) -> bool {
        self.ask(|field| field.has_street(x, y, reach))
    }
}

impl City for Commons<'_, '_> {
    fn gun_sound(&mut self, heard: Heard, random: &mut dyn Random) {
        self.change(|field| field.gun_sound(heard, random));
    }

    fn whizz(&mut self, closeness: f64, pan: f64) {
        self.change(|field| field.whizz(closeness, pan));
    }

    fn ask_crate(&mut self, cell: Cell) -> bool {
        self.change(|field| field.ask_crate(cell))
    }

    fn ask_things(&mut self, number: u32, pack: &Pack, left: Option<WeaponName>) -> bool {
        self.change(|field| field.ask_things(number, pack, left))
    }
}

impl JetTown for Commons<'_, '_> {
    fn nearby(&self, at: Vec3) -> Vec<Target> {
        self.ask(|field| {
            let crate::parts::people::Crowded { town, folk, crowd, stage, guests } = &field.world.people.around;
            let seen = Seen { ground: field, people: folk, crowd, stage, guests };
            town.nearby(&seen, at.to_array()).iter().map(Into::into).collect()
        })
    }
}

impl BattleTown for Commons<'_, '_> {
    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ask(|field| PoliceWorld::is_inside_building(field, x, y))
    }

    fn roof(&self, x: f64, y: f64) -> f64 {
        ShotMap::roof(self, x, y)
    }
}

impl Yard for Commons<'_, '_> {
    fn lend(&self, work: &mut dyn FnMut(&mut StandingCars)) {
        self.in_world(|world| work(&mut world.streets.standing));
    }
}

impl OwnCar for Commons<'_, '_> {
    fn is_on(&self) -> bool {
        self.ask(|field| field.world.car.vehicle.own.is_driving)
    }

    fn place(&self) -> CabinPose {
        self.ask(|field| {
            let car = &field.world.car.vehicle.state;
            CabinPose { x: car.x, y: car.y, height: car.ground, yaw: car.heading }
        })
    }

    fn velocity(&self) -> [f64; 2] {
        self.ask(|field| [field.world.car.vehicle.state.speed, field.world.car.vehicle.state.side_speed])
    }

    fn model(&self) -> usize {
        self.ask(|field| field.world.car.vehicle.car.garage.model())
    }

    fn is_ready(&mut self) -> bool {
        self.in_world(|world| {
            world.car.wants_cockpit = true;
            world.car.vehicle.is_ready
        })
    }

    fn stop(&mut self) {
        self.in_world(|world| {
            let car = &mut world.car.vehicle.state;
            (car.speed, car.side_speed, car.yaw_rate, car.throttle) = (0., 0., 0., 0.);
        });
    }

    fn leave(&mut self) {
        self.in_world(|world| {
            world.car.vehicle.leave(&mut world.streets.standing);
            world.car.is_wheel_free = false;
        });
    }

    fn vanish(&mut self) {
        self.in_world(|world| {
            world.car.vehicle.drop_wheel();
            world.car.is_wheel_free = false;
        });
    }

    fn exit_spot(&self, car: CabinPose) -> [f64; 3] {
        self.in_world(|world| seats::exit_spot(world, car))
    }

    fn take(&mut self, model: usize, place: CabinPose) -> bool {
        self.in_world(|world| seats::take(world, model, place))
    }

    fn change_seat(&mut self, is_driving: bool) {
        self.in_world(|world| {
            world.car.is_wheel_free = !is_driving;
            world.input.release_all();
        });
    }
}

fn daytime_of(time: TimeOfDay) -> Daytime {
    match time {
        TimeOfDay::Dawn => Daytime::Dawn,
        TimeOfDay::Day => Daytime::Day,
        TimeOfDay::Dusk => Daytime::Dusk,
        TimeOfDay::Autumn => Daytime::Autumn,
        TimeOfDay::White => Daytime::White,
        TimeOfDay::Night => Daytime::Night,
        TimeOfDay::Winter => Daytime::Winter,
        TimeOfDay::Frost => Daytime::Frost,
    }
}

fn weather_of(kind: WeatherKind) -> Weather {
    match kind {
        WeatherKind::Clear => Weather::Clear,
        WeatherKind::Cloud => Weather::Cloud,
        WeatherKind::Rain => Weather::Rain,
        WeatherKind::Storm => Weather::Storm,
        WeatherKind::Snow => Weather::Snow,
        WeatherKind::Aurora => Weather::Aurora,
    }
}

fn kind_of(weather: Weather) -> WeatherKind {
    match weather {
        Weather::Clear => WeatherKind::Clear,
        Weather::Cloud => WeatherKind::Cloud,
        Weather::Rain => WeatherKind::Rain,
        Weather::Storm => WeatherKind::Storm,
        Weather::Snow => WeatherKind::Snow,
        Weather::Aurora => WeatherKind::Aurora,
    }
}

impl SharedCity for Commons<'_, '_> {
    fn scene(&self) -> Scene {
        self.ask(|field| {
            let World { outdoors, ground, .. } = &*field.world;
            Scene {
                daytime: daytime_of(outdoors.day.time()),
                weather: weather_of(outdoors.weather()),
                flooded: outdoors.flood.is_flooding(),
                raised: ground.palace_bridge.is_raising(),
            }
        })
    }

    fn salute_left(&self) -> f64 {
        self.ask(|field| field.world.outdoors.salute_left)
    }

    fn set_flood(&mut self, is_flooded: bool) {
        self.in_world(|world| world.outdoors.set_flood(is_flooded));
    }

    fn finish_flood(&mut self) {
        self.in_world(|world| world.outdoors.finish_flood());
    }

    fn set_daytime(&mut self, daytime: Daytime) {
        self.in_world(|world| world.outdoors.set_time(time_of_day(daytime)));
    }

    fn set_weather(&mut self, weather: Weather) {
        self.in_world(|world| world.outdoors.set_weather(kind_of(weather)));
    }

    fn raise_bridge(&mut self, is_raised: bool) {
        self.in_world(|world| bridge::raise(world, is_raised));
    }

    fn play_salute(&mut self, seconds: f64) {
        self.in_world(|world| world.outdoors.play_salute(seconds));
    }
}

impl Fleet for Commons<'_, '_> {
    fn is_driving(&self) -> bool {
        self.ask(|field| field.world.car.vehicle.own.is_driving)
    }

    fn get_out(&mut self) {
        self.in_world(|world| with_fleet(world, |fleet| fleet.get_out()));
    }

    fn driven(&self) -> Option<u8> {
        self.in_world(|world| with_fleet(world, |fleet| fleet.driven()))
    }

    fn set(&mut self, cars: &[SharedCar]) {
        self.in_world(|world| with_fleet(world, |fleet| fleet.set(cars)));
    }

    fn is_beside(&self, number: u8) -> bool {
        self.in_world(|world| with_fleet(world, |fleet| fleet.is_beside(number)))
    }

    fn board(&mut self, number: u8) -> bool {
        self.in_world(|world| with_fleet(world, |fleet| fleet.board(number)))
    }

    fn place_of(&mut self, number: u8) -> Option<Spot> {
        self.in_world(|world| with_fleet(world, |fleet| fleet.place_of(number)))
    }

    fn hand_over(&mut self, number: u8) {
        self.in_world(|world| with_fleet(world, |fleet| fleet.hand_over(number)));
    }
}
