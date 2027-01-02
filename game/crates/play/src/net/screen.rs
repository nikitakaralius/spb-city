//! Что показать на экране про других игроков: ники, точки миникарты, строка о связи, попадания. Рисует `app`.

use std::collections::VecDeque;

use shared::js::{atan2, hypot, max, min};
use shared::math::Vec3;
use shared::view::{CameraMatrices, MapPlace};

use super::peers::{Mark, Peer};
use super::protocol::{Mode, Reason, Weapon};

const LABELS: usize = 12;
const LABEL_FAR: f64 = 200.0;
const FADE: f64 = 120.0;

/// Ник над головой.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub name: String,
    /// Место на экране от 0 до 1, середина нижнего края.
    pub at: [f64; 2],
    /// У мёртвого 0. Полоса здоровья нужна, только когда меньше 100.
    pub health: u8,
    pub scale: f64,
    pub opacity: f64,
}

/// Ники над головами: видны и сквозь дома, чтобы проще найти друг друга. Ближние первые.
pub fn labels(peers: &[Peer], player: [f64; 2], camera: &CameraMatrices) -> Vec<Label> {
    let place = |peer: &Peer| {
        let distance = hypot(&[peer.place.x - player[0], peer.place.y - player[1]]);
        if peer.name.is_empty() || distance > LABEL_FAR {
            return None;
        }
        let above = if peer.place.mode == Mode::Car { 2.1 } else { 2.05 };
        let at = camera.project(Vec3::new(peer.place.x, peer.place.height + above - peer.walking.lowered, -peer.place.y))?;
        let label = Label {
            name: peer.name.clone(),
            at,
            health: peer.walking.health,
            scale: max(0.75, 1.0 - distance / 300.0),
            opacity: min(1.0, max(0.35, 1.0 - (distance - 40.0) / FADE)),
        };
        Some((distance, label))
    };
    let mut visible: Vec<(f64, Label)> = peers.iter().filter_map(place).collect();
    visible.sort_by(|a, b| a.0.total_cmp(&b.0));
    visible.into_iter().take(LABELS).map(|(_, label)| label).collect()
}

/// Отметка на миникарте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapMark {
    pub at: [f64; 2],
    /// Стрелка повёрнута сюда, иначе точка.
    pub turn: Option<f64>,
    pub is_loud: bool,
}

/// Радиус точки на миникарте.
pub const MAP_DOT: f64 = 9.0;
const MAP_LIMIT: usize = 12;

/// Другие игроки на миникарте: ближайшие, далёкие прижаты к краю. Рисовать по порядку, ближние последние.
/// В бою за край попадают только выстрелы, они показаны стрелкой.
pub fn map_marks(marks: &[Mark], player: [f64; 2], yaw: f64, scale: f64, edge: f64, is_battle: bool) -> Vec<MapMark> {
    let map = MapPlace::new(player, yaw, scale, edge);
    let far = |mark: &Mark| hypot(&[mark.x - player[0], mark.y - player[1]]);
    let is_on_map = |mark: &Mark| far(mark) * scale <= edge;
    let mut nearest: Vec<&Mark> = marks.iter().filter(|mark| !is_battle || mark.is_loud || is_on_map(mark)).collect();
    nearest.sort_by(|a, b| far(a).total_cmp(&far(b)));
    nearest.truncate(if is_battle { usize::MAX } else { MAP_LIMIT });
    let draw = |mark: &&Mark| {
        let turn = if mark.is_loud && !is_on_map(mark) {
            Some(atan2(mark.x - player[0], mark.y - player[1]) - yaw)
        } else {
            mark.yaw.filter(|_| mark.mode == Some(Mode::Car)).map(|heading| heading - yaw)
        };
        MapMark { at: map.place([mark.x, mark.y]), turn, is_loud: mark.is_loud }
    };
    nearest.iter().rev().map(draw).collect()
}

const NEWS_TIME: f64 = 4000.0;

/// Что известно о связи.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Connection {
    /// Сколько людей в игре вместе с самим игроком.
    pub people: usize,
    pub is_ready: bool,
    pub refused: Option<Reason>,
    /// Связь уже была.
    pub was_ready: bool,
    pub kills: u32,
}

/// Строка под адресом: сколько людей в игре, кто вошёл и вышел, пропала ли связь.
#[derive(Clone, Debug)]
pub struct Status {
    is_battle: bool,
    news: Option<(String, f64)>,
}

impl Status {
    pub fn new(is_battle: bool) -> Self {
        Self { is_battle, news: None }
    }

    pub fn tell(&mut self, text: String, now: f64) {
        if !text.is_empty() {
            self.news = Some((text, now + NEWS_TIME));
        }
    }

    fn count(&self, people: usize, kills: u32) -> String {
        match (self.is_battle, people, kills) {
            (true, ..) => format!("Игроки: {people}"),
            (_, 0 | 1, _) => "Пока ты здесь один".to_owned(),
            (_, _, 0) => format!("В игре: {people}"),
            _ => format!("В игре: {people} · убито: {kills}"),
        }
    }

    /// Текст строки. Пусто: строку спрятать.
    pub fn text(&mut self, connection: &Connection, now: f64) -> Option<String> {
        let &Connection { people, is_ready, refused, was_ready, kills } = connection;
        self.news.take_if(|(_, until)| now > *until);
        if is_ready {
            return Some(self.news.as_ref().map_or_else(|| self.count(people, kills), |(text, _)| text.clone()));
        }
        let trouble = match refused {
            Some(Reason::Version) => "Обнови страницу, чтобы играть с другими",
            Some(Reason::Full) => "На сервере нет мест",
            None if was_ready => "Нет связи с сервером",
            None => return None,
        };
        Some(trouble.to_owned())
    }
}

/// Строка «кто кого и чем».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillLine {
    pub killer: String,
    /// Пусто, если боец выбыл сам.
    pub victim: String,
    pub weapon: Option<Weapon>,
    /// Про самого игрока.
    pub is_own: bool,
}

const LINES: usize = 4;
const LINE_TIME: f64 = 6.0;

/// Отметка попадания у прицела и строки «кто кого и чем».
#[derive(Clone, Debug, Default)]
pub struct FightScreen {
    shown: f64,
    is_deadly: bool,
    lines: VecDeque<(KillLine, f64)>,
}

impl FightScreen {
    pub fn hit(&mut self, is_deadly: bool) {
        self.shown = if is_deadly { 1.6 } else { max(self.shown, 1.0) };
        if is_deadly || self.shown <= 1.0 {
            self.is_deadly = is_deadly;
        }
    }

    pub fn killed(&mut self, line: KillLine) {
        self.lines.push_back((line, LINE_TIME));
        if self.lines.len() > LINES {
            self.lines.pop_front();
        }
    }

    pub fn step(&mut self, dt: f64) {
        self.shown = max(0.0, self.shown - dt * 4.0);
        for (_, left) in &mut self.lines {
            *left -= dt;
        }
        self.lines.retain(|(_, left)| *left > 0.0);
    }

    /// Насколько видно отметку, от 0 до 1, и смертельное ли попадание.
    pub fn mark(&self) -> (f64, bool) {
        (min(1.0, self.shown), self.is_deadly)
    }

    pub fn lines(&self) -> impl Iterator<Item = &KillLine> {
        self.lines.iter().map(|(line, _)| line)
    }
}
