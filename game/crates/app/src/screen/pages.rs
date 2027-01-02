//! Что сейчас на экране: стартовый экран, игра, меню, карта или настройки. Сюда приходит ввод, отсюда выходят просьбы игрока.

use render::quality::Graphics;
use render::settings::{Choice, Setting};
use render::time_of_day::TimeOfDay;
use shared::js::round;
use shared::motion::PlayerMode;
use world::physics::ground::CityGround;

use super::command::Command;
use super::controls::{Slider, Spots, Typing};
use super::desk::{Desk, progress};
use super::draw::{Frame, Ink, WHITE};
use super::hud::label::Plate;
use super::last_walk::LastWalk;
use super::layer::Place;
use super::map::big::{BigMap, MapChoice, MapView, Overlays};
use super::menu::graphics::{FrameNews, GraphicsPanel};
use super::menu::panel::{self, MenuView};
use super::menu::search_box::{BoxLook, SearchBox};
use super::start::{self, StartView};
use crate::input::{InputEvent, MouseButton};
use play::battle::story::Action;
use play::net::nickname::{LONGEST, clean};

const TOAST_TIME: f64 = 2600.0;
const TOAST_FADE: f64 = 300.0;
const VOLUME_STEP: f64 = 0.1;
/// Чёткость меняет размер всех картинок, поэтому чаще не просят.
const RESOLUTION_PAUSE: f64 = 140.0;
/// Мышь среди пальцев на карте.
const MOUSE: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Start,
    Game,
    Menu,
    Map,
    Graphics,
}

/// На что нажали.
#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    /// Просьба, после которой меню остаётся.
    Do(Command),
    /// Просьба, после которой игра продолжается.
    Resume(Command),
    Play,
    Return,
    Nickname,
    Menu,
    Map,
    Graphics,
    Hide,
    Roster,
    /// Кнопку держат: бой кончится для всех.
    Finish,
    Search,
    Result(usize),
    Volume(Frame),
    Slider(Setting, Frame),
    Fight(Action),
    /// Подложка: нажатие дальше не идёт.
    Nothing,
}

/// Что игрок сейчас тянет.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    Finish,
    Volume(Frame),
    Slider(Setting, Frame),
    Map,
}

/// Что надо знать, чтобы понять нажатие.
#[derive(Clone, Copy)]
pub struct Situation<'a> {
    pub ground: &'a CityGround,
    pub now: f64,
    pub at: [f64; 2],
    pub mode: PlayerMode,
    pub is_battle: bool,
    /// В руках оружие: R перезаряжает, а не вызывает дождь.
    pub is_armed: bool,
    pub time: TimeOfDay,
    pub volume: f64,
    /// Город загружен, можно войти.
    pub is_ready: bool,
    /// На экране итог боя: мышь свободна ради его кнопок.
    pub has_card: bool,
}

#[derive(Clone, Debug)]
struct Toast {
    text: String,
    since: f64,
    until: f64,
}

pub struct Pages {
    page: Page,
    /// Откуда открыли настройки: туда и возвращаются.
    is_bare: bool,
    are_labels_on: bool,
    is_roster_open: bool,
    /// Меню уже открывали: подсказка больше не зовёт.
    has_opened_menu: bool,
    map: Option<BigMap>,
    search: SearchBox,
    nickname: Typing,
    graphics: GraphicsPanel,
    spots: Spots<Hit>,
    grab: Option<Grab>,
    asked_at: f64,
    postponed: Option<(Setting, f64)>,
    toast: Option<Toast>,
    /// Откуда можно продолжить.
    last_walk: Option<LastWalk>,
    commands: Vec<Command>,
}

impl Pages {
    /// nickname: имя, под которым играли в прошлый раз.
    pub fn new(nickname: String, last_walk: Option<LastWalk>) -> Self {
        Self {
            page: Page::Start,
            is_bare: false,
            are_labels_on: false,
            is_roster_open: false,
            has_opened_menu: false,
            map: None,
            search: SearchBox::default(),
            nickname: Typing { text: nickname, is_focused: false, longest: LONGEST },
            graphics: GraphicsPanel::default(),
            spots: Spots::default(),
            grab: None,
            asked_at: f64::NEG_INFINITY,
            postponed: None,
            toast: None,
            last_walk,
            commands: Vec::new(),
        }
    }

    pub const fn page(&self) -> Page {
        self.page
    }

    pub const fn has_opened_menu(&self) -> bool {
        self.has_opened_menu
    }

