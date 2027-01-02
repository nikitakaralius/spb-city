//! Ход боя для игрока: сбор, прыжок, выбывание, наблюдение и победа.

mod finish;
mod model;
pub mod passage;
mod rules;
mod watch;

use std::collections::HashMap;

pub use finish::FinishButton;
pub use model::{Action, Button, Card, Facts, Gathering, Hint, KeyHint, Killer, Page, Stat, StatValue, WatchPanel, Watched, describe};
pub use rules::{
    FALL, Screen, ScreenFacts, Table, TableCell, WayBack, camp_place, choose_screen, describe_table, format_clock, look_at, places_ahead,
    plural, way_back,
};
pub use watch::{Crowd, RideSpot, Watch};

use shared::motion::PlayerMode;

use super::BattleTown;
use super::orders::{Leap, Order};
use super::round::{BattleRound, PlanePlace, Ring, plane_at};
use crate::net::peers::Mark;
use crate::net::protocol::{ClientMessage, Finish, Phase, PlayerId, Ready, Reason, ServerMessage};

const BEHIND_PLANE: [f64; 2] = [26.0, 7.0];
const INVITED_TIME: f64 = 2500.0;
const SALUTE: f64 = 20.0;
const FULL: u8 = 100;

/// Клавиши экранов боя.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoryKey {
    Enter,
    Space,
    /// Клавиша I.
    Invite,
    /// A или стрелка влево.
    Left,
    /// D или стрелка вправо.
    Right,
    Slash,
}

/// Параплан игрока.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gliding {
    /// Высота над землёй.
    pub above: f64,
    pub is_open: bool,
}

/// Всё, на что ход боя смотрит за один вызов.
#[derive(Clone, Copy)]
pub struct Setting<'a> {
    pub round: &'a BattleRound,
    pub town: &'a dyn BattleTown,
    /// Игроки на карте: рядом и далеко.
    pub marks: &'a [Mark],
    pub names: &'a dyn Fn(PlayerId) -> String,
    pub place: [f64; 2],
    pub yaw: f64,
    pub mode: PlayerMode,
    pub glider: Option<Gliding>,
    /// Игрок падает, и параплан можно раскрыть.
    pub can_open_glider: bool,
    pub is_dead: bool,
    pub is_out: bool,
    /// От чего погиб.
    pub cause: &'a str,
    /// Есть ли связь с сервером.
    pub is_ready: bool,
    pub is_touch: bool,
    pub knows_jump: bool,
    /// Часы сервера и часы игры, мс.
    pub now: f64,
    pub time: f64,
}

/// Что было с игроком в этом бою.
#[derive(Clone, Debug, Default)]
struct OwnBattle {
    phase: Option<Phase>,
    has_voted: bool,
    has_jumped: bool,
    plane: Option<PlanePlace>,
    kills: u8,
    rival: Option<Killer>,
    killer: Option<PlayerId>,
    placed_at: f64,
    is_watching: bool,
    /// Камера уже у того, за кем смотрит.
    is_riding: bool,
}

#[derive(Clone, Debug)]
pub struct Story {
    own: OwnBattle,
    watch: Watch,
    /// Здоровье соседей.
    lives: HashMap<PlayerId, u8>,
    is_seeking: bool,
    refused: Option<Reason>,
    silent_since: Option<f64>,
    invited: Option<(&'static str, f64)>,
    screen: Option<Screen>,
    pub finish: FinishButton,
}

impl Default for Story {
    fn default() -> Self {
        Self {
            own: OwnBattle::default(),
            watch: Watch::default(),
            lives: HashMap::new(),
            is_seeking: true,
            refused: None,
            silent_since: None,
            invited: None,
            screen: None,
            finish: FinishButton::default(),
        }
    }
}

impl Story {
    /// Экран, который игрок видит сейчас. `None`: игра ещё не началась.
    pub const fn screen(&self) -> Option<Screen> {
        self.screen
    }

