//! Настройки графики: панель справа, картинка под ней меняется сразу.

use std::sync::LazyLock;

use render::quality::Graphics;
use render::settings::{Choice, GraphicsSettings, LEVEL_NAMES, Setting, SettingGroup};
use shared::js::round;

use crate::screen::command::Command;
use crate::screen::controls::{Button, Ground, Slider, Spots, put_button};
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, DARK, Frame, Icon, Ink, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};
use crate::screen::pages::Hit;

const SOURCE: &str = include_str!("../../../../../../client/src/engine/page/ui/graphics-panel.ts");
const WIDTH: f64 = 392.0;
const LEFT: f64 = 17.0;
const ROOM: f64 = WIDTH - LEFT - 14.0;
const SOFT: &str = "rgba(255,255,255,.1)";
const HOT: &str = "rgba(255,255,255,.12)";
const PALE: &str = "#c3c8cd";
const HEAVY: &str = "#ff8a4c";
const OPTION: Ink = Ink::new(13.0, 500, WHITE);
const TITLE: Ink = Ink::new(14.0, 500, WHITE);
const FOOTER: f64 = 77.25;
/// Отсюда начинается список: выше заголовок, наборы и состояние.
const HEADER: f64 = 141.0;

/// Значок из исходника панели: его линия записана между `makeSvgIcon('` и кавычкой.
fn source_icon(name: &str) -> Icon {
    let mark = format!("const {name} = makeSvgIcon('");
    let start = SOURCE.find(&mark).expect("значок есть в панели") + mark.len();
    let end = start + SOURCE[start..].find('\'').expect("линия закрыта");
    Icon::path(&SOURCE[start..end])
}

static RESET: LazyLock<Icon> = LazyLock::new(|| source_icon("resetIcon"));
static CLOSE: LazyLock<Icon> = LazyLock::new(|| source_icon("closeIcon"));

/// Как идёт игра: подвал панели.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameNews {
    pub fps: f64,
    /// Миллисекунды.
    pub frame: f64,
    pub processor: f64,
    pub size: [u32; 2],
    /// Сколько нарисовано за кадр.
    pub triangles: f64,
    pub calls: u32,
    pub card: String,
}

fn russian(number: f64, digits: usize) -> String {
    format!("{number:.digits$}").replace('.', ",")
}

fn plural(count: usize, [one, few, many]: [&'static str; 3]) -> &'static str {
    match (count % 10, count % 100) {
        (1, tens) if tens != 11 => one,
        (2..=4, tens) if !(12..=14).contains(&tens) => few,
        _ => many,
    }
}

fn value_text(setting: Setting, value: f64, pixel_ratio: f64) -> String {
    match setting.info().choice {
        _ if setting == Setting::Resolution => format!("{} %", round(value * 100.0 / pixel_ratio)),
        Choice::Range { from, .. } if from < 0.0 => {
            let sign = if value > 0.0 {
                "+"
            } else if value < 0.0 {
                "−"
            } else {
                ""
            };
            format!("{sign}{}", russian(value.abs(), 1))
        }
        _ => format!("{} %", round(value * 100.0)),
    }
}

/// Какая часть строки видна: остальное уехало за край списка.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seen {
    top: f64,
    bottom: f64,
}

impl Seen {
    const ALL: Self = Self { top: 0.0, bottom: f64::INFINITY };

    /// Видимая часть строки высотой `height` с верхом в `y`; `None`: её не видно совсем.
    fn of(list: Frame, y: f64, height: f64) -> Option<Self> {
        let (top, bottom) = ((list.y - y).max(0.0), (list.bottom() - y).min(height));
        (top < bottom).then_some(Self { top, bottom })
    }

    fn clip(&self, brush: &mut Brush, [width, height]: [f64; 2]) {
        brush.clip(Frame::new(-4.0, self.top, width + 8.0, self.bottom.min(height + 4.0) - self.top), 0.0);
    }
}

/// Строка настройки: название и либо кнопки вариантов, либо ползунок.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    setting: Setting,
    value: f64,
    text: String,
    is_changed: bool,
    is_dim: bool,
    hot: Option<usize>,
    is_undo_hot: bool,
    seen: Seen,
}

/// Где что в строке.
struct RowPlan {
    height: f64,
    title: f64,
    undo: Frame,
    group: Frame,
    options: Vec<Frame>,
    slider: Option<Frame>,
}

