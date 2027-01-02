//! Оружие игрока целиком: команды рук, кадр за кадром, что видно и что слышно.

use shared::js::{self, clamp};
use shared::math::Vec3;
use shared::motion::{Follower, PlayerMode, Run};
use shared::view::CameraMatrices;

use super::accuracy::{Accuracy, Sway};
use super::aim::{Aim, WALK};
use super::arsenal::{Arsenal, Outfit};
use super::bags::Bags;
use super::bench::{Bench, BenchView, HAND};
use super::catalog::{Weapon, v, weapon as catalog_weapon};
use super::city::{Bearer, Heard, Moment, Sight};
use super::crates::Crates;
use super::heft::Heft;
use super::hipfire::{Hipfire, scatter};
use super::hud::{Counter, Crosshair, Hud};
use super::idle::{Doing, Idle, heaviness};
use super::kits::Kits;
use super::loot::Loot;
use super::magazine::Rounds;
use super::modules::{Assembled, Modules, Stash, mount};
use super::names::{Barrel, Caliber, GunStep, OptionName, Slot, WeaponName};
use super::parts::{FALL_TIME, FallenMagazine};
use super::picture::{Frame, Picture};
use super::pose::{Holding, Stance, lowered, pose_of, shake_view};
use super::projection::{Placing, direction_to_world, rotate, seen_at};
use super::quads::{TRACER_LIFE, Tracer};
use super::recoil::{Nudge, Recoil};
use super::reload::{Fling, ReloadPose};
use super::search::{Search, SearchView};
use super::shells::Shells;
use super::smoke::Smoke;
use super::sprint::{ShiftTaps, Sprint, free_hand};
use super::swing::Swing;
use super::trigger::{Trigger, TriggerEvent};
use super::unsteady::Movement;
use super::volley::volley;
use crate::shots::Hit;

const LONGEST_FRAME: f64 = 0.05;
/// Модуль защёлкнулся: оружие подпрыгивает и чуть перекатывается в руках.
const SEATED: Nudge = Nudge { lift: 0.012, back: 0.012, pitch: 0.05, roll: 0.11, ..Nudge::NONE };

/// Выстрел игрока: его надо рассказать серверу.
#[derive(Clone, Debug)]
pub struct ShotReport {
    pub name: WeaponName,
    pub hits: Vec<Hit>,
    pub is_quiet: bool,
    pub caliber: Option<Caliber>,
    pub barrel: Option<Barrel>,
}

/// Оружие игрока.
#[derive(Clone)]
pub struct Gun {
    pub(super) is_battle: bool,
    pub arsenal: Arsenal,
    pub modules: Modules,
    pub stash: Stash,
    pub kits: Kits,
    pub bags: Bags,
    pub crates: Crates,
    pub bench: Bench,
    pub search: Search,
    pub hud: Hud,
    pub shells: Shells,
    /// Что нарисовать поверх игры. Пусто, если руки пустые.
    pub picture: Option<Picture>,
    pub(super) trigger: Trigger,
    pub(super) is_aiming: bool,
    pub(super) loot: Loot,
    pub(super) scrolled_at: f64,
    pub(super) taps: ShiftTaps,
    sprint: Sprint,
    tracers: Vec<Tracer>,
    stance: Stance,
    heft: Heft,
    idle: Idle,
    swing: Swing,
    lower: Follower,
    smoke: Smoke,
    hipfire: Hipfire,
    accuracy: Accuracy,
    sway: Sway,
    aim: Aim,
    recoil: Recoil,
    held: Option<Placing>,
    fallen: Vec<FallenMagazine>,
    shots: u32,
    reports: Vec<ShotReport>,
    is_calm: bool,
    is_breathless: bool,
    previous: f64,
}

fn barrel_of(camera: &CameraMatrices, place: &Placing) -> Vec3 {
    direction_to_world(camera, place.forward())
}

/// Точка, которую игрок видит на оружии, в мире.
fn point_of(sight: &Sight, place: &Placing, point: Vec3) -> Vec3 {
    seen_at(&sight.camera, sight.screen.gun_lens(), place.point(point))
}

/// Направление через точку экрана, сдвинутую от прицела.
fn through(camera: &CameraMatrices, [right, up]: [f64; 2]) -> Vec3 {
    let direction = direction_to_world(camera, v(right, up, -1.0));
    let length = js::hypot(&direction.to_array());
    direction.map(|value| value / length)
}