    /// Видны ли приборы: в меню и настройках они остаются, на карте нет.
    pub fn has_hud(&self) -> bool {
        !self.is_bare && matches!(self.page, Page::Game | Page::Menu | Page::Graphics)
    }

    pub const fn are_labels_on(&self) -> bool {
        self.are_labels_on
    }

    pub fn is_roster_open(&self) -> bool {
        self.is_roster_open && self.page == Page::Game && !self.is_bare
    }

    /// Мышь нужна игре, а не кнопкам.
    pub fn wants_capture(&self) -> bool {
        self.page == Page::Game
    }

    pub const fn commands(&mut self) -> &mut Vec<Command> {
        &mut self.commands
    }

    pub fn show_labels(&mut self, are_on: bool) {
        self.are_labels_on = are_on;
    }

    pub fn hide_toast(&mut self) {
        self.toast = None;
    }

    pub fn words(&self) -> Option<&str> {
        self.toast.as_ref().map(|toast| toast.text.as_str())
    }

    pub fn say(&mut self, text: impl Into<String>, now: f64) {
        self.toast = Some(Toast { text: text.into(), since: now, until: now + TOAST_TIME });
    }

    fn turn(&mut self, page: Page) {
        self.page = page;
        self.has_opened_menu |= page == Page::Menu;
        self.grab = None;
        self.search.leave();
        if page != Page::Map {
            self.map = None;
        }
    }

    /// Сразу открывает страницу: так начинают съёмка и замер.
    pub fn open(&mut self, page: Page, at: [f64; 2]) {
        match page {
            Page::Map => self.open_map(at),
            page => self.turn(page),
        }
    }

    /// Прячет все приборы.
    pub fn strip(&mut self) {
        self.is_bare = true;
        self.turn(Page::Game);
    }

    /// Приборы спрятаны клавишей H или съёмкой.
    pub const fn is_bare(&self) -> bool {
        self.is_bare
    }

    /// Убирает стартовый экран.
    fn enter(&mut self) {
        if self.page == Page::Start {
            self.turn(Page::Game);
        }
    }

    fn play(&mut self, now: &Situation) {
        if now.is_ready {
            self.enter();
            self.commands.push(Command::Play(clean(&self.nickname.text)));
        }
    }

    /// Запомнили новое место.
    pub fn remember(&mut self, walk: Option<LastWalk>) {
        self.last_walk = walk;
    }

    /// Надпись кнопки возврата.
    pub fn way_back(&self) -> Option<String> {
        self.last_walk.as_ref().map(LastWalk::label)
    }

    pub fn open_menu(&mut self) {
        if self.page == Page::Game && !self.is_bare {
            self.turn(Page::Menu);
        }
    }

    pub fn open_map(&mut self, at: [f64; 2]) {
        self.turn(Page::Map);
        self.map = Some(BigMap::open(at));
    }

    fn choose(&mut self, index: usize, now: &Situation) {
        if let Some((title, command)) = self.search.choose(now.ground, index) {
            if matches!(command, Command::Stand(_)) {
                self.say(title, now.now);
            }
            self.turn(Page::Game);
            self.commands.push(command);
        }
    }

    fn shift_volume(&mut self, up: f64, now: &Situation) {
        let level = (round(now.volume * 10.0) / 10.0 + up * VOLUME_STEP).clamp(0.0, 1.0);
        self.commands.extend([Command::Volume(level), Command::KeepVolume]);
        let text =
            if level > 0.0 { format!("Громкость {}%", round(level * 100.0)) } else { "Звук выключен".to_owned() };
        self.say(text, now.now);
    }

    /// Набор текста. true: клавиша была для строки.
    fn type_key(&mut self, code: &str, now: &Situation) -> bool {
        if self.page == Page::Start {
            match code {
                "Enter" | "NumpadEnter" => self.play(now),
                "Backspace" if self.nickname.is_focused => self.nickname.erase(false),
                "Escape" | "Tab" => self.nickname.is_focused = false,
                _ => {}
            }
            return true;
        }
        if !self.search.typing.is_focused {
            return false;
        }
        match code {
            "Enter" | "NumpadEnter" => self.choose(0, now),
            "Backspace" => self.search.typing.erase(false),
            "Escape" => self.search.leave(),
            "Tab" => self.turn(Page::Game),
            _ => {}
        }
        true
    }

