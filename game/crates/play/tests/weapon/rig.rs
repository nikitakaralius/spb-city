//! Поддельный город и руки игрока: то же, что `client/tests/support/weapon-rig.ts` и `game.ts`.

use std::f64::consts::PI;

use play::shots::*;
use play::weapon::arsenal::Outfit;
use play::weapon::city::{Bearer, City, Heard, Moment, Sight};
use play::weapon::crates::{Cell, Streets};
use play::weapon::gun::Gun;
use play::weapon::input::{Button, Key, KeyPress};
use play::weapon::lean::Footing;
use play::weapon::light::SkyColors;
use play::weapon::magazine::Rounds;
use play::weapon::modules::standard_magazine;
use play::weapon::names::{GunStep, Part, WeaponName};
use play::weapon::pack::Pack;
use play::weapon::picture::{DrawnPart, GunDraw, Picture};
use play::weapon::pose::Looker;
use play::weapon::projection::Size;
use render::particles::Puff;
use serde_json::{Value, json};
use shared::js::{self, cos, hypot, pow, sin};
use shared::math::{Mat4, Vec3};
use shared::motion::PlayerMode;
use shared::random::{Random, SeededRandom};
use shared::view::CameraMatrices;

pub type Height = fn(f64, f64) -> f64;

pub const EYE: Vec3 = Vec3::new(0.0, 1.72, 0.0);
const FALL_TIME: f64 = 0.45;
const VOLLEY: f64 = 0.05;
const TALL: f64 = 1.8;

/// Прохожий в `y` метрах перед стрелком.
#[derive(Clone, Debug)]
pub struct Man {
    pub x: f64,
    pub y: f64,
    pub since: Option<f64>,
    sign: f64,
    bled: bool,
}

pub fn man(y: f64) -> Man {
    Man { x: 0.0, y, since: None, sign: 1.0, bled: false }
}

#[derive(Clone)]
pub struct Town {
    pub roof: Height,
    pub inside: fn(f64, f64) -> bool,
    pub ground: Option<f64>,
    pub water: bool,
    pub water_level: f64,
    pub parked: fn(f64, f64) -> [f64; 2],
    pub cars: Vec<SolidCar>,
    pub things: Vec<LooseThing>,
    pub men: Vec<Man>,
    pub guest: Option<Target>,
    /// Здоровье живучих людей. Пусто: все падают с первой пули.
    pub health: Option<f64>,
    pub has_crates: bool,
    pub has_server: bool,
    pub log: Vec<Value>,
    pub heard: Vec<Heard>,
    pub pushes: Vec<Push>,
    pub damage: Vec<f64>,
    pub witnessed: Vec<(usize, usize)>,
    pub panics: u32,
    pub asked: Vec<Cell>,
    pub asked_things: Vec<(u32, Pack, Option<WeaponName>)>,
    pub pools: Pools,
    pub time: f64,
}

impl Default for Town {
    fn default() -> Self {
        Self {
            roof: |_, _| -1.0,
            inside: |_, _| false,
            ground: Some(0.0),
            water: false,
            water_level: -1.5,
            parked: |x, y| [x, y],
            cars: Vec::new(),
            things: Vec::new(),
            men: Vec::new(),
            guest: None,
            health: None,
            has_crates: false,
            has_server: false,
            log: Vec::new(),
            heard: Vec::new(),
            pushes: Vec::new(),
            damage: Vec::new(),
            witnessed: Vec::new(),
            panics: 0,
            asked: Vec::new(),
            asked_things: Vec::new(),
            pools: Pools::default(),
            time: 100.0,
        }
    }
}

fn hit_cylinder(from: Vec3, dir: Vec3, target: &Target, radius: f64) -> Option<f64> {
    let (dx, dz) = (from.x - target.x, from.z - target.z);
    let steep = dir.x * dir.x + dir.z * dir.z;
    let approach = dx * dir.x + dz * dir.z;
    let root = approach * approach - steep * (dx * dx + dz * dz - radius * radius);
    if steep < 1e-6 || root < 0.0 {
        return None;
    }
    let (near, far) = (js::max(0.0, (-approach - root.sqrt()) / steep), (-approach + root.sqrt()) / steep);
    let (enter, leave) = (from.y + dir.y * near, from.y + dir.y * far);
    (far >= 0.0 && enter.max(leave) >= target.bottom && enter.min(leave) <= target.bottom + target.height).then_some(near)
}

