use crate::cover::Cover;
use crate::game::WindowSize;
use crate::input::Input;
use crate::launch::LaunchOptions;
use crate::pacing::Pacer;
use crate::part::Setup;
use crate::parts::battle::Battle;
use crate::parts::car::Car;
use crate::parts::net::Net;
use crate::parts::outdoors::Outdoors;
use crate::parts::people::People;
use crate::parts::player::Player;
use crate::parts::police::Police;
use crate::parts::props::Props;
use crate::parts::screen::Screen;
use crate::parts::sights::Sights;
use crate::parts::sound::Sound;
use crate::parts::streets::Streets;
use crate::parts::town::Town;
use crate::parts::weapon::Weapon;
use crate::platform::Platform;
use canvas::Studio;
use render::frame_view::FrameView;
use render::settings::Setting;
use render::stage::Stage;
use shared::city::City;
use shared::random::SeededRandom;
use std::sync::Arc;
use world::office::Office;
use world::physics::ground::CityGround;

/// Время этого кадра.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// миллисекунды с запуска
    pub now: f64,
    /// они же в секундах
    pub seconds: f64,
    /// прошло с прошлого кадра, секунды, не больше 0,05
    pub dt: f64,
}

/// Просьба к программе. Выполняется между кадрами.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    /// уровень от 0 до 3; None: подбирать самой
    Quality(Option<usize>),
    Setting(Setting, f64),
    ResetSetting(Setting),
    ResetSettings,
    /// перенос закончился: прежние прохожие и машины не нужны, сглаживание забывает прошлое
    Arrived,
    FullScreen,
    /// Из города в бой или обратно.
    CrossOver,
    Exit,
}

/// Все части игры и то, что у них общее.
pub struct World {
    pub city: Arc<City>,
    /// всё, что можно спросить у города о точке: высота, вода, стены, дороги
    pub ground: CityGround,
    pub studio: Studio,
    pub platform: Platform,
    pub launch: LaunchOptions,
    pub input: Input,
    pub random: SeededRandom,
    pub moment: Moment,
    pub pacer: Pacer,
    pub window: WindowSize,
    /// снимок игрока, по которому рисуют этот кадр; до кадра это прошлый
    pub view: FrameView,
    /// город ещё закрыт заставкой: сетки грузятся все сразу, улицы стоят
    pub is_veiled: bool,
    /// начальный экран не отпускает игрока: город готов, но ещё закрыт
    pub holds_veil: bool,
    /// сколько осталось догрузить вокруг игрока; 0: город можно открывать
    pub left: usize,
    /// открыта карта: игрок стоит, рисуют изредка
    pub is_map_open: bool,
    /// сколько узоров материалов не испечено
    pub patterns_left: usize,
    /// прошлый кадр поверх скачка картинки
    pub cover: Cover,
    requests: Vec<Request>,

    pub town: Town,
    pub props: Props,
    pub sights: Sights,
    pub outdoors: Outdoors,
    pub player: Player,
    pub car: Car,
    pub streets: Streets,
    pub people: People,
    pub weapon: Weapon,
    pub police: Police,
    pub sound: Sound,
    pub net: Net,
    pub battle: Battle,
    pub screen: Screen,
}

impl World {
    pub(crate) fn new(
        stage: &mut Stage,
        city: Arc<City>,
        studio: Studio,
        platform: Platform,
        launch: LaunchOptions,
        window: WindowSize,
    ) -> Self {
        let seed = launch.seed.unwrap_or_else(|| platform.clock.date() as u64 as u32);
        let mut random = SeededRandom::new(seed);
        #[cfg_attr(target_arch = "wasm32", expect(clippy::arc_with_non_send_sync, reason = "на странице один поток"))]
        let office = Arc::new(Office::new(Arc::clone(&city), studio.clone(), stage.scene.graphics.device.is_mobile));
        let mut setup = Setup {
            stage,
            city: &city,
            studio: &studio,
            platform: &platform,
            office: &office,
            launch: &launch,
            window,
            random: &mut random,
        };
        Self {
            outdoors: Outdoors::new(&mut setup),
            town: Town::new(&mut setup),
            props: Props::new(&mut setup),
            sights: Sights::new(&mut setup),
            player: Player::new(&mut setup),
            car: Car::new(&mut setup),
            streets: Streets::new(&mut setup),
            people: People::new(&mut setup),
            weapon: Weapon::new(&mut setup),
            police: Police::new(&mut setup),
            sound: Sound::new(&mut setup),
            net: Net::new(&mut setup),
            battle: Battle::new(&mut setup),
            screen: Screen::new(&mut setup),
            ground: CityGround::new(Arc::clone(&city)),
            city,
            studio,
            platform,
            launch,
            input: Input::default(),
            random,
            moment: Moment::default(),
            pacer: Pacer::default(),
            window,
            view: FrameView::default(),
            is_veiled: true,
            holds_veil: false,
            left: usize::MAX,
            is_map_open: false,
            patterns_left: 0,
            cover: Cover::new(stage),
            requests: vec![],
        }
    }

    pub fn ask(&mut self, request: Request) {
        self.requests.push(request);
    }

    pub(crate) fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Общее для снимка кадра, что не принадлежит ни одной части.
    pub(crate) fn describe(&self, view: &mut FrameView) {
        view.is_veiled = self.is_veiled;
        view.frame_divisor = self.pacer.divisor();
        view.has_heavy_job = self.pacer.job_now().is_some();
    }
}