    /// Клавиши страниц. true: нажатие потрачено.
    fn page_key(&mut self, code: &str, now: &Situation) -> bool {
        match (code, self.page) {
            ("Tab", Page::Menu) => self.turn(Page::Game),
            ("Tab", _) | ("Escape", Page::Game) => self.open_menu(),
            ("Escape", _) => self.turn(Page::Game),
            ("Slash" | "Enter" | "NumpadEnter", Page::Game | Page::Menu) if !now.is_battle && !self.is_bare => {
                self.turn(Page::Menu);
                self.search.focus();
            }
            ("KeyM", Page::Map) => self.turn(Page::Game),
            ("KeyM", _) => self.open_map(now.at),
            ("KeyO", Page::Graphics) => self.turn(Page::Game),
            ("KeyO", _) => self.open_graphics(),
            ("KeyH", _) => self.hide(),
            ("KeyP", Page::Game) => self.is_roster_open = !self.is_roster_open,
            _ => return false,
        }
        true
    }

    fn open_graphics(&mut self) {
        self.is_bare = false;
        self.turn(Page::Graphics);
    }

    fn hide(&mut self) {
        self.is_bare = !self.is_bare;
        self.turn(Page::Game);
    }

    /// Клавиши города: время, мост, салют, звук.
    fn city_key(&mut self, code: &str, now: &Situation) -> bool {
        match code {
            "KeyV" => self.commands.push(Command::ToggleSound),
            "Minus" | "NumpadSubtract" => self.shift_volume(-1.0, now),
            "Equal" | "NumpadAdd" => self.shift_volume(1.0, now),
            _ if now.is_battle => return false,
            "KeyT" => {
                let at = TimeOfDay::ALL.iter().position(|time| *time == now.time).map_or(0, |at| at + 1);
                let next = TimeOfDay::ALL[at % TimeOfDay::ALL.len()];
                self.commands.push(Command::Time(next));
                self.say(next.title(), now.now);
            }
            "KeyN" => self.commands.push(Command::Bridge),
            "KeyY" => self.commands.push(Command::Event(super::map::search::CityEvent::Fireworks)),
            "KeyU" => self.commands.push(Command::Flood),
            "KeyR" if !now.is_armed => self.commands.push(Command::Rain),
            "KeyL" if matches!(now.mode, PlayerMode::Fly | PlayerMode::Top | PlayerMode::Roof) => {
                self.are_labels_on = !self.are_labels_on;
            }
            _ => return false,
        }
        true
    }

    fn setting_at(setting: Setting, frame: Frame, x: f64) -> f64 {
        let Choice::Range { from, to, step } = setting.info().choice else { return 0.0 };
        let steps = round((to - from) * Slider::part_at(frame, x) / step);
        round((from + steps * step) * 1000.0) / 1000.0
    }

    fn pull(&mut self, grab: Grab, at: [f64; 2], now: f64) {
        match grab {
            Grab::Finish => {}
            Grab::Volume(frame) => self.commands.push(Command::Volume(round(Slider::part_at(frame, at[0]) * 20.0) / 20.0)),
            Grab::Slider(setting, frame) => {
                let value = Self::setting_at(setting, frame, at[0]);
                if setting == Setting::Resolution && now - self.asked_at < RESOLUTION_PAUSE {
                    self.postponed = Some((setting, value));
                } else {
                    (self.postponed, self.asked_at) = (None, now);
                    self.commands.push(Command::Setting(setting, value));
                }
            }
            Grab::Map => {
                if let Some(map) = &mut self.map {
                    map.drag(MOUSE, at);
                }
            }
        }
    }

    /// Игрок набирает имя или адрес: телефону пора показать клавиатуру.
    #[cfg(target_arch = "wasm32")]
    pub const fn is_typing(&self) -> bool {
        self.nickname.is_focused || self.search.typing.is_focused
    }