fn hip_of(weapon: &Weapon) -> Placing {
    Placing::new(weapon.at, weapon.turn)
}

impl Bearer {
    /// Руки свободны для оружия и вещей.
    pub fn can_use_hands(&self) -> bool {
        matches!(self.mode, PlayerMode::Walk | PlayerMode::Roof | PlayerMode::Top | PlayerMode::Boat) && !self.is_occupied
    }
}

impl Gun {
    /// `outfit`: с чем начать, `now`: часы игры в мс. В бою руки обычно пустые, а в ящиках лежит другое.
    pub fn new(is_battle: bool, outfit: Outfit, now: f64) -> Self {
        let arsenal = Arsenal::new(outfit);
        let first = arsenal.slots().first().copied().flatten();
        Self {
            is_battle,
            modules: Modules::default(),
            stash: Stash::new(!is_battle),
            kits: Kits::default(),
            bags: Bags::default(),
            crates: Crates::new(is_battle),
            bench: Bench::default(),
            search: Search::default(),
            hud: Hud::default(),
            shells: Shells::default(),
            picture: None,
            trigger: Trigger::with(first),
            is_aiming: false,
            loot: Loot::new(is_battle),
            scrolled_at: 0.0,
            taps: ShiftTaps::default(),
            sprint: Sprint::new(if is_battle { Run::BATTLE } else { Run::CITY }),
            tracers: Vec::new(),
            stance: Stance::default(),
            heft: Heft::default(),
            idle: Idle::default(),
            swing: Swing::default(),
            lower: Follower::default(),
            smoke: Smoke::default(),
            hipfire: Hipfire::default(),
            accuracy: Accuracy::default(),
            sway: Sway::default(),
            aim: Aim::default(),
            recoil: Recoil::new(first.unwrap_or(WeaponName::Pistol)),
            held: None,
            fallen: Vec::new(),
            shots: 0,
            reports: Vec::new(),
            is_calm: false,
            is_breathless: false,
            previous: now,
            arsenal,
        }
    }

    /// Обычное начало: пистолет в городе, пустые руки в бою.
    pub fn start(is_battle: bool, now: f64) -> Self {
        Self::new(is_battle, if is_battle { Outfit::bare() } else { Outfit::start() }, now)
    }

    /// Оружие в руках.
    pub const fn name(&self) -> Option<WeaponName> {
        self.trigger.name
    }

    /// Оно же со всеми модулями.
    pub(super) fn built(&self) -> Option<(WeaponName, std::rc::Rc<Assembled>)> {
        self.trigger.name.map(|name| (name, self.modules.of(name)))
    }

    pub fn is_armed(&self, player: &Bearer) -> bool {
        self.trigger.name.is_some() && player.can_use_hands()
    }

    pub fn is_reloading(&self) -> bool {
        self.trigger.reload.is_some()
    }

    /// Игрок роется в рюкзаке или ящике.
    pub const fn is_searching(&self) -> bool {
        self.search.is_open()
    }

    /// Сколько раз игрок выстрелил.
    pub const fn shots(&self) -> u32 {
        self.shots
    }

    /// Выстрелы, о которых ещё не рассказали серверу.
    pub fn take_reports(&mut self) -> Vec<ShotReport> {
        std::mem::take(&mut self.reports)
    }

    /// Следы чужих пуль, см. `far_shot`.
    pub fn add_tracers(&mut self, tracers: impl IntoIterator<Item = Tracer>) {
        self.tracers.extend(tracers);
    }

    fn cone(&self, name: WeaponName, built: &Assembled, player: &Bearer) -> f64 {
        let (factors, footing) = (&built.factors, &player.footing);
        let hip = self.hipfire.cone(name) * footing.steadiness() * factors.hip;
        let aimed = self.accuracy.cone(name, footing.crouched) * factors.cone;
        hip + (aimed - hip) * self.aim.value()
    }

    fn place_now(&self, weapon: &Weapon) -> Placing {
        self.held.unwrap_or_else(|| hip_of(weapon))
    }