    fn gather(setting: &Setting, orders: &mut Vec<Order>) {
        let Some(data) = setting.round.data() else { return };
        let camp = Ring::from(&data.camp);
        let town = setting.town;
        let place = camp_place(&camp, setting.round.own(), |[x, y]| town.is_inside_building(x, y) || town.has_water(x, y));
        orders.extend([Order::Refresh, Order::Gather { place, yaw: look_at(place, camp.center()) }]);
    }

    fn leap(&mut self, yaw: f64, orders: &mut Vec<Order>) {
        let Some(plane) = self.own.plane.filter(|_| !self.own.has_jumped) else { return };
        self.own.has_jumped = true;
        orders.push(Order::Leap(Leap { x: plane.x, y: plane.y, height: plane.height, yaw }));
    }

    /// Кто проспал весь полёт в свёрнутой вкладке, прыгает в его конце.
    fn leap_late(&mut self, setting: &Setting, orders: &mut Vec<Order>) {
        let is_late = setting.round.phase() == Some(Phase::Fight) && setting.round.result().is_none() && self.is_in_plane(setting, orders);
        if let Some(data) = setting.round.data().filter(|_| is_late) {
            self.own.plane = Some(plane_at(&data.flight, setting.now));
            self.leap(setting.yaw, orders);
        }
    }

    /// Посадить в самолёт могли только что, этим же сообщением.
    fn is_in_plane(&self, setting: &Setting, orders: &[Order]) -> bool {
        let last = orders.iter().rev().find(|order| matches!(order, Order::Ride | Order::Leap(_)));
        last.map_or(setting.mode == PlayerMode::Plane, |order| *order == Order::Ride)
    }

    fn begin(&mut self, phase: Phase, setting: &Setting, orders: &mut Vec<Order>) {
        match phase {
            Phase::Gathering => Self::gather(setting, orders),
            Phase::Flight => {
                (self.own.has_jumped, self.own.plane) = (false, setting.round.plane(setting.now));
                orders.push(Order::Ride);
            }
            Phase::Fight => self.leap_late(setting, orders),
            Phase::Over => orders.extend(setting.round.winner().map(|_| Order::Salute(SALUTE))),
        }
    }

    /// Бой (`setting.round`) это сообщение уже услышал.
    pub fn receive(&mut self, message: &ServerMessage, setting: &Setting, orders: &mut Vec<Order>) {
        let own = setting.round.own();
        match message {
            ServerMessage::Refused(refused) => {
                self.refused = Some(refused.reason);
                if refused.reason == Reason::Version {
                    orders.push(Order::AwaitUpdate);
                }
            }
            ServerMessage::Welcome(welcome) => {
                (self.is_seeking, self.refused) = (false, None);
                if !welcome.back {
                    self.own = OwnBattle::default();
                    self.lives.clear();
                    self.watch.forget();
                }
            }
            ServerMessage::Round(round) if Some(round.phase) != self.own.phase => {
                self.own.phase = Some(round.phase);
                orders.push(Order::KeepPlaces(places_ahead(round)));
                self.begin(round.phase, setting, orders);
            }
            ServerMessage::Snapshot(snapshot) => self.lives.extend(snapshot.neighbors.iter().map(|one| (one.id, one.health))),
            ServerMessage::Died(died) => {
                let killer = Some(died.by).filter(|&by| by != 0 && by != died.id);
                self.watch.note(died.id, killer);
                let Some(killer) = killer else { return };
                if killer == own {
                    self.own.kills += 1;
                }
                if died.id == own {
                    self.own.killer = Some(killer);
                    self.own.rival = Some(Killer { name: (setting.names)(killer), weapon: died.weapon });
                }
            }
            ServerMessage::Placed(placed) if placed.id == own => self.own.placed_at = setting.time,
            _ => {}
        }
    }

    fn ride_along(&mut self, orders: &mut Vec<Order>) {
        self.own.is_riding = true;
        orders.push(Order::Ride);
    }

    fn turn_watch(&mut self, side: isize, setting: &Setting, orders: &mut Vec<Order>) {
        let target = self.watch.target();
        self.watch.turn(side, &crowd(setting, &|id| setting.round.is_out(id)));
        if self.watch.target() != target {
            self.ride_along(orders);
        }
    }

