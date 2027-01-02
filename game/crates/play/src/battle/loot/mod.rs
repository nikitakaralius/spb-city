//! Ящики, аптечки, рюкзаки погибших и здоровье игрока в бою.

mod healing;
mod things;

use std::collections::HashSet;

pub use healing::Healing;
use shared::motion::PlayerMode;
pub use things::{lift, own_pack, stock_of};

use super::BattleTown;
use super::orders::{Order, distance};
use crate::health::{Health, PlayerBody};
use crate::net::protocol::{ClientMessage, Heal, Pack as NetPack, Phase, PlayerId, ServerMessage};
use crate::weapon::bags::LyingBag;
use crate::weapon::gun::Gun;
use crate::weapon::loot::LootAccess;

const HEAL: u8 = 50;
const FULL: f64 = 100.0;
const NEARBY: f64 = 150.0;
const STEP: f64 = 1.5;

/// Ход лечения и кнопка аптечки на телефоне.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealingView {
    /// Доля от 0 до 1 и сколько секунд осталось. `None`: игрок не лечится.
    pub progress: Option<(f64, f64)>,
    pub has_button: bool,
    pub kits: u32,
}

impl HealingView {
    /// Сколько осталось лечиться: «1,4 с».
    pub fn time_left(&self) -> Option<String> {
        self.progress.map(|(_, left)| format!("{} с", shared::js::to_fixed(left, 1).replace('.', ",")))
    }
}

/// На чём лежит вещь, упавшая с высоты `height`: крыша под ней или земля.
pub fn surface_below(town: &dyn BattleTown, x: f64, y: f64, height: f64) -> f64 {
    let roof = town.roof(x, y);
    if roof > 0.0 && roof <= height + STEP { roof } else { town.ground(x, y, Some(height)).unwrap_or_else(|| town.water_level()) }
}

/// Что добыче нужно в этом кадре.
pub struct Looting<'a> {
    pub gun: &'a mut Gun,
    pub health: &'a mut Health,
    pub player: &'a PlayerBody,
    pub phase: Option<Phase>,
    /// Есть ли связь с сервером.
    pub is_ready: bool,
}

fn is_open(phase: Option<Phase>) -> bool {
    matches!(phase, Some(Phase::Flight | Phase::Fight))
}

impl Looting<'_> {
    fn is_able(&self) -> bool {
        let is_on_foot = matches!(self.player.mode, PlayerMode::Walk | PlayerMode::Roof);
        self.is_ready && self.health.life.value > 0.0 && is_on_foot && is_open(self.phase)
    }

    fn is_useful(&self) -> bool {
        self.is_able() && self.gun.kits.count() > 0 && self.health.life.value < FULL
    }
}

#[derive(Clone, Debug, Default)]
pub struct Loot {
    healing: Healing,
    /// Что сервер уже знает о вещах игрока.
    told: NetPack,
    /// Рюкзаки, которые уже лежат на крыше или земле под собой.
    settled: HashSet<u32>,
}

impl Loot {
    /// Открывает ящики и защищает игрока по этапу боя. Звать в начале и когда этап сменился.
    pub fn apply_phase(gun: &mut Gun, health: &mut Health, phase: Option<Phase>) {
        let is_open = is_open(phase);
        gun.allow_loot(LootAccess { is_shown: is_open || phase == Some(Phase::Over), is_open });
        health.life.is_safe = !is_open;
    }

    /// Клавиша 4 или кнопка: начать лечиться или перестать.
    pub fn press_heal(&mut self, looting: &Looting) {
        if self.healing.is_active() {
            self.healing.stop();
        } else if looting.is_useful() {
            self.healing.start(looting.gun.shots());
        }
    }

    pub fn receive(&mut self, message: &ServerMessage, own: Option<PlayerId>, looting: &mut Looting, orders: &mut Vec<Order>) {
        match message {
            ServerMessage::Welcome(welcome) => {
                self.healing.stop();
                self.told = NetPack::default();
                if !welcome.back {
                    self.settled.clear();
                    orders.push(Order::Refresh);
                    Self::apply_phase(looting.gun, looting.health, looting.phase);
                }
            }
            ServerMessage::Round(_) => Self::apply_phase(looting.gun, looting.health, looting.phase),
            ServerMessage::Crates(crates) => orders.push(Order::FillCrates(crates.crates.iter().map(stock_of).collect())),
            ServerMessage::Bags(bags) => {
                for bag in &bags.bags {
                    let (x, y, height) = (bag.x.into(), bag.y.into(), bag.height.into());
                    looting.gun.bags.add(LyingBag { number: bag.number.into(), pack: (&bag.pack).into(), x, y, height });
                }
            }
            ServerMessage::Lifted(lifted) => orders.push(Order::Lifted {
                number: lifted.number.into(),
                pack: (&lifted.pack).into(),
                is_own: Some(lifted.by) == own,
                left: lifted.left.name(),
            }),
            ServerMessage::Healed(healed) => looting.health.life.heal(healed.left.into()),
            _ => {}
        }
    }

    /// Связь пропала.
    pub fn pause(&mut self, gun: &mut Gun) {
        self.healing.stop();
        gun.keep_calm(false);
    }

    /// Место крыши известно, только когда дома вокруг загружены, поэтому рюкзак ложится на неё, когда игрок рядом.
    fn settle(&mut self, gun: &mut Gun, player: &PlayerBody, town: &dyn BattleTown) {
        self.settled.retain(|&number| gun.bags.get(number).is_some());
        for bag in gun.bags.all_mut() {
            if distance([bag.x, bag.y], player) <= NEARBY && self.settled.insert(bag.number) {
                bag.height = surface_below(town, bag.x, bag.y, bag.height);
            }
        }
    }

    /// Что игрок несёт: сервер положит это в его рюкзак, если игрок погибнет.
    fn tell_pack(&mut self, looting: &Looting, orders: &mut Vec<Order>) {
        let pack = own_pack(looting.gun);
        if pack != self.told && looting.is_able() {
            self.told = pack.clone();
            orders.push(Order::Send(ClientMessage::Pack(pack)));
        }
    }

    pub fn step(&mut self, looting: &mut Looting, town: &dyn BattleTown, dt: f64, orders: &mut Vec<Order>) {
        self.settle(looting.gun, looting.player, town);
        if self.healing.step(dt, looting.is_able(), looting.gun.shots()) {
            looting.gun.kits.spend();
            orders.push(Order::Send(ClientMessage::Heal(Heal { amount: HEAL })));
        }
        self.tell_pack(looting, orders);
        looting.gun.keep_calm(self.healing.is_active());
        looting.gun.kits.is_offered = looting.is_useful() && !self.healing.is_active();
    }

    /// Лечится на крыше: бежать нельзя, Shift отпускается.
    pub fn holds_steps(&self, player: &PlayerBody) -> bool {
        self.healing.is_active() && player.mode == PlayerMode::Roof
    }

    pub fn view(&self, looting: &Looting) -> HealingView {
        let is_active = self.healing.is_active();
        HealingView {
            progress: is_active.then(|| (self.healing.progress(), self.healing.left())),
            has_button: looting.is_useful() || is_active,
            kits: looting.gun.kits.count(),
        }
    }
}
