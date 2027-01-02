//! Окно меню посередине экрана.

use std::collections::HashMap;
use std::sync::LazyLock;

use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use shared::driving::vehicles::vehicles;
use shared::js::round;
use shared::motion::PlayerMode;
use world::physics::ground::CityGround;

use super::search_box::{BoxLook, SearchBox};
use super::tips::{KeyRows, Situation, legend};
use crate::screen::command::Command;
use crate::screen::controls::{Button, Ground, Rule, Slider, Spots, Tile, put_button};
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Icon, Ink, WHITE};
use crate::screen::layer::{Face, Place};
use crate::screen::map::search::CityEvent;
use crate::screen::pages::Hit;
use crate::screen::source::{Literal, read};

const ICON_SOURCE: &str = include_str!("../../../../../../client/src/ui/menu/icons.ts");
const PAGE: &str = include_str!("../../../../../../client/page/index.html");
const GROUND: &str = "rgba(14,16,19,.88)";
const SOFT: &str = "rgba(255,255,255,.08)";
const PADDING: f64 = 14.0;
const GAP: f64 = 4.0;
const BAR: f64 = 44.0;
const VOLUME: f64 = 210.0;
/// Ряд плиток с подписями в одну строку и в две.
const LOW: f64 = 64.0;
const TALL: f64 = 77.8;

/// Значки плиток по их именам в разметке.
static ICONS: LazyLock<HashMap<String, Icon>> = LazyLock::new(|| {
    let body = |value: &Literal| match value {
        Literal::Name(name) => read(ICON_SOURCE, &format!("const {name} =")).text().to_owned(),
        value => value.text().to_owned(),
    };
    read(ICON_SOURCE, "const ICONS").fields().iter().map(|(name, value)| (name.clone(), Icon::outlined(&body(value)))).collect()
});

fn icon(name: &str) -> Icon {
    ICONS.get(name).unwrap_or_else(|| panic!("нет значка {name}")).clone()
}

/// Значок кнопки со страницы: первый рисунок после её метки, а если метка внутри рисунка, он сам.
pub fn page_icon(mark: &str) -> Icon {
    let at = PAGE.find(mark).unwrap_or_else(|| panic!("на странице нет {mark}"));
    let inside = PAGE[..at].rfind("<svg").filter(|start| !PAGE[*start..at].contains("</svg>"));
    let start = inside.unwrap_or_else(|| at + PAGE[at..].find("<svg").expect("после метки есть рисунок"));
    let end = start + PAGE[start..].find("</svg>").expect("рисунок закрыт") + "</svg>".len();
    Icon::parse(&PAGE[start..end])
}

static SOUND: LazyLock<[Icon; 2]> = LazyLock::new(|| [page_icon("class=\"ic s0\""), page_icon("class=\"ic s1\"")]);
static GRAPHICS: LazyLock<Icon> = LazyLock::new(|| page_icon("id=\"bq\""));
static FULL_SCREEN: LazyLock<Icon> = LazyLock::new(|| page_icon("id=\"bfull\""));

/// Что сейчас в городе: меню подсвечивает это.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuView {
    pub situation: Situation,
    pub time: TimeOfDay,
    pub weather: WeatherKind,
    pub is_flooding: bool,
    /// Река замёрзла, катеру негде плыть.
    pub is_frozen: bool,
    /// Имя машины из гаража.
    pub car: &'static str,
    pub volume: f64,
    pub is_sound_on: bool,
    /// Кнопка «Завершить матч»: насколько её додержали.
    pub finish: Option<f64>,
}

/// Строка «громкость»: кнопка звука, ползунок и проценты.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Percent(u32);

impl Face for Percent {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [40.0, 20.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text(&format!("{}%", self.0), 0.0, 10.0, &Ink::new(13.0, 500, WHITE).with_even_digits());
    }
}

struct TileSpec {
    icon: Icon,
    title: &'static str,
    key: &'static str,
    is_on: bool,
    hit: Hit,
}

/// Раскладывает плитки ряд за рядом и считает их номера.
struct Tiles<'a, 'b> {
    desk: &'a mut Desk<'b>,
    spots: &'a mut Spots<Hit>,
    count: usize,
}

