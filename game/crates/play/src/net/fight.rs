//! Перестрелка: свои выстрелы уходят на сервер, чужие видно и слышно, раны и смерти решает сервер.

use std::collections::HashMap;

use shared::js::hypot;
use shared::math::Vec3;
use shared::random::Random;
use world::physics::driving::Crew;

use super::Movement;
use super::figures::Figures;
use super::guest_cars::{GuestCars, Yard};
use super::guests::{guest_of, person_of};
use super::officers::Officers;
use super::peers::Peers;
use super::protocol::{
    Barrel, Caliber, ClientMessage, Died, Fired, Mode, PlayerId, Ray, Replied, Reply, ServerMessage, Shot, Struck, Weapon, Wounded,
};
use super::rams::CarOwner;
use super::report::ReportedOfficer;
use super::screen::{FightScreen, KillLine};
use crate::kill::{Kill, is_head};
use crate::police::patrol::PoliceShot;
use crate::police::wanted::Crime;
use crate::shots::{Blow, Hit, PersonId, Surface, Target, TargetKind, Trace, strike, trace};
use crate::weapon::catalog::weapon;
use crate::weapon::city::City;
use crate::weapon::far_shot::{FarShot, Listener, direction_to, show_far_shot};
use crate::weapon::gun::ShotReport;
use crate::weapon::modules::voice_of;
use crate::weapon::names::{Barrel as Length, Caliber as Rounds, WeaponName};
use crate::weapon::quads::Tracer;

const CHEST: f64 = 1.35;
const BEYOND: f64 = 0.6;
/// Конец чужой пули известен, поэтому поверхность ищем только возле него.
const SHORT_OF: f64 = 1.5;
const TALL: f64 = 1.84;

/// Кто и что вокруг перестрелки.
pub struct FightScene<'a> {
    pub city: &'a mut dyn City,
    pub random: &'a mut dyn Random,
    pub listener: Listener,
    pub peers: &'a mut Peers,
    pub figures: &'a Figures,
    pub cars: &'a GuestCars,
    pub yard: &'a dyn Yard,
    pub crew: &'a Crew,
    pub officers: &'a mut Officers,
    /// Полиция, которая гонится за этим игроком.
    pub own_force: &'a [ReportedOfficer],
    /// Номер своего полицейского, если это он.
    pub own_officer: &'a dyn Fn(PersonId) -> Option<u8>,
    /// Свои часы, мс.
    pub now: f64,
}

/// Чем кончилась перестрелка за шаг.
#[derive(Clone, Debug, PartialEq)]
pub enum FightEvent {
    Send(ClientMessage),
    /// Следы чужих пуль: `Gun::add_tracers`.
    Tracers(Vec<Tracer>),
    Kill(Kill),
    /// Игрок провинился перед полицией.
    Accuse(Crime),
    /// Сервер решил, сколько здоровья осталось. `from`: откуда прилетело.
    Struck {
        left: u8,
        cause: String,
        is_soft: bool,
        from: Option<[f64; 2]>,
    },
    /// Попала полиция другого игрока.
    HitByPolice {
        from: [f64; 2],
    },
    /// Другой игрок ранил своего полицейского.
    OfficerWounded {
        number: u8,
        damage: u8,
        from: [f64; 2],
    },
}

/// Последний выстрел по игроку.
#[derive(Clone, Copy, Debug)]
struct Aimed {
    is_head: bool,
    distance: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Fight {
    pub screen: FightScreen,
    pub kills: u32,
    aimed: HashMap<PlayerId, Aimed>,
}

fn point_of(ray: &Ray) -> Vec3 {
    Vec3::new(ray.x.into(), ray.height.into(), -f64::from(ray.y))
}

fn ray_to(to: Vec3, CarOwner { target, officer }: CarOwner) -> Ray {
    Ray { x: to.x as f32, y: -to.z as f32, height: to.y as f32, target, officer }
}

fn caliber_of(caliber: Option<Rounds>) -> Caliber {
    match caliber {
        None | Some(Rounds::Own) => Caliber::Own,
        Some(Rounds::Light) => Caliber::Light,
        Some(Rounds::Heavy) => Caliber::Heavy,
        Some(Rounds::Slug) => Caliber::Slug,
        Some(Rounds::Auto) => Caliber::Auto,
    }
}

fn rounds_of(caliber: Caliber) -> Rounds {
    match caliber {
        Caliber::Own => Rounds::Own,
        Caliber::Light => Rounds::Light,
        Caliber::Heavy => Rounds::Heavy,
        Caliber::Slug => Rounds::Slug,
        Caliber::Auto => Rounds::Auto,
    }
}

impl FightScene<'_> {
    fn away(&self, [x, y]: [f64; 2]) -> f64 {
        hypot(&[x - self.listener.x, y - self.listener.y])
    }

    fn is_own(&self, id: PlayerId) -> bool {
        self.peers.own() == Some(id)
    }