    /// Нажатая кнопка экрана.
    pub fn act(&mut self, action: Action, setting: &Setting, orders: &mut Vec<Order>) {
        match action {
            Action::Vote => {
                self.own.has_voted = !self.own.has_voted;
                orders.push(Order::Send(ClientMessage::Ready(Ready { ready: self.own.has_voted })));
            }
            Action::Invite => orders.push(Order::Invite),
            Action::Again => {
                (self.is_seeking, self.silent_since) = (true, None);
                orders.extend([Order::Again, Order::LockCursor]);
            }
            Action::Watch => {
                self.own.is_watching = true;
                orders.push(Order::LockCursor);
            }
            Action::Previous => self.turn_watch(-1, setting, orders),
            Action::Next => self.turn_watch(1, setting, orders),
            Action::Leave => orders.push(Order::CrossOver),
            Action::Reload => orders.push(Order::Reload),
        }
    }

    /// Чем кончилось приглашение: ссылка скопирована или её надо взять из адреса самому.
    pub const fn note_invite(&mut self, is_copied: bool, time: f64) {
        let text = if is_copied { "Ссылка скопирована" } else { "Скопируй адрес страницы" };
        self.invited = Some((text, time + INVITED_TIME));
    }

    /// Клавиша при закрытом меню. Отвечает, пригодилась ли: тогда до игры она не доходит.
    pub fn press(&mut self, key: StoryKey, is_repeat: bool, setting: &Setting, orders: &mut Vec<Order>) -> bool {
        let is_silent = matches!(key, StoryKey::Enter | StoryKey::Slash);
        let Some(screen) = self.screen else { return is_silent };
        let action = match (screen, key) {
            (Screen::Gathering, StoryKey::Enter) => Action::Vote,
            (Screen::Gathering, StoryKey::Invite) => Action::Invite,
            (Screen::Victory | Screen::Over | Screen::Defeat | Screen::Watch, StoryKey::Enter) => Action::Again,
            (Screen::Defeat, StoryKey::Space) => Action::Watch,
            (Screen::Watch, StoryKey::Left) => Action::Previous,
            (Screen::Watch, StoryKey::Right) => Action::Next,
            (Screen::Outdated, StoryKey::Enter) => Action::Reload,
            (Screen::Plane | Screen::Air | Screen::Fight, StoryKey::Space) => {
                if is_repeat {
                    return true;
                }
                if screen == Screen::Plane {
                    orders.push(Order::LearnJump);
                }
                return self.jump(setting, orders);
            }
            _ => return is_silent,
        };
        if !is_repeat {
            self.act(action, setting, orders);
        }
        true
    }

    /// Пробел или кнопка прыжка в самолёте, в полёте и в падении. Отвечает, пригодилось ли нажатие.
    pub fn jump(&mut self, setting: &Setting, orders: &mut Vec<Order>) -> bool {
        match self.screen {
            Some(Screen::Plane) => self.leap(setting.yaw, orders),
            Some(Screen::Air) => orders.push(Order::ToggleGlider),
            Some(Screen::Fight) if setting.can_open_glider => orders.push(Order::OpenGlider),
            _ => return false,
        }
        true
    }

    fn fly_along(&mut self, setting: &Setting, orders: &mut Vec<Order>) {
        let Some(data) = setting.round.data().filter(|data| data.phase == Phase::Flight) else {
            return self.leap_late(setting, orders);
        };
        self.own.plane = setting.round.plane(setting.now);
        if setting.now >= data.flight.until {
            self.leap(setting.yaw, orders);
        }
    }

    fn spectate(&mut self, setting: &Setting, orders: &mut Vec<Order>) {
        let target = self.watch.target();
        let is_out = |id| setting.round.is_out(id);
        let crowd = crowd(setting, &is_out);
        if target.is_some() {
            self.watch.step(setting.time, &crowd);
        } else {
            self.watch.begin(self.own.killer, setting.place, &crowd);
        }
        if self.watch.target() != target || !self.own.is_riding {
            self.ride_along(orders);
        }
    }