impl Tiles<'_, '_> {
    fn row(&mut self, [x, y]: [f64; 2], width: f64, height: f64, tiles: Vec<TileSpec>) {
        let own = (width - GAP * (tiles.len() as f64 - 1.0)) / tiles.len() as f64;
        let is_big = height > TALL;
        for (index, spec) in tiles.into_iter().enumerate() {
            let frame = Frame::new(x + index as f64 * (own + GAP), y, own, height);
            let tile = Tile {
                size: [own, height],
                icon: spec.icon,
                icon_height: if is_big { 30.0 } else { 24.0 },
                title: spec.title.to_owned(),
                text: if is_big { 13.0 } else { 12.0 },
                key: spec.key,
                is_on: spec.is_on,
                is_hot: self.spots.is_hot(frame),
            };
            self.desk.put_one("menu-tile", self.count, tile, Place::new(frame.x, frame.y, [0.0, 0.0]));
            self.spots.add(frame, spec.hit);
            self.count += 1;
        }
    }
}

const fn short_name(id: &'static str, model: &'static str) -> &'static str {
    match id.as_bytes() {
        b"tagaz" => "Accent ТагАЗ",
        b"bmw330i" => "BMW 330i",
        b"fiesta" => "Ford Fiesta",
        b"accent" => "Accent LC",
        _ => model,
    }
}

const fn car_icon(id: &str) -> &'static str {
    match id.as_bytes() {
        b"tagaz" => "[data-car=tagaz]",
        b"bmw330i" => "[data-car=bmw330i]",
        b"fiesta" => "[data-car=fiesta]",
        b"accent" => "[data-car=accent]",
        _ => "[data-car=classic]",
    }
}

fn mode_tiles(view: &MenuView) -> Vec<TileSpec> {
    let own = view.situation.mode;
    let mut tiles = vec![
        (PlayerMode::Walk, "[data-m=walk]", "Пешком", "G"),
        (PlayerMode::Car, "[data-m=car]", "Машина", "F"),
        (PlayerMode::Boat, "[data-m=boat]", "Катер", "B"),
        (PlayerMode::Fly, "[data-m=fly]", "Полёт", "J"),
    ];
    tiles.retain(|(mode, ..)| *mode != PlayerMode::Boat || !view.is_frozen || own == PlayerMode::Boat);
    let spec =
        |(mode, name, title, key)| TileSpec { icon: icon(name), title, key, is_on: mode == own, hit: Hit::Resume(Command::Mode(mode)) };
    tiles.into_iter().map(spec).collect()
}

fn car_tiles(view: &MenuView) -> Vec<TileSpec> {
    let spec = |id, model| TileSpec {
        icon: icon(car_icon(id)),
        title: short_name(id, model),
        key: "",
        is_on: id == view.car,
        hit: Hit::Do(Command::Car(id)),
    };
    vehicles().iter().map(|car| spec(car.id, car.model)).collect()
}

fn time_tiles(view: &MenuView) -> Vec<TileSpec> {
    const ORDER: [(TimeOfDay, &str); 8] = [
        (TimeOfDay::Dawn, "[data-t=dawn]"),
        (TimeOfDay::Day, "[data-t=day]"),
        (TimeOfDay::Dusk, "[data-t=dusk]"),
        (TimeOfDay::White, "[data-t=white]"),
        (TimeOfDay::Night, "[data-t=night]"),
        (TimeOfDay::Autumn, "[data-t=autumn]"),
        (TimeOfDay::Winter, "[data-t=winter]"),
        (TimeOfDay::Frost, "[data-t=frost]"),
    ];
    let spec = |(time, name): (TimeOfDay, _)| TileSpec {
        icon: icon(name),
        title: time.title(),
        key: "",
        is_on: time == view.time,
        hit: Hit::Do(Command::Time(time)),
    };
    ORDER.map(spec).into()
}

fn weather_tiles(view: &MenuView) -> Vec<TileSpec> {
    let spec = |name, title, key, kind: WeatherKind, command| TileSpec {
        icon: icon(name),
        title,
        key,
        is_on: kind == view.weather,
        hit: Hit::Do(command),
    };
    let set = |name, title, kind| spec(name, title, "", kind, Command::Weather(kind));
    vec![
        set("[data-w=clear]", "Ясно", WeatherKind::Clear),
        set("[data-w=cloud]", "Облачно", WeatherKind::Cloud),
        spec("#brain", "Дождь", "R", WeatherKind::Rain, Command::Rain),
        set("[data-w=storm]", "Гроза", WeatherKind::Storm),
        set("[data-w=snow]", "Снегопад", WeatherKind::Snow),
        set("[data-w=aurora]", "Северное сияние", WeatherKind::Aurora),
        TileSpec { icon: icon("#bfl"), title: "Наводнение", key: "U", is_on: view.is_flooding, hit: Hit::Do(Command::Flood) },
    ]
}