impl Town {
    fn target(&self, index: usize) -> Target {
        let man = &self.men[index];
        Target {
            id: PersonId(index as u64),
            kind: TargetKind::Crowd,
            x: man.x,
            z: -man.y,
            bottom: 0.17,
            height: TALL,
            is_down: man.since.is_some(),
            is_grazed: false,
        }
    }

    fn splatter(&mut self, target: &Target, dir: Vec3, count: u32, random: &mut dyn Random) {
        let length = hypot(&[dir.x, dir.z]);
        let (along_x, along_z) = (dir.x / length, dir.z / length);
        for i in 0..count {
            let is_ahead = f64::from(i) < f64::from(count) * 0.75;
            let far = if is_ahead { 0.5 + pow(random.unit(), 1.5) * 3.2 } else { -0.3 - random.unit() * 1.2 };
            let side = (random.unit() - 0.5) * (0.5 + far.abs() * 0.7);
            let size = (0.07 + pow(random.unit(), 2.0) * 0.28) * target.height * 0.6;
            let (x, z) = (target.x + along_x * far - along_z * side, target.z + along_z * far + along_x * side);
            let spill = Spill { x, y: target.bottom, z, size, grow: 0.12, normal: None, delay: 0.15 + far.abs() * 0.12 };
            self.pools.add(spill, self.time, random);
        }
    }

    /// Упавшие истекают кровью. Из случая берётся только размер лужи.
    fn step_people(&mut self, random: &mut dyn Random) {
        for index in 0..self.men.len() {
            let bottom = self.target(index).bottom;
            let man = &mut self.men[index];
            if man.bled || man.since.is_none_or(|since| self.time - since <= FALL_TIME) {
                continue;
            }
            man.bled = true;
            let z = -man.y - man.sign * 0.62 * TALL;
            let spill = Spill { x: man.x, y: bottom, z, size: 0.95 + random.unit() * 0.35, grow: 5.0, normal: None, delay: 0.0 };
            self.pools.add(spill, self.time, random);
        }
    }

    pub fn calls(&self, name: &str) -> Vec<&Value> {
        self.log.iter().filter(|entry| entry[0] == name).collect()
    }

    pub fn thuds(&self) -> Vec<&str> {
        self.calls("SN.hit").iter().filter_map(|entry| entry[1].as_str()).collect()
    }
}

impl Terrain for Town {
    fn ground(&self, _: f64, _: f64, _: Option<f64>) -> Option<f64> {
        self.ground
    }

    fn has_water(&self, _: f64, _: f64) -> bool {
        self.water
    }

    fn water_level(&self) -> f64 {
        self.water_level
    }
}

impl ShotMap for Town {
    fn roof(&self, x: f64, y: f64) -> f64 {
        (self.roof)(x, y)
    }

    fn is_solid(&self, x: f64, y: f64) -> bool {
        (self.inside)(x, y)
    }

    fn push_off_cars(&self, x: f64, y: f64) -> [f64; 2] {
        (self.parked)(x, y)
    }

    fn cars(&self) -> Vec<SolidCar> {
        self.cars.clone()
    }

    fn things(&self) -> Vec<LooseThing> {
        self.things.clone()
    }

    fn find_person(&self, from: Vec3, dir: Vec3, limit: f64) -> Option<(Target, f64)> {
        let men = (0..self.men.len()).map(|index| (self.target(index), 0.27));
        let hit = |(target, radius): (Target, f64)| Some((target, hit_cylinder(from, dir, &target, radius)?));
        let hits = men.chain(self.guest.map(|guest| (guest, 0.3))).filter_map(hit);
        hits.filter(|(_, away)| *away < limit).min_by(|(_, a), (_, b)| a.total_cmp(b))
    }
}

impl Aftermath for Town {
    fn emit(&mut self, puff: &Puff) {
        let Puff { count, place, velocity, spread, size, life, gravity, color: [red, green, blue], alpha } = *puff;
        let velocity = velocity.to_array().map(|value| value + 0.0);
        self.log.push(json!([
            "DB.emit",
            count,
            place.x,
            place.y,
            place.z,
            velocity[0],
            velocity[1],
            velocity[2],
            spread,
            size,
            life,
            gravity,
            red,
            green,
            blue,
            alpha
        ]));
    }

