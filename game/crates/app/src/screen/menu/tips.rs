//! Клавиши: полный список для меню и короткий для экрана.

use shared::motion::PlayerMode;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, KeyLook};
use crate::screen::layer::{Face, Place};

const INK: Ink = Ink::new(12.0, 500, "#dfe3e7");
const ROW: f64 = 27.0;
const TIP_KEYS: usize = 5;
/// Ходьбу и мышь знает каждый, а у E своя кнопка на экране.
const MENU_ONLY: [&str; 5] = ["H", "Q", "WASD", "мышь", "E"];

/// Клавиши и что они делают.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tip {
    pub keys: &'static [&'static str],
    pub label: &'static str,
}

const fn tip(keys: &'static [&'static str], label: &'static str) -> Tip {
    Tip { keys, label }
}

const LOOK: Tip = tip(&["мышь"], "смотреть");
const LABELS: Tip = tip(&["L"], "подписи");
const JET: Tip = tip(&["Z"], "истребитель");

/// Что происходит с игроком: от этого зависят клавиши.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Situation {
    pub mode: PlayerMode,
    /// Игрок сам за штурвалом истребителя.
    pub is_in_jet: bool,
    pub can_leave_plane: bool,
    pub is_flooded: bool,
    pub is_battle: bool,
}

fn own_keys(now: &Situation) -> Vec<Tip> {
    let run = [tip(&["Shift"], "бежать"), tip(&["Пробел"], "прыгнуть")];
    let mut keys = match now.mode {
        PlayerMode::Boat => vec![tip(&["WASD"], "плыть"), tip(&["Shift"], "быстрее"), LOOK],
        PlayerMode::Top => vec![tip(&["WASD"], "обойти колоннаду"), LOOK, LABELS, tip(&["E"], "спуститься")],
        PlayerMode::Roof => vec![tip(&["WASD"], "идти"), run[0], run[1], LABELS, tip(&["E"], "вниз"), JET],
        PlayerMode::Sub => vec![tip(&["WASD"], "идти"), tip(&["Shift"], "быстрее"), LOOK],
        PlayerMode::Tram => vec![tip(&["W", "S"], "ходить по салону"), LOOK, tip(&["E"], "выйти")],
        PlayerMode::Car => vec![
            tip(&["W"], "газ"),
            tip(&["S"], "тормоз и назад"),
            tip(&["A", "D"], "руль"),
            tip(&["Пробел"], "ручник"),
            tip(&["C"], "гудок"),
            tip(&["L"], "сменить вид"),
            tip(&["Q", "E"], "поворотники"),
            LOOK,
            tip(&["F"], "выйти"),
        ],
        PlayerMode::Fly | PlayerMode::Jet if now.is_in_jet => vec![
            tip(&["W", "S"], "тяга"),
            tip(&["A", "D"], "крен"),
            tip(&["Shift"], "форсаж"),
            tip(&["мышь"], "курс"),
            tip(&["ЛКМ"], "огонь"),
            tip(&["I"], "сменить вид"),
            tip(&["Z"], "катапультироваться"),
        ],
        PlayerMode::Fly | PlayerMode::Jet => {
            vec![tip(&["WASD"], "лететь"), tip(&["Пробел", "C"], "выше и ниже"), tip(&["Shift"], "быстрее"), LABELS, JET]
        }
        PlayerMode::Plane if now.can_leave_plane => vec![run[1], LOOK],
        PlayerMode::Plane => vec![LOOK],
        PlayerMode::Glide | PlayerMode::Fall => vec![
            tip(&["A", "D"], "поворачивать"),
            tip(&["W"], "быстрее и круче вниз"),
            tip(&["S"], "медленнее и дальше"),
            tip(&["мышь"], "смотреть и вести"),
        ],
        PlayerMode::Walk | PlayerMode::Intro => vec![tip(&["WASD"], "идти"), run[0], run[1], JET, tip(&["H"], "убрать кнопки")],
    };
    if now.mode == PlayerMode::Boat && now.is_flooded {
        keys.push(tip(&["U"], "убрать воду"));
    }
    if now.is_battle {
        // в бою нет ни истребителя, ни подписей, ни наводнения
        let is_city_only = |tip: &Tip| tip == &JET || tip == &LABELS || tip.keys == ["U"];
        keys.retain(|tip| !is_city_only(tip));
    }
    keys
}