fn event_tiles() -> Vec<TileSpec> {
    let spec = |name, title, key, command| TileSpec { icon: icon(name), title, key, is_on: false, hit: Hit::Resume(command) };
    vec![
        spec("#bbr", "Развести мост", "N", Command::Bridge),
        spec("#bfw", "Салют", "Y", Command::Event(CityEvent::Fireworks)),
        spec("#bconv", "Кортеж", "", Command::Event(CityEvent::Motorcade)),
    ]
}

fn map_tiles(is_battle: bool) -> Vec<TileSpec> {
    let game = if is_battle { ("#bgame.out", "Выйти в город") } else { ("#bgame", "Батл-рояль") };
    vec![
        TileSpec { icon: icon("#bmap"), title: "Карта", key: "M", is_on: false, hit: Hit::Map },
        TileSpec { icon: icon(game.0), title: game.1, key: "", is_on: false, hit: Hit::Do(Command::Battle(!is_battle)) },
    ]
}

fn put_icon(desk: &mut Desk, spots: &mut Spots<Hit>, index: usize, frame: Frame, icon: Icon, hit: Hit) {
    put_button(desk, spots, ("menu-button", index), frame, Some(hit), |is_hot| Button {
        icon: Some(icon),
        radius: 12.0,
        ground: Some(if is_hot { "rgba(255,255,255,.18)" } else { SOFT }),
        ..Button::plain([frame.width, frame.height], "", Ink::new(13.0, 500, WHITE))
    });
}

#[derive(Clone, Copy, PartialEq)]
struct Plank([f64; 2]);

impl Face for Plank {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.0
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.0[0], self.0[1]), 12.0, SOFT);
    }
}

fn put_volume(desk: &mut Desk, spots: &mut Spots<Hit>, frame: Frame, view: &MenuView) {
    desk.put("menu-volume", Plank([frame.width, frame.height]), Place::new(frame.x, frame.y, [0.0, 0.0]));
    let sound = Frame { width: BAR, ..frame };
    let icon = SOUND[usize::from(view.is_sound_on)].clone();
    put_button(desk, spots, ("menu-sound", 0), sound, Some(Hit::Do(Command::ToggleSound)), |is_hot| Button {
        icon: Some(icon),
        radius: 12.0,
        ground: is_hot.then_some("rgba(255,255,255,.1)"),
        ..Button::plain([BAR, BAR], "", Ink::new(13.0, 500, WHITE))
    });
    let slider = Frame::new(frame.x + BAR + 6.0, frame.y + 9.0, frame.width - BAR - 56.0, 26.0);
    desk.put("menu-loud", Slider { width: slider.width, part: view.volume, knob: 18.0 }, Place::new(slider.x, slider.y, [0.0, 0.0]));
    spots.add(Frame { y: frame.y, height: frame.height, ..slider }, Hit::Volume(slider));
    desk.put("menu-percent", Percent(round(view.volume * 100.0) as u32), Place::new(slider.right() + 6.0, frame.y + 12.0, [0.0, 0.0]));
}

/// Показывает меню города или боя.
pub fn show(desk: &mut Desk, spots: &mut Spots<Hit>, search: &mut SearchBox, ground: &CityGround, view: &MenuView) {
    if view.situation.is_battle { show_battle(desk, spots, view) } else { show_city(desk, spots, search, ground, view) }
}