    fn splash(&mut self, at: Vec3, strength: f64) {
        self.log.push(json!(["DB.splash", at.x, at.y, at.z, strength]));
    }

    fn sound(&mut self, thud: Thud, loudness: f64) {
        self.log.push(json!(["SN.hit", thud.key(), loudness]));
    }

    fn push(&mut self, _: BodyId, push: Push) {
        self.pushes.push(push);
    }

    fn stain(&mut self, spill: Spill, random: &mut dyn Random) {
        self.pools.add(spill, self.time, random);
    }

    fn hit_person(&mut self, target: &Target, dir: Vec3, _: f64, random: &mut dyn Random) {
        if target.is_grazed || target.kind != TargetKind::Crowd {
            return self.splatter(target, dir, 3, random);
        }
        let index = target.id.0 as usize;
        if let Some(since) = self.men[index].since {
            if self.time - since > VOLLEY {
                self.splatter(target, dir, 3, random);
            }
            return;
        }
        self.men[index].since = Some(self.time);
        self.men[index].sign = if dir.z < 0.0 { 1.0 } else { -1.0 };
        self.log.push(json!(["SN.ouch", random.unit()]));
        self.splatter(target, dir, 16, random);
    }

    fn is_down(&self, person: PersonId) -> bool {
        self.men[person.0 as usize].since.is_some()
    }

    fn is_tough(&self, _: PersonId) -> bool {
        self.health.is_some()
    }

    fn endure(&mut self, _: PersonId, damage: f64) -> bool {
        self.damage.push(js::round(damage));
        let health = self.health.as_mut().expect("спрашивают только живучих");
        *health -= damage;
        *health > 0.0
    }

    fn panic(&mut self, _: Vec3) {
        self.panics += 1;
    }

    fn witness(&mut self, struck: &[PersonId], standing: &[PersonId]) {
        self.witnessed.push((struck.len(), standing.len()));
    }
}

impl Streets for Town {
    fn free_at(&self, x: f64, y: f64, _: f64) -> Option<[f64; 2]> {
        self.has_crates.then_some([x, y])
    }

    fn has_street(&self, _: f64, _: f64, _: f64) -> bool {
        true
    }
}

impl City for Town {
    /// В старой игре каждый звук дважды спрашивал случай: какую запись взять и насколько её ускорить.
    fn gun_sound(&mut self, heard: Heard, random: &mut dyn Random) {
        random.unit();
        random.unit();
        self.heard.push(heard);
    }

    fn whizz(&mut self, closeness: f64, pan: f64) {
        self.log.push(json!(["whizz", closeness, pan]));
    }

    fn ask_crate(&mut self, cell: Cell) -> bool {
        self.asked.push(cell);
        self.has_server
    }

    fn ask_things(&mut self, number: u32, pack: &Pack, left: Option<WeaponName>) -> bool {
        self.asked_things.push((number, pack.clone(), left));
        self.has_server
    }
}

/// Случай, который можно выключить: тогда пули летят точно в середину.
#[derive(Clone)]
pub struct Luck {
    seeded: SeededRandom,
    pub is_off: bool,
    spent: u32,
    /// Перед каким по счёту числом кадра и сколько чисел заберёт three.js.
    theft: Option<(u32, u32)>,
}

impl Luck {
    fn burn(&mut self, count: u32) {
        for _ in 0..count {
            self.seeded.unit();
        }
    }
}

impl Random for Luck {
    fn unit(&mut self) -> f64 {
        if let Some((_, count)) = self.theft.take_if(|(at, _)| *at == self.spent) {
            self.burn(count);
        }
        self.spent += 1;
        if self.is_off { 0.0 } else { self.seeded.unit() }
    }
}

/// Имя детали в эталоне. Там у оружия поддельные модели: прочих деталей в них нет.
pub fn mesh_name(name: WeaponName, part: Part) -> Option<String> {
    match part {
        Part::Frame | Part::Slide => Some(format!("{} {}", name.key(), part.key())),
        part if part == standard_magazine(name) => Some(format!("{} magazine", name.key())),
        Part::Bead => Some("bead".to_owned()),
        Part::Hand | Part::OpenHand => Some("hand".to_owned()),
        _ => None,
    }
}

/// Старая игра рисовала через three.js, а он берёт по четыре числа из того же случая на имя каждой своей вещи.
/// Без этого числа выстрелов в эталоне не повторить.
#[derive(Clone, Default)]
struct Three {
    uploaded: Vec<WeaponName>,
    solids: usize,
    /// Сколько чисел помещается в каждую сетку спрайтов.
    sprites: Vec<usize>,
}