    fn owner_of(&self, hit: &Hit) -> CarOwner {
        if let Some(target) = hit.target {
            if matches!(target.kind, TargetKind::Player { .. }) {
                return guest_of(target.id).unwrap_or_default();
            }
            let own = (self.own_officer)(target.id);
            return own.map_or_else(CarOwner::default, |officer| CarOwner { target: self.peers.own().unwrap_or_default(), officer });
        }
        let is_car = hit.surface == Some(Surface::Metal);
        let mut owner = None;
        if is_car {
            self.yard.lend(&mut |standing| owner = self.cars.owner_at(standing, self.crew, hit.point));
        }
        CarOwner { target: owner.unwrap_or_default(), officer: 0 }
    }

    fn place_of(&self, aim: CarOwner) -> Option<Movement> {
        if aim.officer == 0 {
            return self.peers.place(aim.target).copied();
        }
        if self.is_own(aim.target) {
            return self.own_force.iter().find(|officer| officer.number == aim.officer).map(|officer| officer.place);
        }
        self.officers.place(aim).copied()
    }

    /// Пуля долетела: следы на том, во что она попала.
    fn land(&mut self, from: Vec3, to: Vec3, aim: CarOwner, name: WeaponName) {
        if self.is_own(aim.target) && aim.officer == 0 {
            return;
        }
        let dir = direction_to(from, to);
        let rules = weapon(name);
        let blow = Blow { punch: rules.punch, force: rules.force, pellets: rules.pellets.unwrap_or(1) };
        let hit = if let Some(place) = self.place_of(aim).filter(|place| place.mode != Mode::Car) {
            let kind = TargetKind::Player { is_metal: place.mode == Mode::Jet };
            let (id, bottom) = (person_of(aim), place.height);
            let target = Target { id, kind, x: place.x, z: -place.y, bottom, height: TALL, is_down: false, is_grazed: false };
            Hit { surface: Some(Surface::Person), distance: self.away([to.x, -to.z]), point: to, body: None, target: Some(target) }
        } else {
            let length = hypot(&(to - from).to_array());
            let options = Trace { range: length + BEYOND, sees_people: false, start: shared::js::max(0.0, length - SHORT_OF) };
            let hit = trace(&*self.city, from, dir, options);
            Hit { distance: self.away([hit.point.x, -hit.point.z]), ..hit }
        };
        strike(self.city, &hit, dir, blow, self.random);
    }

    fn show(&mut self, shot: &FarShot) -> FightEvent {
        FightEvent::Tracers(show_far_shot(self.city, shot, &self.listener, self.random))
    }
}

impl Fight {
    /// Новый бой или новый вход: счёт с нуля.
    pub fn begin(&mut self) {
        self.kills = 0;
        self.aimed.clear();
    }

    fn remember(&mut self, hits: &[Hit]) {
        let guest =
            |hit: &Hit| hit.target.and_then(|target| guest_of(target.id)).filter(|guest| guest.officer == 0).map(|guest| guest.target);
        for hit in hits {
            let Some(id) = guest(hit) else { continue };
            let is_head = hits.iter().any(|hit| guest(hit) == Some(id) && is_head(hit));
            self.aimed.insert(id, Aimed { is_head, distance: hit.distance });
        }
    }

    /// Полицейский упал от пули этого игрока.
    pub fn felled(&mut self) -> FightEvent {
        self.screen.hit(true);
        FightEvent::Kill(Kill { name: "Полицейский".to_owned(), is_officer: true, ..Kill::default() })
    }

    /// Свой полицейский выстрелил: в этого игрока или в другого.
    pub fn officer_shot(&mut self, shot: &PoliceShot, scene: &mut FightScene) -> FightEvent {
        let &PoliceShot { number, from, to, is_lucky, rival } = shot;
        let target = if is_lucky { rival.or(scene.peers.own()).unwrap_or_default() } else { 0 };
        let aim = CarOwner { target, officer: 0 };
        if is_lucky && rival.is_some() {
            scene.land(from, to, aim, WeaponName::Pistol);
        }
        FightEvent::Send(ClientMessage::Reply(Reply { number, ray: ray_to(to, aim) }))
    }

    /// Игрок выстрелил.
    pub fn shot(&mut self, report: &ShotReport, scene: &mut FightScene) -> Vec<FightEvent> {
        let aims: Vec<CarOwner> = report.hits.iter().map(|hit| scene.owner_of(hit)).collect();
        let mut events = Vec::new();
        let own = scene.peers.own();
        for &aim in aims.iter().filter(|aim| aim.officer != 0 && own != Some(aim.target)) {
            scene.officers.hit(aim, scene.now);
            events.push(FightEvent::Accuse(Crime::Wounded));
        }
        self.remember(&report.hits);
        let barrel = match report.barrel {
            None | Some(Length::Usual) => Barrel::Usual,
            Some(Length::Short) => Barrel::Short,
            Some(Length::Long) => Barrel::Long,
        };
        let rays = report.hits.iter().zip(&aims).map(|(hit, &aim)| ray_to(hit.point, aim)).collect();
        let (weapon, caliber) = (Weapon::from(Some(report.name)), caliber_of(report.caliber));
        events.push(FightEvent::Send(ClientMessage::Shoot(Shot { weapon, caliber, barrel, quiet: report.is_quiet, rays })));
        if aims.iter().any(|aim| *aim != CarOwner::default()) {
            self.screen.hit(false);
        }
        events
    }

