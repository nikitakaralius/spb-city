//! Другие игроки: имена над головами, кто кого убил, сколько в игре и их список.

use play::net::roster::{Member, RosterTable};
use play::net::screen::{Connection, KillLine, Label as NameLabel};
use play::weapon::icons::icon;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Icon, Ink, KeyLook, Shadow, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};

const NAME: Ink = Ink::new(13.0, 600, WHITE);
const FULL: u8 = 100;

#[derive(Clone, Debug, PartialEq)]
struct Nick {
    name: String,
    health: u8,
}

impl Face for Nick {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let bar = if self.is_hurt() { 6.0 } else { 0.0 };
        [ruler.width_of(&self.name, &NAME) + 16.0, 22.0 + bar]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 7.0, "rgba(14,16,19,.55)");
        let ink = if self.health == 0 { NAME.colored("rgba(255,255,255,.7)") } else { NAME };
        let written = brush.text(&self.name, 8.0, 11.0, &ink);
        if self.health == 0 {
            brush.fill(Frame::new(8.0, 11.0, written, 1.0), 0.0, ink.color);
        }
        if self.is_hurt() {
            let bar = Frame::new(8.0, 22.0, width - 16.0, 3.0);
            brush.clip(bar, 2.0);
            brush.fill(bar, 0.0, "rgba(255,255,255,.28)");
            brush.fill(Frame { width: bar.width * f64::from(self.health) / f64::from(FULL), ..bar }, 0.0, "#ff6a4d");
            brush.canvas.restore();
        }
    }
}

impl Nick {
    const fn is_hurt(&self) -> bool {
        self.health > 0 && self.health < FULL
    }
}

pub fn show_names(desk: &mut Desk, labels: &[NameLabel]) {
    for (index, label) in labels.iter().enumerate() {
        let face = Nick { name: label.name.clone(), health: label.health };
        let place = Place::new(label.at[0] * desk.width(), label.at[1] * desk.height(), [0.5, 1.0]);
        desk.put_one("nick", index, face, place.scaled(label.scale).faded(label.opacity));
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Row(KillLine);

impl Row {
    fn weapon(&self) -> Option<Icon> {
        self.0.weapon.and_then(play::net::protocol::Weapon::name).map(|name| Icon::parse(icon(name)))
    }
}

const GUN_HEIGHT: f64 = 14.0;

impl Face for Row {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let gun = self.weapon().map_or(0.0, |gun| GUN_HEIGHT * gun.size[0] / gun.size[1] + 8.0);
        [ruler.width_of(&self.0.killer, &NAME) + 8.0 + gun + ruler.width_of(&self.0.victim, &NAME) + 20.0, 25.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 8.0, "rgba(14,16,19,.55)");
        let ink = if self.0.is_own { NAME.colored(YELLOW) } else { NAME };
        let mut x = 10.0 + brush.text(&self.0.killer, 10.0, height / 2.0, &ink) + 8.0;
        if let Some(gun) = self.weapon() {
            brush.icon(&gun, [x, (height - GUN_HEIGHT) / 2.0], GUN_HEIGHT, ink.color);
            x += GUN_HEIGHT * gun.size[0] / gun.size[1] + 8.0;
        }
        brush.text(&self.0.victim, x, height / 2.0, &ink);
    }
}

pub fn show_kills<'a>(desk: &mut Desk, lines: impl Iterator<Item = &'a KillLine>) {
    for (index, line) in lines.enumerate() {
        desk.put_one("kill-line", index, Row(line.clone()), Place::new(24.0, 84.0 + index as f64 * 30.0, [0.0, 0.0]));
    }
}

/// Сколько людей в игре: строка под адресом, по ней открывается список.
#[derive(Clone, Debug, PartialEq)]
pub struct Online {
    text: String,
    is_ready: bool,
}

impl Online {
    pub const fn new(text: String, connection: &Connection) -> Self {
        Self { text, is_ready: connection.is_ready }
    }
}

const ONLINE: Ink = Ink::new(13.0, 500, WHITE);
const ONLINE_KEY: KeyLook =
    KeyLook { ink: Ink::new(11.0, 600, WHITE), ground: "rgba(255,255,255,.22)", height: 18.0, padding: 5.0, radius: 5.0 };