    fn press(&mut self, at: [f64; 2], now: &Situation) {
        let hit = self.spots.find(at).map(|(_, hit)| hit);
        if !matches!(hit, Some(Hit::Nickname | Hit::Search)) {
            self.nickname.is_focused = false;
            if self.search.typing.is_focused && !matches!(hit, Some(Hit::Result(_) | Hit::Nothing)) {
                self.search.leave();
            }
        }
        match hit {
            Some(Hit::Do(command)) => self.commands.push(command),
            Some(Hit::Resume(command)) => {
                self.commands.push(command);
                self.turn(Page::Game);
            }
            Some(Hit::Fight(action)) => self.commands.push(Command::Fight(action)),
            Some(Hit::Play) => self.play(now),
            Some(Hit::Return) => {
                self.play(now);
                self.commands.extend(self.last_walk.clone().filter(|_| now.is_ready).map(Command::Return));
            }
            Some(Hit::Nickname) => self.nickname.is_focused = true,
            Some(Hit::Menu) => self.open_menu(),
            Some(Hit::Map) if self.page == Page::Map => self.turn(Page::Game),
            Some(Hit::Map) => self.open_map(now.at),
            Some(Hit::Graphics) if self.page == Page::Graphics => self.turn(Page::Game),
            Some(Hit::Graphics) => self.open_graphics(),
            Some(Hit::Hide) => self.hide(),
            Some(Hit::Roster) => self.is_roster_open = !self.is_roster_open,
            Some(Hit::Search) => self.search.focus(),
            Some(Hit::Result(index)) => self.choose(index, now),
            Some(Hit::Volume(frame)) => self.start_pull(Grab::Volume(frame), at, now.now),
            Some(Hit::Slider(setting, frame)) => self.start_pull(Grab::Slider(setting, frame), at, now.now),
            Some(Hit::Finish) => {
                self.grab = Some(Grab::Finish);
                self.commands.push(Command::HoldFinish(true));
            }
            Some(Hit::Nothing) => {}
            None if self.page == Page::Map => {
                if let Some(map) = &mut self.map {
                    map.press(MOUSE, at);
                    self.grab = Some(Grab::Map);
                }
            }
            None if matches!(self.page, Page::Menu | Page::Graphics) => self.turn(Page::Game),
            None => {}
        }
    }

    fn start_pull(&mut self, grab: Grab, at: [f64; 2], now: f64) {
        self.grab = Some(grab);
        self.asked_at = f64::NEG_INFINITY;
        self.pull(grab, at, now);
    }

    fn release(&mut self, now: &Situation) {
        match self.grab.take() {
            Some(Grab::Finish) => self.commands.push(Command::HoldFinish(false)),
            Some(Grab::Volume(_)) => self.commands.push(Command::KeepVolume),
            Some(Grab::Slider(..)) => {
                let last = self.postponed.take();
                self.commands.extend(last.map(|(setting, value)| Command::Setting(setting, value)));
            }
            Some(Grab::Map) => self.release_map(MOUSE, now),
            None => {}
        }
    }

    fn release_map(&mut self, finger: u64, now: &Situation) {
        let choice = self.map.as_mut().and_then(|map| map.release(finger));
        let Some(choice) = choice.filter(|_| !now.is_battle) else { return };
        self.turn(Page::Game);
        self.commands.push(match choice {
            MapChoice::Place(at) => Command::Jump(at),
            MapChoice::Find(find) => Command::Find(find),
        });
    }

    /// Ввод. true: он был для экрана, дальше его не передавать.
    pub fn handle(&mut self, event: &InputEvent, now: &Situation) -> bool {
        let is_game = self.page == Page::Game;
        match event {
            InputEvent::KeyDown { code, is_repeat } => {
                let is_erasing = code == "Backspace";
                if *is_repeat && !is_erasing {
                    return !is_game;
                }
                self.type_key(code, now) || self.page_key(code, now) || self.city_key(code, now)
            }
            InputEvent::Text(text) => {
                let typing = if self.page == Page::Start { &mut self.nickname } else { &mut self.search.typing };
                // клавиша, открывшая поиск, приходит ещё и буквой
                let is_opener = typing.text.is_empty() && matches!(text.as_str(), "/" | ".");
                if typing.is_focused && !is_opener {
                    typing.add(text);
                }
                !is_game
            }
            InputEvent::Point { x, y } => {
                self.spots.pointer = Some([*x, *y]);
                if let Some(grab) = self.grab {
                    self.pull(grab, [*x, *y], now.now);
                }
                false
            }
            InputEvent::Captured(is_captured) => {
                if *is_captured {
                    self.spots.pointer = None;
                } else if !now.has_card {
                    self.open_menu();
                }
                false
            }
            InputEvent::MouseDown(button) if !is_game || self.spots.pointer.is_some_and(|at| self.spots.find(at).is_some()) => {
                if let (MouseButton::Left, Some(at)) = (button, self.spots.pointer) {
                    self.press(at, now);
                }
                true
            }
            InputEvent::MouseUp(MouseButton::Left) => {
                self.release(now);
                false
            }
            InputEvent::Wheel(down) => self.wheel(*down),
            InputEvent::TouchDown { id, x, y } => self.touch(*id, [*x, *y], now),
            InputEvent::TouchMove { id, x, y } => self.move_touch(*id, [*x, *y], now),
            InputEvent::TouchUp { id } => {
                if self.page == Page::Map && self.grab != Some(Grab::Map) {
                    self.release_map(*id, now);
                }
                self.release(now);
                self.spots.pointer = None;
                false
            }
            InputEvent::Focused(false) => {
                self.grab = None;
                false
            }
            _ => false,
        }
    }

