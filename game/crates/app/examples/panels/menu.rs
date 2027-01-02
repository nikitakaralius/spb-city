use app::screen::controls::{Spots, Typing};
use app::screen::menu::graphics::{FrameNews, GraphicsPanel};
use app::screen::menu::panel::{self, MenuView};
use app::screen::menu::search_box::SearchBox;
use app::screen::menu::tips::{self, Situation};

use app::screen::pages::Hit;
use app::screen::start::{self, StartView};
use render::device::Device;
use render::quality::{Care, Graphics};
use render::settings::{GraphicsSettings, Setting, SettingsHome};
use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use shared::motion::PlayerMode;

use crate::gallery::Gallery;
use crate::map::open_ground;

const PAGE: [f64; 2] = [1400.0, 900.0];

const fn situation(mode: PlayerMode, is_battle: bool) -> Situation {
    Situation { mode, is_in_jet: false, can_leave_plane: false, is_flooded: false, is_battle }
}

fn menu(mode: PlayerMode, is_battle: bool) -> MenuView {
    MenuView {
        situation: situation(mode, is_battle),
        time: TimeOfDay::Dusk,
        weather: WeatherKind::Cloud,
        is_flooding: false,
        is_frozen: false,
        car: "classic",
        volume: 0.6,
        is_sound_on: true,
        finish: None,
    }
}

fn graphics() -> Graphics {
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 2.0 };
    let mut settings = GraphicsSettings::new(home, 2);
    settings.choose(Setting::Exposure, 0.5, 2);
    settings.choose(Setting::Resolution, 1.5, 2);
    let mut graphics = Graphics::new(Device::recognize("Apple M4 Pro", false), Care::new(0), settings, 2);
    graphics.is_auto = true;
    graphics
}

fn pointing(at: [f64; 2]) -> Spots<Hit> {
    let mut spots = Spots::default();
    spots.pointer = Some(at);
    spots
}

pub fn shoot(gallery: &mut Gallery, wanted: &str) {
    let is_wanted = |name: &str| name.contains(wanted);
    if is_wanted("menu") || is_wanted("search") {
        let ground = open_ground();
        for (name, view) in [("menu-city", menu(PlayerMode::Walk, false)), ("menu-battle", menu(PlayerMode::Walk, true))] {
            let mut search = SearchBox::default();
            gallery.shoot(name, PAGE, 1.0, 5000.0, |desk| {
                let mut spots = pointing([700.0, 300.0]);
                panel::show(desk, &mut spots, &mut search, &ground, &view);
            });
        }
        let mut search = SearchBox::default();
        search.focus();
        search.typing.add("невский 2");
        gallery.shoot("search", PAGE, 1.0, 5000.0, |desk| {
            let mut spots = pointing([500.0, 200.0]);
            panel::show(desk, &mut spots, &mut search, &ground, &menu(PlayerMode::Walk, false));
        });
    }
    if is_wanted("tips") {
        let places =
            [("tips-walk", PlayerMode::Walk, 1600.0), ("tips-car", PlayerMode::Car, 1600.0), ("tips-narrow", PlayerMode::Walk, 900.0)];
        for (name, mode, width) in places {
            gallery.shoot(name, [width, 300.0], 1.0, 5000.0, |desk| {
                tips::show(desk, &situation(mode, false), false);
            });
        }
    }
    if is_wanted("graphics") {
        let news = FrameNews {
            fps: 118.0,
            frame: 8.4,
            processor: 2.3,
            triangles: 1.4e6,
            calls: 391,
            size: [2800, 1800],
            card: "Apple M4 Pro".into(),
        };
        for (name, down) in [("graphics", 0.0), ("graphics-end", 5000.0)] {
            let mut settings = GraphicsPanel::default();
            gallery.shoot(name, PAGE, 1.0, 5000.0, |desk| {
                let mut spots = pointing([1100.0, 320.0]);
                settings.show(desk, &mut spots, &graphics(), &news);
                settings.scroll(down);
            });
        }
    }
    if is_wanted("start") {
        let nickname = Typing { text: "Никита".into(), is_focused: true, longest: 20 };
        let loading = Some((0.4, "Строим город".to_owned()));
        for (name, view) in [
            (
                "start-city",
                StartView {
                    is_battle: false, loading: None, is_alone: false, way_back: Some("Вернуться: Невский проспект".into())
                },
            ),
            ("start-battle", StartView { is_battle: true, loading: None, is_alone: false, way_back: None }),
            ("start-loading", StartView { is_battle: false, loading, is_alone: false, way_back: None }),
        ] {
            gallery.shoot(name, PAGE, 1.0, 5200.0, |desk| start::show(desk, &mut Default::default(), &nickname, &view));
        }
    }
}