impl Row {
    fn plan(&self, brush: &mut Brush) -> RowPlan {
        let info = self.setting.info();
        let title = brush.width_of(info.label, &TITLE);
        let Choice::Options(options) = info.choice else {
            let dot = if self.setting.heavy_from().is_some() { 12.0 } else { 0.0 };
            return RowPlan {
                height: 40.0,
                title: 20.0,
                undo: Frame::new(title + dot + 6.0, 8.0, 24.0, 24.0),
                group: Frame::new(0.0, 0.0, 0.0, 0.0),
                options: vec![],
                slider: Some(Frame::new(182.0, 7.0, ROOM - 182.0 - 52.0, 26.0)),
            };
        };
        let heavy = self.setting.heavy_from().unwrap_or(f64::INFINITY);
        let widths: Vec<f64> = options
            .iter()
            .enumerate()
            .map(|(index, option)| brush.width_of(option, &OPTION) + 18.0 + if index as f64 >= heavy { 11.0 } else { 0.0 })
            .collect();
        let letters: usize = options.iter().map(|option| option.chars().count()).sum();
        let is_wide = letters as f64 + options.len() as f64 * 3.0 + info.label.chars().count() as f64 * 1.1 > 39.0;
        let columns = if options.len() > 4 { 4 } else { options.len() };
        let rows = options.len().div_ceil(columns) as f64;
        let usual = widths.iter().sum::<f64>() + 2.0 * (options.len() as f64 - 1.0) + 6.0;
        let own = if is_wide { ROOM } else { usual };
        let top = if is_wide { 33.0 } else { 4.0 };
        let group = Frame::new(ROOM - own, top, own, rows * 31.0 + 4.0);
        let extra = if rows > 1.0 { 0.0 } else { (own - usual) / options.len() as f64 };
        let mut x = group.x + 3.0;
        let mut places = Vec::new();
        for (index, width) in widths.iter().enumerate() {
            let cell = (own - 6.0 - 6.0) / 4.0;
            let width = if rows > 1.0 { cell } else { width + extra };
            if index > 0 && index % columns == 0 {
                x = group.x + 3.0;
            }
            places.push(Frame::new(x, group.y + 3.0 + (index / columns) as f64 * 31.0, width, 29.0));
            x += width + 2.0;
        }
        let title_line = if is_wide { 16.0 } else { 21.5 };
        RowPlan {
            height: group.bottom() + 4.0,
            title: title_line,
            undo: Frame::new(title + 6.0, title_line - 12.0, 24.0, 24.0),
            group,
            options: places,
            slider: None,
        }
    }
}

impl Face for Row {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ROOM, self.plan(ruler).height]
    }

    fn paint(&self, brush: &mut Brush) {
        let plan = self.plan(brush);
        let info = self.setting.info();
        self.seen.clip(brush, [ROOM, plan.height]);
        brush.canvas.set_global_alpha(if self.is_dim { 0.45 } else { 1.0 });
        let written = brush.text(info.label, 0.0, plan.title, &TITLE.colored(if self.is_changed { YELLOW } else { WHITE }));
        if self.is_changed {
            if self.is_undo_hot {
                brush.fill(plan.undo, 8.0, "rgba(255,255,255,.14)");
            }
            brush.icon(&RESET, [plan.undo.x + 4.0, plan.undo.y + 4.0], 16.0, YELLOW);
        }
        if plan.slider.is_some() {
            if self.setting.heavy_from().is_some() {
                brush.disc([written + 9.0, plan.title], 3.0, HEAVY);
            }
            brush.text(&self.text, ROOM, 20.0, &TITLE.with_even_digits().right());
            brush.canvas.restore();
            return;
        }
        brush.fill(plan.group, 10.0, SOFT);
        let options = if let Choice::Options(options) = info.choice { options } else { &[] };
        let heavy = self.setting.heavy_from().unwrap_or(f64::INFINITY);
        for (index, (option, frame)) in options.iter().zip(&plan.options).enumerate() {
            let is_on = index as f64 == self.value;
            if is_on || self.hot == Some(index) {
                brush.fill(*frame, 8.0, if is_on { WHITE } else { HOT });
            }
            let ink = OPTION.colored(if is_on { DARK } else { WHITE });
            let is_heavy = index as f64 >= heavy;
            let width = brush.width_of(option, &ink) + if is_heavy { 11.0 } else { 0.0 };
            let x = frame.center()[0] - width / 2.0;
            brush.text(option, x, frame.center()[1], &ink);
            if is_heavy {
                brush.disc([x + width - 3.0, frame.center()[1]], 3.0, HEAVY);
            }
        }
        brush.canvas.restore();
    }
}