    fn eject(&mut self, moment: &mut Moment) {
        let Some((name, built)) = self.built() else { return };
        let (weapon, camera) = (&built.weapon, &moment.sight.camera);
        let place = self.place_now(weapon);
        let axis = |axis: Vec3| direction_to_world(camera, rotate(axis, place.turn));
        let [right, up, back] = [axis(v(1.0, 0.0, 0.0)), axis(v(0.0, 1.0, 0.0)), axis(v(0.0, 0.0, 1.0))];
        let [aside, above, behind] = [2.3, 1.7, 0.35].map(|speed| speed * weapon.toss * (0.8 + moment.random.unit() * 0.4));
        let speed = right * aside + up * above + back * behind;
        self.shells.add(name, point_of(moment.sight, &place, weapon.port), speed, moment.player.look.yaw, moment.random);
    }

    fn shoot(&mut self, moment: &mut Moment) {
        let Some((name, built)) = self.built() else { return };
        let (weapon, sight) = (&built.weapon, moment.sight);
        let place = self.place_now(weapon);
        let muzzle = point_of(sight, &place, weapon.muzzle);
        let cone = self.cone(name, &built, moment.player);
        let pellets = weapon.pellets.unwrap_or(1);
        let directions: Vec<Vec3> = (0..pellets).map(|_| through(&sight.camera, scatter(cone, moment.random))).collect();
        let hits = volley(moment.city, weapon, sight.eye(), &directions, moment.random);
        self.tracers.extend(hits.iter().map(|hit| Tracer { from: muzzle, to: hit.point, age: 0.0 }));
        self.shots += 1;
        self.reports.push(ShotReport { name, hits, is_quiet: weapon.quiet, caliber: weapon.caliber, barrel: weapon.barrel });
        if weapon.cycle.is_none() {
            self.eject(moment);
        }
        self.stance.slide = 1.0;
        self.stance.flash = 1.0;
        self.stance.flash_turn = moment.random.unit() * 3.0;
        self.recoil.shot(built.factors.kick, moment.random);
        self.sprint.interrupt(&mut self.taps);
        self.hipfire.shot(name);
        self.accuracy.shot(name);
        self.smoke.shot(muzzle, barrel_of(&sight.camera, &place), weapon.smoke, moment.random);
        self.stance.rise += weapon.climb * (0.8 + moment.random.unit() * 0.4);
        moment.player.look.yaw += moment.random.spread(weapon.climb * 0.45);
        moment.hear(if weapon.quiet { GunStep::Quiet } else { GunStep::Shot }, weapon.voice.or(Some(name)));
    }

    fn drop_magazine(&mut self, fling: Fling) {
        if let (Some(held), Some((name, built))) = (self.held, self.built()) {
            self.fallen.push(FallenMagazine { name, part: built.magazine, fling, held, age: 0.0 });
        }
    }

    fn react(&mut self, moment: &mut Moment, events: Vec<TriggerEvent>) {
        for event in events {
            match event {
                TriggerEvent::Sound(step) => moment.hear(step, self.trigger.name),
                TriggerEvent::Nudge(nudge) => self.recoil.nudge(nudge),
                TriggerEvent::Pump(stage) => self.recoil.pump(stage),
                TriggerEvent::Drop(fling) => self.drop_magazine(fling),
                TriggerEvent::Eject => self.eject(moment),
                TriggerEvent::Shot => self.shoot(moment),
                TriggerEvent::Reload => self.reload(moment.player),
            }
        }
    }

    pub fn reload(&mut self, player: &Bearer) {
        if !self.is_armed(player) || self.bench.is_open() {
            return;
        }
        if let Some((name, built)) = self.built() {
            self.trigger.begin_reload(&built.weapon, self.arsenal.rounds(name));
        }
    }

    /// Нажали на спуск. В открытом меню это выбор вещи или модуля.
    pub fn pull(&mut self, moment: &mut Moment) {
        if self.is_searching() {
            return self.choose(moment);
        }
        if self.bench.is_open() {
            return self.fit_chosen(moment);
        }
        if let Some((name, built)) = self.built() {
            let events = self.trigger.pull(&built.weapon, self.arsenal.rounds(name));
            self.react(moment, events);
        }
    }

    pub fn release(&mut self, player: &Bearer) {
        if self.is_armed(player) {
            let built = self.built();
            self.trigger.release(built.as_ref().map(|(_, built)| &built.weapon), self.sprint.is_ready());
        }
    }