    fn touch(&mut self, id: u64, at: [f64; 2], now: &Situation) -> bool {
        let is_spot = self.spots.find(at).is_some();
        if self.page == Page::Map && !is_spot {
            if let Some(map) = &mut self.map {
                map.press(id, at);
            }
            return true;
        }
        if self.page == Page::Game && !is_spot {
            return false;
        }
        self.spots.pointer = Some(at);
        self.press(at, now);
        true
    }

    fn move_touch(&mut self, id: u64, at: [f64; 2], now: &Situation) -> bool {
        if let Some(grab) = self.grab {
            self.pull(grab, at, now.now);
        } else if let Some(map) = &mut self.map {
            map.drag(id, at);
        }
        self.page != Page::Game
    }

    fn wheel(&mut self, down: f64) -> bool {
        if self.search.typing.is_focused {
            self.search.scroll(down);
            return true;
        }
        match (self.page, self.spots.pointer, &mut self.map) {
            (Page::Map, Some(at), Some(map)) => map.wheel(at, down),
            (Page::Graphics, ..) => self.graphics.scroll(down),
            (Page::Game, ..) => return false,
            _ => {}
        }
        true
    }

    /// Начинает раскладку кадра: места нажатий собираются заново.
    pub const fn spots(&mut self) -> &mut Spots<Hit> {
        &mut self.spots
    }

    pub fn begin(&mut self) {
        self.spots.clear();
    }

    pub fn show_start(&mut self, desk: &mut Desk, view: &StartView) {
        if self.page == Page::Start {
            start::show(desk, &mut self.spots, &self.nickname, view);
        }
    }

    pub fn show_menu(&mut self, desk: &mut Desk, ground: &CityGround, view: &MenuView) {
        if self.page == Page::Menu {
            panel::show(desk, &mut self.spots, &mut self.search, ground, view);
        }
    }

    pub fn show_graphics(&mut self, desk: &mut Desk, graphics: &Graphics, news: &FrameNews) {
        if self.page == Page::Graphics {
            self.graphics.show(desk, &mut self.spots, graphics, news);
        }
    }

    /// Карта города. В бою на ней нет поиска и станций.
    pub fn show_map(&mut self, desk: &mut Desk, ground: &CityGround, view: &MapView, overlay: Option<Overlays>, is_battle: bool) {
        let Some(map) = self.map.as_mut().filter(|_| self.page == Page::Map) else { return };
        map.show(desk, &ground.city, view, overlay);
        if !is_battle {
            let panel = "rgba(18,21,25,.8)";
            let look = BoxLook { at: [16.0, 16.0], width: 300.0, list_width: 300.0, field: panel, list: panel, room: desk.height() * 0.6 };
            self.search.show(desk, &mut self.spots, ground, &look, (Hit::Search, Hit::Result));
        }
        let close = Plate {
            text: "Закрыть".to_owned(),
            ink: Ink::new(15.0, 500, WHITE),
            ground: "rgba(18,21,25,.8)",
            padding: [18.0, 11.25],
            radius: 12.0,
        };
        let frame = desk.put("map-close", close, Place::new(desk.width() - 16.0, 16.0, [1.0, 0.0]));
        self.spots.add(frame, Hit::Map);
    }

    /// Станции для карты.
    pub fn stations(&mut self, ground: &CityGround) -> Vec<super::map::places::Station> {
        self.search.places(ground).stations.clone()
    }

    pub fn show_toast(&mut self, desk: &mut Desk) {
        let Some(Toast { text, since, until }) = &self.toast else { return };
        if desk.now > until + TOAST_FADE || self.is_bare {
            self.toast = None;
            return;
        }
        let opacity = progress(desk.now, *since, TOAST_FADE).min(1.0 - progress(desk.now, *until, TOAST_FADE));
        let plate =
            Plate { text: text.clone(), ink: Ink::new(14.0, 500, WHITE), ground: "rgba(18,21,25,.8)", padding: [16.0, 9.0], radius: 12.0 };
        let y = 24.0 - 10.0 * (1.0 - opacity);
        desk.put("toast", plate, Place::new(desk.width() / 2.0, y, [0.5, 0.0]).faded(opacity));
    }
}