impl Face for Online {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let key = if self.is_ready { ruler.key_width("P", &ONLINE_KEY) + 6.0 } else { 0.0 };
        [14.0 + ruler.width_of(&self.text, &ONLINE) + key, 18.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.disc([4.0, 9.0], 4.0, if self.is_ready { "#2fc774" } else { "#ffb13d" });
        let written = brush.text(&self.text, 14.0, 9.0, &ONLINE);
        if self.is_ready {
            brush.key("P", 20.0 + written, 9.0, &ONLINE_KEY);
        }
    }
}

const LONG_LIST: usize = 10;
const ROSTER: f64 = 460.0;

#[derive(Clone, Debug, PartialEq)]
struct RosterFace {
    table: RosterTable,
    room: f64,
}

impl RosterFace {
    fn rows(members: &[Member]) -> (usize, f64) {
        if members.len() > LONG_LIST { (members.len().div_ceil(2), 26.0) } else { (members.len(), 33.0) }
    }

    fn paint_member(&self, brush: &mut Brush, member: &Member, frame: Frame, size: f64) {
        brush.canvas.set_global_alpha(if member.is_out { 0.45 } else { 1.0 });
        brush.fill(frame, 8.0, if member.is_own { "rgba(255,206,84,.2)" } else { "rgba(255,255,255,.07)" });
        let ink = Ink::new(size, 600, if member.is_own { YELLOW } else { WHITE });
        let middle = frame.center()[1];
        let (left, room) = (frame.x + 10.0, frame.width - if self.table.is_scored { 52.0 } else { 20.0 });
        let written = brush.text_in(&member.name, left, middle, room - if member.is_own { 20.0 } else { 0.0 }, &ink);
        if member.is_out {
            brush.fill(Frame::new(left, middle, written, 1.0), 0.0, ink.color);
        }
        if member.is_own {
            brush.canvas.set_global_alpha(0.6);
            brush.text("ты", left + written + 8.0, middle, &Ink { size: 13.0, weight: 500, ..ink });
            brush.canvas.set_global_alpha(1.0);
        }
        if self.table.is_scored {
            brush.text(&member.kills.to_string(), frame.right() - 10.0, middle, &ink.right());
        }
        brush.canvas.set_global_alpha(1.0);
    }
}

impl Face for RosterFace {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        let group = |members: &Vec<Member>| {
            let (rows, height) = Self::rows(members);
            24.0 + rows as f64 * (height + 2.0) - 2.0
        };
        let whole: f64 = self.table.groups.iter().map(|one| group(&one.members) + 16.0).sum();
        [ROSTER, (whole + 16.0).min(self.room)]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        let ground = Frame::new(0.0, 0.0, width, height);
        brush.fill(ground, 16.0, "rgba(14,16,19,.93)");
        brush.clip(ground, 16.0);
        let mut y = 16.0;
        for group in &self.table.groups {
            let head = Ink::new(14.0, 650, WHITE);
            let small = Ink::new(13.0, 500, "rgba(255,255,255,.6)");
            let written = brush.text(group.title, 26.0, y + 9.0, &head);
            brush.text(&group.members.len().to_string(), 34.0 + written, y + 9.0, &small);
            if self.table.is_scored {
                brush.text("убийства", width - 26.0, y + 9.0, &Ink { size: 12.0, ..small }.right());
            }
            y += 24.0;
            let (rows, tall) = Self::rows(&group.members);
            let is_long = rows < group.members.len();
            let own = if is_long { (width - 40.0) / 2.0 } else { width - 32.0 };
            for (index, member) in group.members.iter().enumerate() {
                let (row, column) = if is_long { (index / 2, index % 2) } else { (index, 0) };
                let frame = Frame::new(16.0 + column as f64 * (own + 8.0), y + row as f64 * (tall + 2.0), own, tall);
                self.paint_member(brush, member, frame, if is_long { 13.0 } else { 15.0 });
            }
            y += rows as f64 * (tall + 2.0) - 2.0 + 16.0;
        }
        brush.canvas.restore();
    }
}

/// Список игроков посередине. Возвращает место: нажатие закрывает его.
pub fn show_roster(desk: &mut Desk, table: &RosterTable) -> Frame {
    let [x, y] = desk.center();
    let room = desk.height() - 220.0;
    desk.put("roster", RosterFace { table: table.clone(), room }, Place::new(x, y, [0.5, 0.5]))
}