    /// Ставит модуль, выбранный на крестовине.
    fn fit_chosen(&mut self, moment: &mut Moment) {
        if let Some((name, slot, option)) = self.bench.choice() {
            self.fit(moment, name, slot, option);
        }
    }

    pub fn fit(&mut self, moment: &mut Moment, name: WeaponName, slot: Slot, option: OptionName) {
        if !self.stash.has(name, slot, option) || !self.modules.fit(name, slot, option) {
            return moment.hear(GunStep::Dry, Some(name));
        }
        self.refit(name);
        moment.hear(GunStep::MagazineIn, Some(name));
        self.recoil.nudge(SEATED);
    }

    fn refit(&mut self, name: WeaponName) {
        let capacity = self.modules.of(name).weapon.capacity;
        self.arsenal.rounds_mut(name).refit(capacity);
    }

    /// Оружие осматривают только стоя на своих ногах с готовым к стрельбе стволом.
    pub fn inspect(&mut self, moment: &Moment) {
        let Some(name) = self.trigger.name.filter(|_| self.is_armed(moment.player)) else { return };
        if self.is_reloading() || self.is_aiming {
            return;
        }
        self.search.close();
        if self.bench.press(name, moment.now, &self.modules, moment.sight.screen) {
            self.stash.look(name);
        }
    }

    /// Берёт оружие в руки или убирает его.
    pub(super) fn hold(&mut self, moment: &mut Moment, name: Option<WeaponName>) {
        self.bench.close();
        let weapon = name.map(catalog_weapon);
        let rounds = name.map_or(Rounds::EMPTY, |name| self.arsenal.rounds(name));
        self.trigger.take(name.zip(weapon.as_ref()).map(|(name, weapon)| (name, weapon, rounds)));
        self.stance.take_in_hands(weapon.as_ref());
        if let Some(name) = name {
            self.recoil = Recoil::new(name);
        }
        self.fallen.clear();
        self.aim.reset();
        self.hipfire.reset();
        self.accuracy.reset();
        self.smoke.cool();
        if name.is_some() {
            moment.hear(GunStep::Raise, name);
        }
    }

    /// Достаёт оружие. Если оно уже в руках, убирает его.
    pub fn select(&mut self, moment: &mut Moment, name: WeaponName) {
        if self.arsenal.has(name) {
            self.hold(moment, (self.trigger.name != Some(name)).then_some(name));
        }
    }

    /// С телефона крестовину не открыть, поэтому там находки сами встают на пустые места.
    pub(super) fn dress(&mut self, name: WeaponName, is_touch: bool) {
        if self.is_battle && is_touch {
            for (slot, option) in self.stash.spare(name, self.modules.fitted(name)) {
                self.modules.fit(name, slot, option);
            }
        }
        self.refit(name);
    }

    /// Целиться или перестать.
    pub fn set_aim(&mut self, is_on: bool, player: &Bearer) {
        if is_on && self.is_searching() {
            return self.search.close();
        }
        if is_on {
            self.bench.close();
        }
        self.is_aiming = is_on && player.footing.can_aim();
    }

    /// Мышь ушла из игры: палец со спуска, оружие от глаза.
    pub fn let_go(&mut self) {
        self.bench.close();
        self.trigger.pulled = false;
        self.is_aiming = false;
    }

    fn put_away(&mut self) {
        self.let_go();
        self.tracers.clear();
        self.trigger.reload = None;
        self.aim.reset();
        self.smoke.clear();
        self.picture = None;
    }

