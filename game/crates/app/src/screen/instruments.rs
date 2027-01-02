//! Приборы игрока: всё, что видно во время игры, снизу вверх.

use canvas::Canvas;
use play::battle::BattleView;
use play::battle::story::Page as BattlePage;
use play::health::screen::HealthView;
use shared::js::max;
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;
use world::physics::ground::{CityGround, distance_outside_city};
use world::sights::labels::Labels;

use super::command::Command;
use super::controls::Spots;
use super::desk::{Desk, progress};
use super::draw::{Ink, WHITE};
use super::hud::battle::{self, BattlePanel};
use super::hud::bench::{self, Pictures};
use super::hud::health::{Body, HealthPanel};
use super::hud::label::Paragraph;
use super::hud::note::PlaceNote;
use super::hud::prompt::Prompt;
use super::hud::wanted::WantedPanel;
use super::hud::{cabin, car, flight, kill, people, shot, weapon};
use super::layer::Place;
use super::map::caption::{Caption, Walker, describe};
use super::map::labels::LandmarkLabels;
use super::map::mini::{MiniMap, MiniView};
use super::menu::search_box::stand_at_viewpoint;
use super::menu::tips;
use super::pages::Hit;
use super::shown::Shown;

/// Адрес ищут не в каждом кадре, мс.
const CAPTION_PAUSE: f64 = 200.0;
/// У́же этого подсказки переезжают наверх.
const NARROW: f64 = 1180.0;
const MARGIN: f64 = 24.0;
/// У́же этого адрес делится на строки, чтобы не залезть под подсказки.
const CROWDED: f64 = 1560.0;
const ADDRESS: f64 = 200.0;
/// Подсказка действия стоит над подсказками клавиш.
const ACTION_RISE: f64 = 150.0;
const BENCH_FADE: f64 = 140.0;
const SEARCH_FADE: f64 = 160.0;

/// Где игрок и что вокруг.
#[derive(Clone, Copy)]
pub struct Surroundings<'a> {
    pub ground: &'a CityGround,
    pub at: [f64; 2],
    pub yaw: f64,
    pub height: f64,
    pub situation: tips::Situation,
    pub water_level: f64,
    pub camera: &'a CameraMatrices,
    /// Подписи мест включены.
    pub are_labels_on: bool,
    /// Меню и настройки закрывают середину.
    pub is_paused: bool,
    /// Открыты настройки: список оружия и миникарта прячутся, само оружие видно.
    pub is_tuning: bool,
    /// Меню уже открывали, звать в него больше не надо.
    pub has_opened_menu: bool,
}

/// Что бой прячет с экрана.
#[derive(Clone, Copy, Default)]
struct Covered {
    /// Оружие, прицел и подсказки.
    arms: bool,
    address: bool,
    /// Итог боя закрывает всё.
    card: bool,
}

impl Covered {
    fn by(battle: Option<&BattleView>, mode: PlayerMode) -> Self {
        let Some(BattlePage { watch, card, .. }) = battle.map(|battle| &battle.page) else { return Self::default() };
        let is_flying = matches!(mode, PlayerMode::Plane | PlayerMode::Fall | PlayerMode::Glide);
        Self { arms: is_flying || watch.is_some() || card.is_some(), address: is_flying, card: card.is_some() }
    }
}

#[derive(Default)]
pub struct Instruments {
    health: HealthPanel,
    map: MiniMap,
    labels: LandmarkLabels,
    wanted: WantedPanel,
    battle: BattlePanel,
    pictures: Pictures,
    note: PlaceNote,
    caption: Caption,
    caption_at: Option<f64>,
    bench_since: Option<f64>,
    search_since: Option<f64>,
}

/// Доля появления: отсчёт начинается с первого кадра, когда показывают.
fn appeared(since: &mut Option<f64>, is_shown: bool, now: f64, length: f64) -> f64 {
    if !is_shown {
        *since = None;
        return 0.0;
    }
    progress(now, *since.get_or_insert(now), length)
}