/// Все клавиши для меню.
pub fn legend(now: &Situation) -> Vec<Tip> {
    let mut keys = own_keys(now);
    if now.mode == PlayerMode::Walk {
        keys.extend([tip(&["Shift", "Shift"], "рывок"), tip(&["C"], "присесть, подкат")]);
    }
    if matches!(now.mode, PlayerMode::Walk | PlayerMode::Roof) {
        keys.push(tip(&["Q"], "крюк · W тянуть, S качаться, пробел отпустить, C перед посадкой гасит падение"));
    }
    if matches!(now.mode, PlayerMode::Walk | PlayerMode::Roof | PlayerMode::Top | PlayerMode::Boat) {
        keys.extend([
            tip(&["ЛКМ"], "стрелять"),
            tip(&["ПКМ"], "целиться"),
            tip(&["ПКМ", "Shift"], "задержать дыхание"),
            tip(&["R"], "перезарядить"),
            tip(&["X"], "обвес"),
            tip(&["1", "2"], "оружие"),
            tip(&["E"], "открыть ящик"),
        ]);
    }
    if !now.is_battle {
        keys.push(tip(&["T"], "сменить время"));
    }
    keys.extend([tip(&["P"], "кто в игре"), tip(&["V"], "звук"), tip(&["−", "+"], "громкость"), tip(&["O"], "графика")]);
    if !now.is_battle {
        keys.push(tip(&["/"], "поиск"));
    }
    keys
}

/// Клавиши на экране: один короткий ряд.
pub fn short(now: &Situation) -> Vec<Tip> {
    if now.mode == PlayerMode::Walk {
        return vec![
            tip(&["Shift"], "бег"),
            tip(&["Пробел"], "прыжок"),
            tip(&["C"], "подкат"),
            tip(&["ПКМ"], "прицел"),
            tip(&["F"], "машина"),
        ];
    }
    own_keys(now).into_iter().filter(|tip| !MENU_ONLY.contains(&tip.keys[0])).take(TIP_KEYS).collect()
}

/// Ряды клавиш с подписями, не шире своего места.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyRows {
    pub tips: Vec<Tip>,
    pub room: f64,
    pub gap: f64,
    /// Ряды по середине, лишнее не показывается: только первый ряд.
    pub is_single: bool,
}

impl KeyRows {
    fn tip_width(tip: &Tip, brush: &mut Brush) -> f64 {
        let keys: f64 = tip.keys.iter().map(|key| brush.key_width(key, &KeyLook::HINT) + 5.0).sum();
        keys + brush.width_of(tip.label, &INK)
    }

    /// Длинную подпись делит на строки: продолжение идёт без клавиш.
    fn fold(&self, tip: &Tip, brush: &mut Brush) -> Vec<Tip> {
        let (mut parts, mut rest) = (Vec::new(), *tip);
        while Self::tip_width(&rest, brush) > self.room {
            let ends = rest.label.match_indices(' ').map(|(at, _)| at);
            let fits: Vec<usize> =
                ends.filter(|at| Self::tip_width(&Tip { label: &rest.label[..*at], ..rest }, brush) <= self.room).collect();
            let Some(end) = fits.last() else { break };
            parts.push(Tip { label: &rest.label[..*end], ..rest });
            rest = Tip { keys: &[], label: &rest.label[end + 1..] };
        }
        parts.push(rest);
        parts
    }

    /// Ряды: клавиши с их шириной и ширина ряда.
    fn rows(&self, brush: &mut Brush) -> Vec<(Vec<(Tip, f64)>, f64)> {
        let mut rows: Vec<(Vec<(Tip, f64)>, f64)> = Vec::new();
        for tip in self.tips.iter().flat_map(|tip| self.fold(tip, brush)).collect::<Vec<_>>().iter() {
            let width = Self::tip_width(tip, brush);
            match rows.last_mut().filter(|(_, used)| used + self.gap + width <= self.room) {
                Some((row, used)) => {
                    row.push((*tip, width));
                    *used += self.gap + width;
                }
                None => rows.push((vec![(*tip, width)], width)),
            }
        }
        rows.truncate(if self.is_single { 1 } else { usize::MAX });
        rows
    }
}

impl Face for KeyRows {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let rows = self.rows(ruler);
        let width = if self.is_single { rows.first().map_or(0.0, |(_, width)| *width) } else { self.room };
        [width, (rows.len() as f64 * ROW - 7.0).max(0.0)]
    }

    fn paint(&self, brush: &mut Brush) {
        for (index, (row, _)) in self.rows(brush).into_iter().enumerate() {
            let middle = index as f64 * ROW + 10.0;
            let mut x = 0.0;
            for (tip, width) in row {
                let mut at = x;
                for key in tip.keys {
                    at += brush.key(key, at, middle, &KeyLook::HINT) + 5.0;
                }
                brush.text(tip.label, at, middle, &INK);
                x += width + self.gap;
            }
        }
    }
}

/// Кнопка меню внизу экрана.
#[derive(Clone, Copy, Debug, PartialEq)]
struct More {
    title: &'static str,
    details: &'static str,
}

const MORE_KEY: KeyLook = KeyLook { ink: Ink::new(12.0, 700, "#14171a"), padding: 8.0, ..KeyLook::ACTION };

impl More {
    const HEIGHT: f64 = 22.0;
}

/// Расходящееся жёлтое кольцо вокруг клавиши: меню ещё ни разу не открывали.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Call {
    key: f64,
    /// Доля одного круга.
    part: f64,
}