    /// Двигает оружие в руках на этот кадр. Отдаёт его место.
    fn carry(&mut self, moment: &mut Moment, name: WeaponName, built: &Assembled, pose: &ReloadPose, dt: f64) -> Placing {
        let (weapon, view, sight) = (&built.weapon, &built.view, moment.sight);
        let (mode, footing, phase) = (moment.player.mode, moment.player.footing, moment.player.phase);
        self.recoil.step(dt);
        self.aim.step(view.time, self.is_aiming && !self.is_reloading() && self.stance.raise > 0.6, dt);
        let aim = self.aim.value();
        self.stance.follow_pose(pose, dt);
        moment.player.look.pitch = self.stance.climb_view(moment.player.look.pitch, dt);
        self.bench.step(dt, sight.screen);
        let speed = footing.shaky_speed(self.stance.follow_player(moment.player.look, dt));
        self.sprint.step(moment.now, dt, speed, self.is_reloading());
        let motion = Movement { speed, air: mode == PlayerMode::Walk && moment.player.is_airborne };
        self.hipfire.step(name, dt, motion);
        self.accuracy.step(name, dt, motion);
        self.sway.step(dt, self.is_breathless && aim > 0.5);
        let leaned = footing.lean(self.sprint.place(name, hip_of(weapon), phase));
        let carried = self.bench.place(leaned, mount(name).away);
        let holding = Holding {
            view,
            carried,
            recoil: &self.recoil,
            aim,
            carry: self.sprint.carry(),
            breadth: sight.screen.breadth(),
            phase,
            speed,
            dt,
        };
        let held = self.stance.hold(&holding);
        let yaw = moment.player.look.yaw;
        self.lower.step(if self.is_searching() { 1.0 } else { 0.0 }, dt);
        self.heft.step(dt, (mode == PlayerMode::Walk).then_some(moment.player.velocity), yaw);
        let busy = aim > 0.0
            || self.trigger.pulled
            || self.stance.flash > 0.0
            || self.is_reloading()
            || self.bench.is_open()
            || self.is_searching()
            || self.stance.raise < 0.9
            || self.sprint.carry() > 0.05;
        let weight = heaviness(view.time);
        self.idle.step(dt, Doing { speed, busy, crouched: footing.crouched, weight }, moment.random);
        self.swing.step(dt, yaw, weight);
        let held = self.heft.place(lowered(held, self.lower.value()), aim);
        let held = self.idle.place(self.swing.place(held, aim));
        self.smoke.step(dt, point_of(sight, &held, weapon.muzzle), barrel_of(&sight.camera, &held));
        held
    }

    fn crosshair(&self, name: WeaponName, built: &Assembled, moment: &Moment) -> Crosshair {
        let free = |share: f64| clamp(1.0 - share, 0.0, 1.0);
        let opacity = clamp(1.0 - self.aim.value() * 2.0, 0.0, 1.0) * free(self.lower.value()) * free(self.sprint.carry());
        let gap = (self.cone(name, built, moment.player) * moment.sight.zoom() * moment.sight.screen.height) / 2.0;
        Crosshair { opacity, gap }
    }

    fn play(&mut self, moment: &mut Moment, dt: f64) {
        let Some((name, built)) = self.built() else { return };
        let is_ready = self.sprint.is_ready() && !self.bench.is_open() && !self.is_searching();
        let events = self.trigger.step(&built.weapon, self.arsenal.rounds_mut(name), dt, is_ready);
        self.react(moment, events);
        if self.is_reloading() {
            self.bench.close();
        }
        let mut pose = pose_of(&built.weapon, self.trigger.reload.as_ref());
        if self.bench.is_open() {
            pose.hand = HAND;
        }
        let held = self.carry(moment, name, &built, &pose, dt);
        self.held = Some(held);
        self.hud.crosshair = self.crosshair(name, &built, moment);
        self.fallen.retain_mut(|fallen| {
            fallen.age += dt;
            fallen.age < FALL_TIME
        });
        self.tracers.retain_mut(|tracer| {
            tracer.age += dt;
            tracer.age < TRACER_LIFE
        });
        let frame = Frame {
            name,
            trigger: &self.trigger,
            tracers: &self.tracers,
            built: &built,
            stance: &self.stance,
            held,
            magazine: pose.magazine,
            free_hand: (free_hand(moment.player.phase), self.sprint.raise()),
            aim: self.aim.value(),
            smoke: &self.smoke,
            fallen: &self.fallen,
        };
        self.picture = Some(frame.picture(moment.sight, moment.random));
    }

