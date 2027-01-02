//! Механика оружия: спуск, перезарядка, ручной затвор. Что от событий видно и слышно, решает вызывающий.

use super::catalog::Weapon;
use super::magazine::Rounds;
use super::names::{GunStep, WeaponName};
use super::recoil::{Nudge, PumpStage};
use super::reload::{Fling, Plan, ReloadPose, ReloadStep};

const RAISE_PAUSE: f64 = 0.2;
const INTERRUPT_PAUSE: f64 = 0.12;
const EMPTY_PAUSE: f64 = 0.15;

/// Что случилось с оружием в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TriggerEvent {
    Sound(GunStep),
    Nudge(Nudge),
    Drop(Fling),
    Pump(PumpStage),
    Eject,
    Shot,
    /// Нажали на пустом магазине, патроны в запасе есть.
    Reload,
}

/// Идущая перезарядка.
#[derive(Clone, Debug)]
pub struct Reloading {
    plan: Plan,
    /// Началась с пустого магазина.
    pub dry: bool,
    pub time: f64,
    done: usize,
}

impl Reloading {
    pub fn pose(&self) -> ReloadPose {
        self.plan.pose(self.time)
    }

    pub fn duration(&self) -> f64 {
        self.plan.duration
    }
}

#[derive(Clone, Debug)]
pub struct Trigger {
    pub name: Option<WeaponName>,
    /// Палец на спуске.
    pub pulled: bool,
    /// Его уже отпустили, но один выстрел ещё за ним.
    pub tapped: bool,
    pub cooldown: f64,
    pub reload: Option<Reloading>,
    /// Секунд до передёргивания.
    waiting: Option<f64>,
    /// Секунд с начала передёргивания.
    pub pumped: f64,
    /// Затвор остался сзади.
    pub locked: bool,
}

impl Default for Trigger {
    fn default() -> Self {
        Self { name: None, pulled: false, tapped: false, cooldown: 0.0, reload: None, waiting: None, pumped: f64::INFINITY, locked: false }
    }
}

const fn is_locked(weapon: &Weapon, store: Rounds) -> bool {
    weapon.bolt_locks && store.loaded == 0
}

/// Выстрел опоздал меньше чем на кадр: следующий ждёт меньше, поэтому темп не зависит от частоты кадров.
fn lateness(cooldown: f64, dt: f64) -> f64 {
    if cooldown > -dt { cooldown } else { 0.0 }
}

impl Trigger {
    /// Оружие, с которым игрок начинает: его не поднимали.
    pub fn with(name: Option<WeaponName>) -> Self {
        Self { name, ..Self::default() }
    }

    /// Взял в руки другое оружие или убрал его.
    pub fn take(&mut self, held: Option<(WeaponName, &Weapon, Rounds)>) {
        *self = Self {
            name: held.map(|(name, ..)| name),
            tapped: self.tapped,
            cooldown: RAISE_PAUSE,
            locked: held.is_some_and(|(_, weapon, store)| is_locked(weapon, store)),
            ..Self::default()
        };
    }

    pub fn begin_reload(&mut self, weapon: &Weapon, store: Rounds) {
        if self.reload.is_some() || !store.can_reload(weapon.capacity) {
            return;
        }
        let dry = store.loaded == 0;
        self.pulled = false;
        self.reload = Some(Reloading { plan: weapon.reload.plan(dry, store.room(weapon.capacity)), dry, time: 0.0, done: 0 });
    }

    /// Ружьё можно не дозаряжать: нажатие прерывает перезарядку.
    fn interrupt_reload(&mut self, weapon: &Weapon) -> Option<TriggerEvent> {
        let chambering = self.reload.take().is_some_and(|reload| reload.dry);
        let Some(cycle) = weapon.cycle.filter(|_| chambering) else {
            self.cooldown = INTERRUPT_PAUSE;
            return None;
        };
        self.cooldown = cycle.time;
        self.pumped = 0.0;
        Some(TriggerEvent::Sound(GunStep::Pump))
    }

    pub fn pull(&mut self, weapon: &Weapon, store: Rounds) -> Vec<TriggerEvent> {
        let interrupts = self.reload.is_some() && weapon.pump && store.loaded > 0;
        let mut events: Vec<TriggerEvent> = if interrupts { self.interrupt_reload(weapon) } else { None }.into_iter().collect();
        if self.reload.is_some() {
            return events;
        }
        self.pulled = store.loaded > 0;
        self.tapped = false;
        if store.loaded == 0 {
            events.push(TriggerEvent::Sound(GunStep::Dry));
            events.extend((store.reserve > 0).then_some(TriggerEvent::Reload));
        }
        events
    }