impl Three {
    const NAME: u32 = 4;
    /// Холст, шейдеры и пробный кадр.
    const START: u32 = 21 * Self::NAME;

    fn upload(&mut self, name: WeaponName) -> u32 {
        if self.uploaded.contains(&name) {
            return 0;
        }
        self.uploaded.push(name);
        let parts = match name {
            WeaponName::Pistol => 9,
            WeaponName::Rifle => 15,
            WeaponName::Shotgun => 11,
            _ => 0,
        };
        parts * 2 * Self::NAME
    }

    fn sprite(&mut self, index: usize, values: usize) -> u32 {
        let mut names = 0;
        if index == self.sprites.len() {
            self.sprites.push(960);
            names += 3;
        }
        if values > self.sprites[index] {
            self.sprites[index] = values * 2;
            names += 2;
        }
        names * Self::NAME
    }

    /// Сколько чисел ушло на каждый вызов рисования этого кадра.
    fn costs(&mut self, picture: &Picture) -> Vec<u32> {
        let (mut solids, mut sprites) = (0, 0);
        let costs = picture.draws.iter().map(|draw| match draw {
            GunDraw::Sprites(_, quads) => {
                sprites += 1;
                self.sprite(sprites - 1, quads.len() * 10)
            }
            GunDraw::Part(DrawnPart { weapon, part, .. }) => {
                let names = self.upload(*weapon);
                solids += usize::from(mesh_name(*weapon, *part).is_some());
                let is_new = solids > self.solids;
                self.solids = self.solids.max(solids);
                names + if is_new { 2 * Self::NAME } else { 0 }
            }
        });
        costs.collect()
    }
}

pub struct Rig {
    three: Three,
    pub town: Town,
    pub gun: Gun,
    pub player: Bearer,
    pub sight: Sight,
    pub luck: Luck,
    pub now: f64,
}

pub fn sight(width: f64, height: f64) -> Sight {
    let (near, far, zoom) = (0.1, 1000.0, 1.0 / js::tan(60.0 * PI / 180.0 / 2.0));
    let (depth, offset) = ((far + near) / (near - far), (2.0 * far * near) / (near - far));
    let projection = [zoom / (16.0 / 9.0), 0.0, 0.0, 0.0, 0.0, zoom, 0.0, 0.0, 0.0, 0.0, depth, -1.0, 0.0, 0.0, offset, 0.0];
    let world = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, EYE.x, EYE.y, EYE.z, 1.0];
    Sight {
        camera: CameraMatrices { world: Mat4 { elements: world }, projection: Mat4 { elements: projection } },
        screen: Size { width, height },
        sun: Vec3::new(0.4, 0.8, 0.45),
        sky: SkyColors { sun: Vec3::new(3.0, 2.8, 2.4), top: Vec3::new(0.3, 0.45, 0.7), bottom: Vec3::new(0.25, 0.22, 0.2) },
        is_touch: false,
        is_pointer_locked: true,
    }
}

/// Всё оружие сразу и полные магазины.
pub fn everything() -> Outfit {
    let names = [(WeaponName::Rifle, 30, 120), (WeaponName::Pistol, 15, 60), (WeaponName::Shotgun, 7, 28)];
    Outfit {
        slots: names.iter().map(|(name, ..)| Some(*name)).collect(),
        ammo: names.iter().map(|&(name, loaded, reserve)| (name, Rounds { loaded, reserve })).collect(),
    }
}

impl Rig {
    pub fn with(town: Town, outfit: Outfit, is_battle: bool) -> Self {
        let player = Bearer {
            look: Looker { x: 0.0, y: 0.0, yaw: 0.0, pitch: 0.0 },
            feet: 0.0,
            phase: 0.0,
            velocity: [0.0, 0.0],
            is_airborne: false,
            mode: PlayerMode::Walk,
            footing: Footing::default(),
            is_occupied: false,
        };
        let mut luck = Luck { seeded: SeededRandom::new(1), is_off: false, spent: 0, theft: None };
        luck.burn(Three::START);
        let mut rig = Self {
            three: Three::default(),
            town,
            gun: Gun::new(is_battle, outfit, 0.0),
            player,
            sight: sight(1280.0, 720.0),
            luck,
            now: 0.0,
        };
        rig.frames(1);
        rig
    }