    /// Разрыв снаряда самолёта. Первый луч: место разрыва, остальные: кого он задел.
    pub fn blast(&mut self, rays: Vec<Ray>, is_quiet: bool) -> FightEvent {
        if rays.iter().any(|ray| ray.target != 0) {
            self.screen.hit(false);
        }
        let shot = Shot { weapon: Weapon::Empty, caliber: Caliber::Own, barrel: Barrel::Usual, quiet: is_quiet, rays };
        FightEvent::Send(ClientMessage::Shoot(shot))
    }

    fn fired(&self, fired: &Fired, scene: &mut FightScene) -> Vec<FightEvent> {
        let (Some(&shooter), Some(name)) = (scene.peers.place(fired.id), fired.weapon.name()) else { return Vec::new() };
        let chest = Vec3::new(shooter.x, shooter.height + CHEST, -shooter.y);
        let from = scene.figures.muzzle(fired.id.into()).unwrap_or(chest);
        scene.peers.recoil(fired.id);
        let shot = FarShot {
            name: voice_of(name, rounds_of(fired.caliber)),
            shooter: [shooter.x, shooter.y],
            distance: scene.away([shooter.x, shooter.y]),
            from,
            ends: fired.rays.iter().map(point_of).collect(),
            is_quiet: fired.quiet,
        };
        let shown = scene.show(&shot);
        for (ray, &to) in fired.rays.iter().zip(&shot.ends) {
            scene.land(from, to, CarOwner { target: ray.target, officer: ray.officer }, name);
        }
        vec![shown]
    }

    /// Стреляет полиция другого игрока: в него самого или в кого-то ещё в розыске.
    fn replied(&self, &Replied { id, number, ref ray }: &Replied, scene: &mut FightScene) -> Vec<FightEvent> {
        let owner = CarOwner { target: id, officer: number };
        let Some(&shooter) = scene.officers.place(owner) else { return Vec::new() };
        let from = scene.officers.muzzle(owner).unwrap_or(Vec3::new(shooter.x, shooter.height + CHEST, -shooter.y));
        let to = point_of(ray);
        scene.officers.recoil(owner);
        let spot = [shooter.x, shooter.y];
        let distance = scene.away([from.x, -from.z]);
        let shot = FarShot { name: WeaponName::Pistol, shooter: spot, distance, from, ends: vec![to], is_quiet: false };
        let mut events = vec![scene.show(&shot)];
        scene.land(from, to, CarOwner { target: ray.target, officer: ray.officer }, WeaponName::Pistol);
        if scene.is_own(ray.target) {
            events.push(FightEvent::HitByPolice { from: spot });
        }
        events
    }

    fn died(&mut self, &Died { id, by, weapon }: &Died, peers: &Peers) -> Vec<FightEvent> {
        let is_alone = by == 0 || by == id;
        let own = peers.own();
        let is_own_kill = own == Some(by) && !is_alone;
        let mut events = Vec::new();
        if is_own_kill {
            self.kills += 1;
            self.screen.hit(true);
            let aimed = self.aimed.get(&id).filter(|_| weapon != Weapon::Empty);
            let (is_head, distance) = aimed.map_or((false, 0.0), |aimed| (aimed.is_head, aimed.distance));
            events.push(FightEvent::Kill(Kill { name: peers.name(id).to_owned(), is_officer: false, is_head, distance }));
        }
        let name = |player: PlayerId| if own == Some(player) { "Ты" } else { peers.name(player) }.to_owned();
        let is_own = is_own_kill || own == Some(id);
        self.screen.killed(if is_alone {
            let killer = if is_own { "Ты выбываешь".to_owned() } else { format!("{} выбывает", name(id)) };
            KillLine { killer, victim: String::new(), weapon: None, is_own }
        } else {
            KillLine { killer: name(by), victim: name(id), weapon: Some(weapon), is_own }
        });
        events
    }

    pub fn receive(&mut self, message: &ServerMessage, scene: &mut FightScene) -> Vec<FightEvent> {
        let spot = |id: PlayerId| scene.peers.place(id).map(|place| [place.x, place.y]);
        match message {
            ServerMessage::Fired(fired) => self.fired(fired, scene),
            ServerMessage::Replied(replied) => self.replied(replied, scene),
            &ServerMessage::Wounded(Wounded { by, number, damage }) => {
                spot(by).map(|from| FightEvent::OfficerWounded { number, damage, from }).into_iter().collect()
            }
            &ServerMessage::Struck(Struck { by: 0, left }) => {
                vec![FightEvent::Struck { left, cause: "Снаружи круга".to_owned(), is_soft: true, from: None }]
            }
            &ServerMessage::Struck(Struck { by, left }) => {
                vec![FightEvent::Struck {
                    left, cause: format!("Убил игрок {}", scene.peers.name(by)), is_soft: false, from: spot(by)
                }]
            }
            ServerMessage::Died(died) => self.died(died, scene.peers),
            _ => Vec::new(),
        }
    }
}