/// Строка слов: заголовок раздела, состояние, подвал.
#[derive(Clone, Debug, PartialEq)]
struct Line {
    text: String,
    ink: Ink,
    room: f64,
    /// Огонёк перед словами.
    has_dot: bool,
    seen: Seen,
}

impl Face for Line {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.room, self.ink.size * 1.5]
    }

    fn paint(&self, brush: &mut Brush) {
        let size = self.size(brush);
        self.seen.clip(brush, size);
        let middle = self.ink.size * 0.75;
        let x = if self.has_dot { 13.0 } else { 0.0 };
        if self.has_dot {
            brush.disc([3.0, middle], 3.0, HEAVY);
        }
        brush.text_in(&self.text, x, middle, self.room - x, &self.ink);
        brush.canvas.restore();
    }
}

#[derive(Debug, Default)]
pub struct GraphicsPanel {
    /// Точек списка ушло вверх.
    scrolled: f64,
    longest: f64,
}

impl GraphicsPanel {
    pub fn scroll(&mut self, down: f64) {
        self.scrolled = (self.scrolled + down).clamp(0.0, self.longest);
    }

    fn show_levels(desk: &mut Desk, spots: &mut Spots<Hit>, [x, y]: [f64; 2], graphics: &Graphics) {
        let width = WIDTH - 28.0;
        desk.put("graphics-levels", Strip([width, 42.0]), Place::new(x + 14.0, y, [0.0, 0.0]));
        let mut places = Vec::new();
        for index in 0..=LEVEL_NAMES.len() {
            let level = index.checked_sub(1);
            let name = level.map_or("авто", |level| LEVEL_NAMES[level]);
            let name: String = name
                .chars()
                .enumerate()
                .flat_map(|(at, letter)| if at == 0 { letter.to_uppercase().collect() } else { vec![letter] })
                .collect();
            places.push((level, name));
        }
        let ink = Ink::new(14.0, 600, WHITE);
        let texts: Vec<f64> = places.iter().map(|(_, name)| desk.ruler().width_of(name, &ink) + 8.0).collect();
        let spare = (width - 6.0 - 2.0 * (texts.len() as f64 - 1.0) - texts.iter().sum::<f64>()) / texts.len() as f64;
        let mut left = x + 17.0;
        for (index, ((level, name), text)) in places.into_iter().zip(texts).enumerate() {
            let own = text + spare;
            let is_on = level.map_or(graphics.is_auto, |level| !graphics.is_auto && level == graphics.requested);
            let frame = Frame::new(left, y + 3.0, own, 36.0);
            left += own + 2.0;
            put_button(desk, spots, ("graphics-level", index), frame, Some(Hit::Do(Command::Quality(level))), |is_hot| Button {
                ground: if is_on { Some(WHITE) } else { is_hot.then_some(HOT) },
                ..Button::plain([own, 36.0], name, ink.colored(if is_on { DARK } else { WHITE }))
            });
        }
    }

    fn row_of(setting: Setting, settings: &GraphicsSettings) -> Row {
        let value = if setting == Setting::Resolution { settings.render_pixel_ratio() } else { settings[setting] };
        let is_dim = setting.needs().is_some_and(|(other, needed, _)| settings[other] != needed);
        let text = value_text(setting, value, settings.pixel_ratio);
        Row { setting, value, text, is_changed: settings.is_chosen(setting), is_dim, hot: None, is_undo_hot: false, seen: Seen::ALL }
    }