    pub fn new(town: Town) -> Self {
        Self::with(town, everything(), false)
    }

    /// С этим оружием в руках, выстрел в середину прицела.
    pub fn armed(name: WeaponName, town: Town) -> Self {
        let mut rig = Self::new(town);
        rig.arm(name);
        rig
    }

    /// Один выстрел без разброса.
    pub fn shot(name: WeaponName, town: Town, pitch: f64) -> Self {
        let mut rig = Self::armed(name, town);
        rig.luck.is_off = true;
        rig.turn_camera(0.0, pitch);
        rig.click();
        rig
    }

    pub fn act<Out>(&mut self, act: impl FnOnce(&mut Gun, &mut Moment) -> Out) -> Out {
        let Self { town, gun, player, sight, luck, now, .. } = self;
        act(gun, &mut Moment { city: town, random: luck, player, sight, now: *now })
    }

    pub fn frames(&mut self, count: u32) {
        for _ in 0..count {
            self.town.time += 1.0 / 60.0;
            self.now += 1000.0 / 60.0;
            self.town.step_people(&mut self.luck);
            self.step_gun();
        }
    }

    /// Кадр сначала примеряется: пока он не нарисован, не узнать, сколько чисел перед вспышкой заберёт three.js.
    fn step_gun(&mut self) {
        let before = (self.town.clone(), self.gun.clone(), self.player, self.luck.clone());
        self.luck.spent = 0;
        self.act(|gun, moment| gun.step(moment));
        let Some(picture) = self.gun.picture.clone() else { return };
        let costs = self.three.costs(&picture);
        let (stolen, late) = if picture.flash > 0.0 { costs.split_at(costs.len() - 1) } else { (&costs[..], &[][..]) };
        let (stolen, late): (u32, u32) = (stolen.iter().sum(), late.iter().sum());
        if picture.flash > 0.0 && stolen > 0 {
            let flash = self.luck.spent - 1;
            (self.town, self.gun, self.player, self.luck) = before;
            (self.luck.spent, self.luck.theft) = (0, Some((flash, stolen)));
            self.act(|gun, moment| gun.step(moment));
            self.luck.burn(late);
        } else {
            self.luck.burn(stolen + late);
        }
    }

    pub fn seconds(&mut self, time: f64) {
        self.frames(js::round(time * 60.0) as u32);
    }

    pub fn press(&mut self, button: Button) {
        self.act(|gun, moment| gun.button_down(moment, button));
    }

    pub fn lift(&mut self, button: Button) {
        self.act(|gun, moment| gun.button_up(moment, button));
    }

    pub fn click(&mut self) {
        self.press(Button::Fire);
        self.frames(1);
        self.lift(Button::Fire);
    }

    /// Клавишу нажали и ещё держат.
    pub fn key(&mut self, key: Key) -> bool {
        self.act(|gun, moment| gun.key_down(moment, KeyPress::new(key)))
    }

    pub fn key_up(&mut self, key: Key) {
        self.act(|gun, moment| gun.key_up(moment, key));
    }

    pub fn select(&mut self, name: WeaponName) {
        self.act(|gun, moment| gun.select(moment, name));
    }

    /// Берёт оружие заново, ждёт, пока оно поднимется, и начинает журналы с чистого листа.
    pub fn arm(&mut self, name: WeaponName) {
        if self.gun.name() == Some(name) {
            self.select(name);
        }
        self.select(name);
        self.seconds(1.0);
        self.town.log.clear();
        self.town.heard.clear();
    }

    pub fn turn_camera(&mut self, yaw: f64, pitch: f64) {
        let (s, c, sp, cp) = (sin(yaw), cos(yaw), sin(pitch), cos(pitch));
        let at = self.sight.eye();
        self.sight.camera.world.elements = [c, 0.0, s, 0.0, s * sp, cp, -c * sp, 0.0, -s * cp, -sp, c * cp, 0.0, at.x, at.y, at.z, 1.0];
    }

    /// Рисует ещё один кадр.
    pub fn picture(&mut self) -> Picture {
        self.frames(1);
        self.gun.picture.clone().expect("оружие в руках")
    }

    pub fn steps(&self) -> Vec<GunStep> {
        self.town.heard.iter().map(|heard| heard.step).collect()
    }
}