    /// Кнопку отпустили. Если оружие ещё опускается после бега, очередь сократится до одного выстрела.
    pub fn release(&mut self, weapon: Option<&Weapon>, ready: bool) {
        if !weapon.is_some_and(|weapon| weapon.automatic) {
            return;
        }
        if ready {
            self.pulled = false;
        } else {
            self.tapped = true;
        }
    }

    fn take_reload_step(&mut self, weapon: &Weapon, store: &mut Rounds, step: ReloadStep, events: &mut Vec<TriggerEvent>) {
        let ReloadStep { sound, nudge, drop, load, unlock, pump, .. } = step;
        if load {
            store.load(weapon.capacity, if weapon.pump { 1 } else { weapon.capacity });
        }
        if unlock {
            self.locked = false;
        }
        if pump {
            self.pumped = 0.0;
        }
        events.extend(sound.map(TriggerEvent::Sound));
        events.extend(nudge.map(TriggerEvent::Nudge));
        events.extend(drop.map(TriggerEvent::Drop));
    }

    fn step_reload(&mut self, weapon: &Weapon, store: &mut Rounds, dt: f64, events: &mut Vec<TriggerEvent>) {
        let Some(reload) = &mut self.reload else { return };
        reload.time += dt;
        let (time, duration) = (reload.time, reload.plan.duration);
        let due: Vec<ReloadStep> = reload.plan.steps[reload.done..].iter().take_while(|step| step.at <= time).copied().collect();
        reload.done += due.len();
        for step in due {
            self.take_reload_step(weapon, store, step, events);
        }
        if time >= duration {
            self.reload = None;
        }
    }

    fn step_cycle(&mut self, weapon: &Weapon, dt: f64, events: &mut Vec<TriggerEvent>) {
        let Some(cycle) = weapon.cycle else { return };
        let before = self.pumped;
        self.pumped += dt;
        if before == 0.0 {
            events.push(TriggerEvent::Pump(PumpStage::Pull));
        }
        self.waiting = self.waiting.map(|waiting| waiting - dt);
        if self.waiting.is_some_and(|waiting| waiting <= 0.0) {
            self.waiting = None;
            self.pumped = 0.0;
            events.push(TriggerEvent::Sound(GunStep::Pump));
        } else if self.passed(before, cycle.time * cycle.eject) && self.reload.is_none() {
            events.push(TriggerEvent::Eject);
        }
        if self.passed(before, cycle.time * cycle.push) {
            events.push(TriggerEvent::Pump(PumpStage::Push));
        }
    }

    fn passed(&self, before: f64, time: f64) -> bool {
        before < time && self.pumped >= time
    }

    fn step_trigger(&mut self, weapon: &Weapon, store: &mut Rounds, dt: f64, ready: bool, events: &mut Vec<TriggerEvent>) {
        if !self.pulled || self.cooldown > 0.0 || self.reload.is_some() || !ready {
            return;
        }
        if store.loaded > 0 {
            store.loaded -= 1;
            if let Some(cycle) = weapon.cycle {
                self.waiting = (store.loaded > 0).then_some(cycle.delay);
            }
            self.cooldown = weapon.interval + lateness(self.cooldown, dt);
            self.locked = is_locked(weapon, *store);
            events.push(TriggerEvent::Shot);
        }
        if !weapon.automatic || store.loaded == 0 || self.tapped {
            self.pulled = false;
        }
    }

    /// Один кадр механики. `ready`: оружие уже поднято после бега и может стрелять.
    pub fn step(&mut self, weapon: &Weapon, store: &mut Rounds, dt: f64, ready: bool) -> Vec<TriggerEvent> {
        let mut events = Vec::new();
        self.cooldown -= dt;
        self.step_reload(weapon, store, dt, &mut events);
        self.step_cycle(weapon, dt, &mut events);
        if store.loaded == 0 && self.cooldown < -EMPTY_PAUSE {
            self.begin_reload(weapon, *store);
        }
        self.step_trigger(weapon, store, dt, ready, &mut events);
        events
    }
}