    /// Список настроек. Строка на краю видна частью.
    fn show_list(&mut self, desk: &mut Desk, spots: &mut Spots<Hit>, list: Frame, settings: &GraphicsSettings) {
        let mut y = list.y - self.scrolled;
        let mut group: Option<SettingGroup> = None;
        for (index, setting) in Setting::all().enumerate() {
            let own = setting.info().group;
            if group != Some(own) {
                group = Some(own);
                y += 16.0;
                if let Some(seen) = Seen::of(list, y, 17.55) {
                    let line = Line { text: own.label().to_owned(), ink: Ink::new(13.0, 600, YELLOW), room: ROOM, has_dot: false, seen };
                    desk.put_one("graphics-group", index, line, Place::new(list.x, y, [0.0, 0.0]));
                }
                y += 21.55;
            }
            let mut row = Self::row_of(setting, settings);
            let plan = row.plan(desk.ruler());
            if let Some(seen) = Seen::of(list, y, plan.height) {
                row.seen = seen;
                // за краем списка нажимать нельзя
                let place = |frame: Frame| {
                    let frame = frame.moved(list.x, y);
                    let (top, bottom) = (frame.y.max(list.y), frame.bottom().min(list.bottom()));
                    Frame { y: top, height: (bottom - top).max(0.0), ..frame }
                };
                row.hot = plan.options.iter().position(|option| spots.is_hot(place(*option)));
                row.is_undo_hot = row.is_changed && spots.is_hot(place(plan.undo));
                if row.is_changed {
                    spots.add(place(plan.undo), Hit::Do(Command::ResetSetting(setting)));
                }
                for (option, frame) in plan.options.iter().enumerate() {
                    spots.add(place(*frame), Hit::Do(Command::Setting(setting, option as f64)));
                }
                if let (Some(slider), Choice::Range { from, to, .. }) = (plan.slider, setting.info().choice) {
                    let frame = place(slider);
                    let part = ((row.value - from) / (to - from)).clamp(0.0, 1.0);
                    spots.add(frame, Hit::Slider(setting, frame));
                    if frame.height == slider.height {
                        desk.put_one(
                            "graphics-slider",
                            index,
                            Slider { width: frame.width, part, knob: Slider::KNOB },
                            Place::new(frame.x, frame.y, [0.0, 0.0]),
                        );
                    }
                }
                desk.put_one("graphics-row", index, row, Place::new(list.x, y, [0.0, 0.0]));
            }
            y += plan.height;
        }
        y += 14.0;
        if let Some(seen) = Seen::of(list, y, 19.0) {
            let line =
                Line {
                    text: "заметно грузит видеокарту".to_owned(), ink: Ink::new(12.5, 500, PALE), room: ROOM, has_dot: true, seen
                };
            desk.put("graphics-heavy", line, Place::new(list.x, y, [0.0, 0.0]));
        }
        self.longest = (y + 33.0 + self.scrolled - list.bottom()).max(0.0);
        self.scrolled = self.scrolled.min(self.longest);
    }

    pub fn show(&mut self, desk: &mut Desk, spots: &mut Spots<Hit>, graphics: &Graphics, news: &FrameNews) {
        let page = [desk.width(), desk.height()];
        let panel = Frame::new(page[0] - 16.0 - WIDTH, 16.0, WIDTH, page[1] - 32.0);
        let at = |x: f64, y: f64| Place::new(panel.x + x, panel.y + y, [0.0, 0.0]);
        desk.put("graphics-ground", Ground { size: [WIDTH, panel.height], radius: 14.0, color: "rgba(18,21,25,.93)" }, at(0.0, 0.0));
        spots.add(panel, Hit::Nothing);
        let title =
            Line { text: "Графика".to_owned(), ink: Ink::new(18.0, 650, WHITE), room: 120.0, has_dot: false, seen: Seen::ALL };
        desk.put("graphics-title", title, at(16.0, 18.0));
        let ink = Ink::new(14.0, 500, "#e4e7ea");
        let wide = desk.ruler().width_of("Убрать кнопки", &ink) + desk.ruler().width_of("H", &ink) + 27.0;
        let hide = Frame::new(panel.right() - 48.0 - 8.0 - wide, panel.y + 14.0, wide, 34.0);
        put_button(desk, spots, ("graphics-hide", 0), hide, Some(Hit::Hide), |is_hot| Button {
            key: "H",
            ground: is_hot.then_some(HOT),
            ..Button::plain([wide, 34.0], "Убрать кнопки", ink)
        });
        let close = Frame::new(panel.right() - 48.0, panel.y + 12.0, 38.0, 38.0);
        put_button(desk, spots, ("graphics-close", 0), close, Some(Hit::Graphics), |is_hot| Button {
            icon: Some(CLOSE.clone()),
            ground: is_hot.then_some(HOT),
            ..Button::plain([38.0, 38.0], "", Ink::new(14.0, 500, WHITE))
        });
        Self::show_levels(desk, spots, [panel.x, panel.y + 58.0], graphics);

        let changed = Setting::all().filter(|setting| graphics.settings.is_chosen(*setting)).count();
        let mut state = if graphics.is_auto {
            format!("Город · Город сам подбирает. Сейчас {}", LEVEL_NAMES[graphics.requested])
        } else {
            format!("Город · Набор: {}", LEVEL_NAMES[graphics.requested])
        };
        if changed > 0 {
            state += &format!(", {changed} {}", plural(changed, ["пункт изменён", "пункта изменено", "пунктов изменено"]));
        }
        let room = if changed > 0 { ROOM - 104.0 } else { ROOM };
        let ink = Ink::new(13.0, 500, PALE);
        let lines = desk.ruler().wrap(&state, room, &ink);
        let top = if lines.len() > 1 { 105.0 } else { 113.25 };
        for (index, text) in lines.into_iter().enumerate() {
            let line = Line { text, ink, room, has_dot: false, seen: Seen::ALL };
            desk.put_one("graphics-state", index, line, at(LEFT, top + index as f64 * 17.0));
        }
        if changed > 0 {
            let ink = Ink::new(13.0, 500, "#e4e7ea");
            let wide = desk.ruler().width_of("Сбросить всё", &ink) + 20.0;
            let reset = Frame::new(panel.right() - 14.0 - wide, panel.y + 106.0, wide, 34.0);
            put_button(desk, spots, ("graphics-reset", 0), reset, Some(Hit::Do(Command::ResetSettings)), |is_hot| Button {
                ground: is_hot.then_some(HOT),
                ..Button::plain([wide, 34.0], "Сбросить всё", ink)
            });
        }
        desk.put_one("graphics-rule", 0, Hairline, at(0.0, HEADER - 1.0));
        let list = Frame::new(panel.x + LEFT, panel.y + HEADER, ROOM, panel.height - HEADER - FOOTER);
        self.show_list(desk, spots, list, &graphics.settings);
        desk.put_one("graphics-rule", 1, Hairline, at(0.0, panel.height - FOOTER));
        for (index, parts) in news.lines().into_iter().enumerate() {
            desk.put_one("graphics-news", index, NewsLine(parts), at(LEFT, panel.height - FOOTER + 10.0 + index as f64 * 18.75));
        }
    }
}