    /// Один кадр. Камера ещё от прошлого кадра, как и в старой игре.
    pub fn step(&mut self, moment: &mut Moment) {
        let dt = js::min(LONGEST_FRAME, (moment.now - self.previous) / 1000.0);
        self.previous = moment.now;
        let place = moment.place();
        self.shells.step(dt, moment.city, place, moment.random, &mut |city, landed, random| {
            city.gun_sound(Heard { loudness: landed.loudness, ..Heard::new(GunStep::Casing, Some(landed.name)) }, random);
        });
        self.is_aiming &= moment.player.footing.can_aim();
        let is_armed = self.is_armed(moment.player);
        let is_list_shown = moment.player.can_use_hands() && !moment.sight.is_touch;
        self.hud.is_armed = is_armed;
        self.hud.show_list(is_list_shown, self.arsenal.slots(), self.trigger.name, moment.now);
        self.hud.fit = self.trigger.name.filter(|_| is_armed).map(|name| self.stash.has_news(name));
        self.hud.kits = self.is_battle.then_some(self.kits);
        self.step_loot(moment, dt);
        self.hud.counter = self.built().filter(|_| is_armed).map(|(name, built)| Counter {
            rounds: self.arsenal.rounds(name),
            capacity: built.weapon.capacity,
            is_reloading: self.is_reloading(),
        });
        if is_armed {
            self.play(moment, dt);
        } else {
            self.put_away();
            self.sprint.step(moment.now, dt, 0.0, false);
        }
    }

    /// Начало боя: с чем начинали, ящики полны, сумок нет.
    pub fn reset(&mut self, moment: &mut Moment) {
        self.arsenal.reset();
        WeaponName::ALL.iter().for_each(|&name| self.modules.reset(name));
        self.reset_loot();
        self.put_away();
        let first = self.arsenal.slots().first().copied().flatten();
        self.hold(moment, first);
    }

    /// Пока `true`, игрок не бегает.
    pub const fn keep_calm(&mut self, is_on: bool) {
        self.is_calm = is_on;
    }

    /// Пока `true`, прицел почти не гуляет, но дыхания хватает ненадолго.
    pub const fn hold_breath(&mut self, is_on: bool) {
        self.is_breathless = is_on;
    }

    /// Игрок просит бежать. Отвечает, бежит ли он.
    pub fn ask_run(&mut self, now: f64, player: &Bearer, is_wanted: bool, forward: f64) -> bool {
        let is_busy = self.is_armed(player) && (self.is_aiming || self.trigger.pulled || self.bench.is_open());
        self.sprint.ask(now, is_wanted && !self.is_calm, forward, is_busy, &mut self.taps)
    }

    /// Во сколько раз игрок с этим оружием бежит быстрее или медленнее обычного.
    pub fn agility(&self, player: &Bearer) -> f64 {
        self.built().filter(|_| player.can_use_hands()).map_or(1.0, |(_, built)| built.factors.pace)
    }

    /// Доля от бега движка.
    pub fn boost(&self, player: &Bearer) -> f64 {
        self.sprint.boost() * self.agility(player)
    }

    pub fn look_speed(&self, player: &Bearer) -> f64 {
        if self.bench.is_open() || self.is_searching() {
            return 0.0;
        }
        self.built().filter(|_| player.can_use_hands()).map_or(1.0, |(_, built)| 1.0 - built.view.zoom * self.aim.value())
    }

    pub fn walk_speed(&self, player: &Bearer) -> f64 {
        if self.is_armed(player) { 1.0 - (1.0 - WALK) * self.aim.value() } else { 1.0 }
    }

    /// Целится ли игрок.
    pub fn is_aiming(&self, player: &Bearer) -> bool {
        self.is_armed(player) && self.is_aiming
    }

    /// Углы камеры с оружием в руках (наклон, поворот, крен) и во сколько раз изменить угол обзора.
    pub fn shake(&self, player: &Bearer, angles: Vec3) -> (Vec3, f64) {
        let Some((name, built)) = self.built().filter(|_| player.can_use_hands()) else { return (angles, 1.0) };
        let (shake, aim) = (self.recoil.view(), self.aim.value());
        let zoom = (1.0 + shake.zoom) * (1.0 - built.view.zoom * aim);
        let steady = built.factors.sway * aim;
        let [up, aside] = self.sway.turn(name, player.footing.crouched, self.accuracy.moving()).map(|value| value * steady);
        let wandered = v(angles.x + up, angles.y + aside, angles.z);
        (shake_view(wandered, self.stance.tilt, shake.turn, self.sprint.look(player.phase), aim), zoom)
    }

    /// Крестовина с модулями, если она открыта.
    pub fn bench_view(&self, sight: &Sight) -> Option<BenchView> {
        self.bench.view(&self.modules, &self.stash, self.held.as_ref()?, sight.screen)
    }

    /// Меню рюкзака, если оно открыто. Камера должна уже стоять на месте кадра.
    pub fn search_view(&self, sight: &Sight) -> Option<SearchView> {
        self.search.view(sight)
    }
}