impl Call {
    const PERIOD: f64 = 1800.0;
    const REACH: f64 = 9.0;

    fn at(now: f64, key: f64) -> Self {
        let part = (now / Self::PERIOD).fract() / 0.7;
        Self { key, part: 1.0 - (1.0 - part.min(1.0)).powi(2) }
    }
}

impl Face for Call {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.key + Self::REACH * 2.0, More::HEIGHT + Self::REACH * 2.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let spread = Self::REACH * self.part;
        let key = Frame::new(Self::REACH, Self::REACH, self.key, More::HEIGHT);
        brush.canvas.set_global_alpha(0.7 * (1.0 - self.part));
        brush.border(key.shrunk(-spread), 6.0 + spread, spread, "#ffce54");
        brush.canvas.set_global_alpha(1.0);
    }
}

impl Face for More {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let key = ruler.key_width("Tab", &MORE_KEY) + 9.0;
        let details = ruler.width_of(self.details, &Ink::new(12.0, 500, "#fff"));
        let title = ruler.width_of(self.title, &Ink::new(13.0, 650, "#fff"));
        [key + title + if details > 0.0 { details + 9.0 } else { 0.0 }, Self::HEIGHT]
    }

    fn paint(&self, brush: &mut Brush) {
        let x = brush.key("Tab", 0.0, 11.0, &MORE_KEY) + 9.0;
        let x = x + brush.text(self.title, x, 11.0, &Ink::new(13.0, 650, "#fff")) + 9.0;
        brush.canvas.set_global_alpha(0.75);
        brush.text(self.details, x, 11.0, &Ink::new(12.0, 500, "#fff"));
        brush.canvas.set_global_alpha(1.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TipsGround([f64; 2]);

impl Face for TipsGround {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.0
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.0[0], self.0[1]), 14.0, "rgba(14,16,19,.6)");
    }
}

/// Подсказка внизу экрана: как открыть меню и главные клавиши.
pub fn show(desk: &mut Desk, now: &Situation, is_calling: bool) -> Frame {
    let more = if now.is_battle {
        More { title: "Меню", details: "" }
    } else {
        More { title: "Город в твоих руках", details: "катер, полёт, шторм, ночь" }
    };
    let page = [desk.width(), desk.height()];
    let [more_width, more_height] = more.size(desk.ruler());
    let key_width = desk.ruler().key_width("Tab", &MORE_KEY);
    let call = move |desk: &mut Desk, more: Frame| {
        let call = Call::at(desk.now, key_width);
        if is_calling && call.part > 0.0 && call.part < 1.0 {
            desk.put("tips-call", call, Place::new(more.x - Call::REACH, more.y - Call::REACH, [0.0, 0.0]));
        }
    };
    if page[0] <= 1180.0 {
        let size = [more_width + 24.0, more_height + 16.0];
        let frame = desk.put("tips-ground", TipsGround(size), Place::new(page[0] - 24.0, 20.0, [1.0, 0.0]));
        let more = desk.put("tips-more", more, Place::new(frame.center()[0], frame.center()[1], [0.5, 0.5]));
        call(desk, more);
        return frame;
    }
    let keys = KeyRows { tips: short(now), room: (page[0] - 770.0).min(640.0) - 28.0, gap: 12.0, is_single: true };
    let [keys_width, keys_height] = keys.size(desk.ruler());
    let size = [(more_width + 18.0).max(keys_width) + 28.0, 12.0 + more_height + 14.0 + keys_height + 11.0];
    let frame = desk.put("tips-ground", TipsGround(size), Place::new(page[0] / 2.0, page[1] - 24.0, [0.5, 1.0]));
    let more = desk.put("tips-more", more, Place::new(page[0] / 2.0, frame.y + 12.0, [0.5, 0.0]));
    call(desk, more);
    desk.put("tips-keys", keys, Place::new(page[0] / 2.0, frame.bottom() - 11.0, [0.5, 1.0]));
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALM: Situation =
        Situation { mode: PlayerMode::Walk, is_in_jet: false, can_leave_plane: false, is_flooded: false, is_battle: false };

    fn labels(tips: &[Tip]) -> Vec<&str> {
        tips.iter().map(|tip| tip.label).collect()
    }

    #[test]
    fn short_in_car_keeps_five_driving_keys() {
        // Arrange
        let now = Situation { mode: PlayerMode::Car, ..CALM };

        // Act
        let tips = short(&now);

        // Assert
        assert_eq!(labels(&tips), ["газ", "тормоз и назад", "руль", "ручник", "гудок"]);
    }

    #[test]
    fn legend_in_battle_hides_city_only_keys() {
        // Arrange
        let now = Situation { is_battle: true, ..CALM };

        // Act
        let keys = legend(&now);

        // Assert
        assert!(["истребитель", "сменить время", "поиск"].iter().all(|label| !labels(&keys).contains(label)));
        assert!(labels(&keys).contains(&"целиться"));
    }
}