/// Строка подвала: слова и яркие числа вперемешку.
#[derive(Clone, Debug, PartialEq)]
struct NewsLine(Vec<(String, bool)>);

impl Face for NewsLine {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [ROOM, 18.75]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.clip(Frame::new(0.0, 0.0, ROOM, 18.75), 0.0);
        let mut x = 0.0;
        for (text, is_number) in &self.0 {
            let ink = if *is_number { Ink::new(12.5, 600, WHITE) } else { Ink::new(12.5, 500, PALE) };
            x += brush.text(text, x, 9.375, &ink.with_even_digits());
        }
        brush.canvas.restore();
    }
}

impl FrameNews {
    fn lines(&self) -> [Vec<(String, bool)>; 3] {
        let word = |text: &str| (text.to_owned(), false);
        let number = |text: String| (text, true);
        let [width, height] = self.size;
        [
            vec![
                number(round(self.fps).to_string()),
                word(" к/с, кадр "),
                number(russian(self.frame, 1)),
                word(" мс, процессор "),
                number(russian(self.processor, 1)),
            ],
            vec![
                number(format!("{width}×{height}")),
                word(" точек, "),
                number(russian(self.triangles / 1e6, 1)),
                word(&format!(" млн треугольников, вызовов {}", self.calls)),
            ],
            vec![word(&self.card)],
        ]
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Strip([f64; 2]);

impl Face for Strip {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.0
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.0[0], self.0[1]), 10.0, SOFT);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Hairline;

impl Face for Hairline {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [WIDTH, 1.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, WIDTH, 1.0), 0.0, SOFT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plural_russian_numbers_pick_their_form() {
        // Arrange
        let forms = ["пункт", "пункта", "пунктов"];

        // Act
        let words = [1, 3, 5, 11, 12, 21, 24, 111].map(|count| plural(count, forms));

        // Assert
        assert_eq!(words, ["пункт", "пункта", "пунктов", "пунктов", "пунктов", "пункт", "пункта", "пунктов"]);
    }

    #[test]
    fn value_text_signed_range_shows_its_sign() {
        // Arrange
        let values = [(Setting::Exposure, 0.5), (Setting::Exposure, -1.0), (Setting::Resolution, 1.5), (Setting::Crowd, 0.7)];

        // Act
        let texts = values.map(|(setting, value)| value_text(setting, value, 2.0));

        // Assert
        assert_eq!(texts, ["+0,5", "−1,0", "75 %", "70 %"]);
    }
}