/// Подписи над тем, что стоит в городе.
fn show_places(desk: &mut Desk, spots: &mut Spots<Hit>, shown: &Shown, is_clear: bool) {
    if is_clear {
        people::show_names(desk, &shown.names);
        shot::show_wounded(desk, &shown.wounded);
        if let Some(offer) = &shown.car_offer {
            car::show_offer(desk, offer);
        }
        if let Some(words) = shown.action {
            let place = Place::new(desk.width() / 2.0, desk.height() - ACTION_RISE, [0.5, 1.0]);
            desk.put("action", Prompt::action("E", words).colored(WHITE), place);
        }
        if shown.is_car_stuck {
            let place = Place::new(desk.width() / 2.0, desk.height() - ACTION_RISE, [0.5, 1.0]);
            let button = desk.put("road", Prompt::news("Вернуть на дорогу · Backspace").over("#e0006b"), place);
            spots.add(button, Hit::Resume(Command::ReturnToRoad));
        }
        if shown.is_outside {
            let place = Place::new(desk.width() / 2.0, desk.height() - ACTION_RISE, [0.5, 1.0]);
            let button = desk.put("edge", Prompt::news("Вернуться в город").over("#1f5fc4"), place);
            spots.add(button, Hit::Resume(Command::Stand(stand_at_viewpoint(0))));
        }
    }
}

impl Instruments {
    pub fn show(&mut self, desk: &mut Desk, spots: &mut Spots<Hit>, shown: &mut Shown, sights: &mut Labels, around: &Surroundings) {
        let mode = around.situation.mode;
        let covered = Covered::by(shown.battle.as_ref(), mode);
        let is_dead = shown.health.as_ref().is_some_and(|health| health.death.is_some());
        let is_busy = shown.bench.is_some() || shown.search.is_some();
        let is_clear = !is_dead && !around.is_paused && !covered.card;

        self.labels.show(desk, sights, around.camera, mode, around.are_labels_on);
        show_places(desk, spots, shown, is_clear);
        self.show_health_edges(desk, shown);
        if let Some(panel) = &shown.jet {
            flight::show_jet(desk, panel);
        }
        flight::show_grapple(desk, shown.rope, shown.grapple.as_deref().filter(|_| is_clear));
        if let Some(hud) = shown.weapon.as_ref().filter(|_| !covered.arms && !is_dead && shown.bench.is_none()) {
            weapon::show(desk, hud, weapon::Cover { has_list: !around.is_tuning, has_finds: shown.search.is_none() && !around.is_paused });
        }
        self.show_fight(desk, shown);
        if let Some(dash) = &shown.dash {
            car::show_dash(desk, dash);
        }
        self.show_corner(desk, spots, shown, around, &covered, is_clear);
        if let Some(stars) = shown.stars.as_ref().filter(|_| is_clear) {
            self.wanted.show(desk, stars, if desk.width() <= NARROW { 72.0 } else { MARGIN });
        }
        people::show_kills(desk, shown.kills.iter());
        if !covered.arms && !is_busy && !is_dead && !around.is_paused {
            tips::show(desk, &around.situation, !around.has_opened_menu);
        }
        if let Some(panel) = shown.seats.as_ref().filter(|_| is_clear) {
            cabin::show(desk, spots, panel);
        }
        self.show_battle(desk, spots, shown, mode, is_clear);
        self.show_details(desk, shown);
        self.health.show_death(desk, shown.health.as_ref().and_then(|health| health.death.as_deref()));
    }

    fn show_health_edges(&mut self, desk: &mut Desk, shown: &Shown) {
        let view = |health: &super::shown::Health| HealthView { bar: health.bar, redness: health.redness, death: None };
        let Some(health) = shown.health.as_ref().map(view) else { return };
        let is_cold = shown.battle.as_ref().is_some_and(|battle| battle.is_cold);
        self.health.show_edges(desk, &Body { health, stamina: None, charge: None, is_battle: false, is_cold });
    }

    fn show_fight(&mut self, desk: &mut Desk, shown: &Shown) {
        if let Some((opacity, is_kill)) = shown.hit {
            shot::show_hit(desk, opacity, is_kill);
        }
        shown.shots.iter().for_each(|arrow| shot::show_arrow(desk, *arrow));
        if let Some(mark) = shown.kill.as_ref().filter(|mark| mark.is_shown(desk.now)) {
            kill::show(desk, mark);
        }
    }