    fn screen_now(&self, setting: &Setting) -> Screen {
        let is_falling = setting.is_dead || (!setting.is_out && setting.time - self.own.placed_at < FALL);
        choose_screen(&ScreenFacts {
            is_ready: setting.is_ready,
            phase: setting.round.phase(),
            result: setting.round.result(),
            has_jumped: self.own.has_jumped,
            mode: setting.mode,
            is_falling,
            waited: self.silent_since.map_or(0.0, |since| setting.time - since),
            is_seeking: self.is_seeking,
            refused: self.refused,
            is_watching: self.own.is_watching,
        })
    }

    /// Каждый кадр, пока игрок в игре, есть связь или нет.
    pub fn step(&mut self, setting: &Setting, orders: &mut Vec<Order>) -> Page {
        if setting.is_ready {
            self.silent_since = None;
            self.fly_along(setting, orders);
        } else {
            self.silent_since.get_or_insert(setting.time);
        }
        let screen = self.screen_now(setting);
        if self.screen != Some(screen) {
            if screen.is_card() && !self.screen.is_some_and(Screen::is_card) {
                orders.push(Order::FreeCursor);
            }
            self.screen = Some(screen);
        }
        self.finish.show(setting.is_ready && matches!(setting.round.phase(), Some(Phase::Flight | Phase::Fight)));
        if self.finish.step(setting.time) {
            orders.push(Order::Send(ClientMessage::Finish(Finish {})));
        }
        if setting.is_ready && setting.round.result().is_some_and(|result| result.place > 1) && screen != Screen::Fall {
            self.spectate(setting, orders);
        }
        self.page(screen, setting)
    }

    fn page(&self, screen: Screen, setting: &Setting) -> Page {
        let &Setting { round, now, names, .. } = setting;
        let result = round.result();
        let name_of = |id| Some(names(id)).filter(|name| !name.is_empty());
        let is_outside = result.is_none() && round.is_outside(setting.place, now);
        describe(
            screen,
            &Facts {
                data: round.data(),
                result,
                now,
                kills: result.map_or(self.own.kills, |result| result.kills),
                winner: round.winner().map(|id| name_of(id).unwrap_or_else(|| "другой игрок".to_owned())),
                rival: self.own.rival.as_ref(),
                cause: setting.cause,
                has_voted: self.own.has_voted,
                invited: self.invited.filter(|(_, until)| setting.time < *until).map(|(text, _)| text),
                is_touch: setting.is_touch,
                above: setting.glider.map_or(0.0, |glider| glider.above),
                is_open: setting.glider.is_none_or(|glider| glider.is_open),
                can_glide: screen == Screen::Fight && setting.can_open_glider,
                knows_jump: setting.knows_jump,
                way_back: round.circle(now).filter(|_| is_outside).map(|circle| way_back(setting.place, setting.yaw, &circle)),
                watched: self.watch.target().map(|id| Watched {
                    name: names(id),
                    health: self.lives.get(&id).copied().unwrap_or(FULL),
                    has_others: crowd(setting, &|id| round.is_out(id)).count() > 1,
                }),
            },
        )
    }

    /// Чужое место, в котором сейчас едет игрок: самолёт или тот, за кем он смотрит. `None`: камера замирает.
    pub fn ride(&self, town: &dyn BattleTown) -> Option<RideSpot> {
        if self.own.is_riding {
            return self.watch.place(&|x, y| town.ground(x, y, Some(0.0)));
        }
        let PlanePlace { x, y, height, yaw } = self.own.plane?;
        let [distance, up] = BEHIND_PLANE;
        Some(RideSpot { x, y, height, yaw, distance, up, can_jump: None })
    }
}

fn crowd<'a>(setting: &Setting<'a>, is_out: &'a dyn Fn(PlayerId) -> bool) -> Crowd<'a> {
    Crowd { marks: setting.marks, is_out }
}