fn show_city(desk: &mut Desk, spots: &mut Spots<Hit>, search: &mut SearchBox, ground: &CityGround, view: &MenuView) {
    let page = [desk.width(), desk.height()];
    let width = (page[0] - 32.0).min(760.0);
    let inner = width - PADDING * 2.0;
    let keys = KeyRows { tips: legend(&view.situation), room: inner, gap: 16.0, is_single: false };
    let keys_height = keys.size(desk.ruler())[1];
    let rows = [78.0, LOW, TALL, TALL, LOW];
    let full = PADDING * 2.0 + BAR + rows.iter().map(|row| row + 21.0).sum::<f64>() + 23.0 + keys_height;
    let is_searching = search.typing.is_focused;
    let room = (page[1] - 32.0).min(full) - PADDING * 2.0 - BAR - 6.0;
    let height = if is_searching { PADDING * 2.0 + BAR + 6.0 + search.list_height(ground, room) } else { full };
    let menu = Frame::new((page[0] - width) / 2.0, ((page[1] - full) / 2.0).max(8.0), width, height);
    desk.put("menu-ground", Ground { size: [width, height], radius: 18.0, color: GROUND }, Place::new(menu.x, menu.y, [0.0, 0.0]));
    spots.add(menu, Hit::Nothing);

    let (left, top) = (menu.x + PADDING, menu.y + PADDING);
    let volume = Frame::new(menu.right() - PADDING - BAR * 2.0 - 16.0 - VOLUME, top, VOLUME, BAR);
    let list = "rgba(255,255,255,.06)";
    let look = BoxLook { at: [left, top], width: volume.x - 8.0 - left, list_width: inner, field: SOFT, list, room };
    search.show(desk, spots, ground, &look, (Hit::Search, Hit::Result));
    put_volume(desk, spots, volume, view);
    put_icon(desk, spots, 0, Frame::new(volume.right() + 8.0, top, BAR, BAR), GRAPHICS.clone(), Hit::Graphics);
    put_icon(desk, spots, 1, Frame::new(volume.right() + 16.0 + BAR, top, BAR, BAR), FULL_SCREEN.clone(), Hit::Do(Command::FullScreen));
    if is_searching {
        return;
    }
    let mut y = top + BAR;
    let groups = [mode_tiles(view), car_tiles(view), time_tiles(view), weather_tiles(view), event_tiles()];
    let mut tiles = Tiles { desk, spots, count: 0 };
    for (index, (group, row)) in groups.into_iter().zip(rows).enumerate() {
        tiles.desk.put_one("menu-rule", index, Rule(inner), Place::new(left, y + 10.0, [0.0, 0.0]));
        y += 21.0;
        let is_last = index + 1 == rows.len();
        let room = if is_last { (inner - GAP) * 5.0 / 7.0 } else { inner };
        tiles.row([left, y], room, row, group);
        if is_last {
            tiles.row([left + room + GAP, y], inner - GAP - room, row, map_tiles(false));
        }
        y += row;
    }
    desk.put_one("menu-rule", rows.len(), Rule(inner), Place::new(left, y + 10.0, [0.0, 0.0]));
    desk.put("menu-keys", keys, Place::new(left, y + 23.0, [0.0, 0.0]));
}

fn show_battle(desk: &mut Desk, spots: &mut Spots<Hit>, view: &MenuView) {
    let page = [desk.width(), desk.height()];
    let width = (page[0] - 32.0).min(440.0);
    let inner = width - PADDING * 2.0;
    let keys = KeyRows { tips: legend(&view.situation), room: inner - 12.0, gap: 16.0, is_single: false };
    let keys_height = keys.size(desk.ruler())[1];
    let finish_room = if view.finish.is_some() { BAR + GAP } else { 0.0 };
    let height = PADDING * 2.0 + 64.0 + GAP + BAR + finish_room + 20.0 + keys_height + GAP;
    let menu = Frame::new((page[0] - width) / 2.0, ((page[1] - height) / 2.0).max(8.0), width, height);
    desk.put("menu-ground", Ground { size: [width, height], radius: 18.0, color: GROUND }, Place::new(menu.x, menu.y, [0.0, 0.0]));
    spots.add(menu, Hit::Nothing);
    let (left, top) = (menu.x + PADDING, menu.y + PADDING);
    let mut row = map_tiles(true);
    row.push(TileSpec { icon: GRAPHICS.clone(), title: "Настройки", key: "O", is_on: false, hit: Hit::Graphics });
    Tiles { desk, spots, count: 0 }.row([left, top], inner, 64.0, row);
    let volume = Frame::new(left, top + 64.0 + GAP, inner - BAR - GAP, BAR);
    put_volume(desk, spots, volume, view);
    put_icon(desk, spots, 1, Frame::new(volume.right() + GAP, volume.y, BAR, BAR), FULL_SCREEN.clone(), Hit::Do(Command::FullScreen));
    if let Some(held) = view.finish {
        let frame = Frame::new(left, volume.bottom() + GAP, inner, BAR);
        desk.put("menu-finish", Plank([inner, BAR]), Place::new(frame.x, frame.y, [0.0, 0.0]));
        if held > 0.0 {
            let red = Ground { size: [inner * held, BAR], radius: 12.0, color: "#d8412f" };
            desk.put("menu-finish-held", red, Place::new(frame.x, frame.y, [0.0, 0.0]));
        }
        put_button(desk, spots, ("menu-finish-text", 0), frame, Some(Hit::Finish), |_| {
            Button::plain([inner, BAR], "Завершить матч", Ink::new(13.0, 600, WHITE))
        });
    }
    desk.put("menu-keys", keys, Place::new(left + 6.0, volume.bottom() + finish_room + 20.0, [0.0, 0.0]));
}