    /// Левый нижний угол: миникарта, адрес, здоровье и люди.
    fn show_corner(
        &mut self,
        desk: &mut Desk,
        spots: &mut Spots<Hit>,
        shown: &mut Shown,
        around: &Surroundings,
        covered: &Covered,
        is_clear: bool,
    ) {
        let Shown { finds, mini_marks, online, health, metro, stars, battle, .. } = shown;
        let Surroundings { ground, at, yaw, height, situation, water_level, .. } = *around;
        let view = MiniView {
            at,
            yaw,
            height,
            mode: situation.mode,
            is_wanted: stars.as_ref().is_some_and(|stars| stars.level > 0),
            is_flooded: situation.is_flooded,
            is_battle: situation.is_battle,
            finds,
        };
        let mut marks = |canvas: &mut Canvas, scale: f64, edge: f64| {
            for draw in mini_marks.iter_mut() {
                canvas.save();
                draw(canvas, scale, edge);
                canvas.restore();
            }
        };
        let x = if around.is_tuning {
            MARGIN + MiniMap::width(&view) + 16.0
        } else {
            let map = self.map.show(desk, [MARGIN, desk.height() - MARGIN], ground, &view, &mut marks);
            spots.add(map, Hit::Map);
            map.right() + 16.0
        };
        let mut bottom = desk.height() - MARGIN - 4.0;
        if let Some(online) = online.clone() {
            let frame = desk.put("online", online, Place::new(x, bottom, [0.0, 1.0]));
            spots.add(frame, Hit::Roster);
            bottom = frame.y - 6.0;
        }
        if !covered.address {
            if self.caption_at.is_none_or(|last| (desk.now - last).abs() > CAPTION_PAUSE) {
                self.caption_at = Some(desk.now);
                let outside = max(0.0, distance_outside_city(at[0], at[1]));
                let walker = Walker { at, yaw, height, mode: situation.mode, outside, water_level, metro: metro.clone() };
                self.caption = describe(ground, &walker);
            }
            let room = if desk.width() <= CROWDED { ADDRESS } else { f64::INFINITY };
            let Caption { street, house } = &self.caption;
            if !house.is_empty() {
                let house = Paragraph { text: house.clone(), ink: Ink::new(13.0, 500, WHITE), room, line: 1.35 };
                bottom = desk.put("house", house, Place::new(x, bottom, [0.0, 1.0]).faded(0.8)).y - 1.0;
            }
            if !street.is_empty() {
                let street = Paragraph { text: street.clone(), ink: Ink::new(17.0, 650, WHITE), room, line: 1.15 };
                bottom = desk.put("street", street, Place::new(x, bottom, [0.0, 1.0])).y - 8.0;
            }
        }
        if let Some(health) = health {
            let body = Body {
                health: HealthView { bar: health.bar, redness: health.redness, death: None },
                stamina: health.stamina,
                charge: battle.as_ref().and_then(|battle| battle.charge),
                is_battle: situation.is_battle,
                is_cold: false,
            };
            bottom = self.health.show_bars(desk, [x, bottom], &body);
        }
        if !situation.is_battle && is_clear {
            self.note.show(desk, [x, bottom - 14.0], at, height, situation.mode);
        }
    }

    fn show_battle(&mut self, desk: &mut Desk, spots: &mut Spots<Hit>, shown: &Shown, mode: PlayerMode, is_clear: bool) {
        let Some(BattleView { page, healing, offer, .. }) = &shown.battle else { return };
        if is_clear {
            self.battle.show(desk, spots, page, [mode == PlayerMode::Plane, matches!(mode, PlayerMode::Fall | PlayerMode::Glide)]);
            battle::show_healing(desk, healing);
            if let Some(offer) = offer {
                battle::show_scooter(desk, offer);
            }
        }
        self.battle.show_card(desk, spots, page, shown.is_victory);
    }

    /// Обвес и рюкзак.
    fn show_details(&mut self, desk: &mut Desk, shown: &Shown) {
        let bench = appeared(&mut self.bench_since, shown.bench.is_some(), desk.now, BENCH_FADE);
        let search = appeared(&mut self.search_since, shown.search.is_some(), desk.now, SEARCH_FADE);
        let Some(models) = &shown.models else { return };
        if let Some((name, view)) = &shown.bench {
            bench::show_bench(desk, &mut self.pictures, (*name, view), models, bench);
        }
        if let Some(view) = &shown.search {
            bench::show_search(desk, &mut self.pictures, view, models, search);
        }
    }
}
