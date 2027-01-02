use render::camera_rig::CameraPose;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
use shared::js::{atan2, exp, max};
use shared::math::{Vec3, clamp, length2};
use shared::motion::PlayerMode;
use std::f64::consts::PI;

use super::around::Around;
use super::arrival::{Arrival, JumpReadiness, PendingJump};
use super::boat::{Boat, BoatSpot, find_boat_spot};
use super::glide::{FlightStart, Glide};
use super::ride::{Place, Ride, RideSpot, is_far};
use super::roof::RoofWalk;
use super::tram::TramRide;
use super::walk::Walking;
use super::{EYES, Input, Moment, Player, PlayerEvent, along_look, colonnade, edge_slowdown, fly, placement};
use crate::physics::ground::{GROUND_HEIGHT, SurfaceKind};
use crate::physics::surroundings::Action;
use crate::traffic::trams::StreetTram;

/// За краем карты можно уйти на столько.
const BEYOND: f64 = 3200.0;
const LANDING_SHAKE: f64 = 0.12;
const FADED_SHAKE: f64 = 0.004;
/// Куда спускаются с колоннады: место и курс.
const BELOW_COLONNADE: ([f64; 2], f64) = ([-452.0, -612.0], 303.0);
const RIDE_LOOK: f64 = -0.2;
const LEVEL_LOOK: f64 = 0.04;

/// Кто сейчас решает за игрока, где ему быть.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    #[default]
    Free,
    /// Сидит пассажиром в чужой машине.
    Passenger,
    /// Идёт гонка: место и режим даёт сервер.
    Race,
}

/// Игрок и всё, на чём он движется.
#[derive(Clone, Debug, Default)]
pub struct Locomotion {
    pub player: Player,
    pub walking: Walking,
    pub roof: RoofWalk,
    pub boat: Boat,
    pub tram: TramRide,
    pub glide: Glide,
    pub ride: Ride,
    /// Скорость свободного полёта: на восток, вверх, на север.
    pub fly_velocity: [f64; 3],
    pub hold: Hold,
    jump: Option<PendingJump>,
}

fn radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

impl Locomotion {
    pub fn jump(&self) -> Option<&PendingJump> {
        self.jump.as_ref()
    }

    /// За краем города время игрока течёт медленнее. Столько прошло для него.
    pub fn slowed(&self, dt: f64, input: Input) -> f64 {
        let player = &self.player;
        if player.is_carried() {
            return dt;
        }
        let direction = match player.mode {
            PlayerMode::Walk | PlayerMode::Fly => along_look(player.yaw, input.forward, input.side),
            _ => along_look(player.yaw, shared::js::or(input.forward, 1.0), 0.0),
        };
        dt * edge_slowdown(player.x, player.y, direction)
    }

    /// Не выпускает далеко за карту.
    pub fn keep_on_map(&mut self) {
        let side = |at: f64, low: f64, count: usize| clamp(at, low - BEYOND, low + count as f64 * TILE_SIZE + BEYOND);
        self.player.x = side(self.player.x, CITY_MIN_X, TILE_COLUMNS);
        self.player.y = side(self.player.y, CITY_MIN_Y, TILE_ROWS);
    }

    /// Двигает игрока по вводу в текущем режиме. Машину ведёт тот, кому она принадлежит: ему нужны [`Self::slowed`] и [`Self::keep_on_map`].
    /// Чужое место для [`PlayerMode::Plane`] двигает [`Self::step_ride`].
    pub fn step(&mut self, moment: &mut Moment<'_>) {
        if self.hold != Hold::Free {
            return;
        }
        let input = moment.input;
        moment.dt = self.slowed(moment.dt, input);
        match self.player.mode {
            PlayerMode::Walk => self.step_walk(moment),
            PlayerMode::Boat => self.boat.step(&mut self.player, moment, &mut self.walking.bounce),
            PlayerMode::Roof => self.roof.step(&mut self.player, moment),
            PlayerMode::Top => colonnade::walk(&mut self.player, moment),
            PlayerMode::Tram => {
                if self.tram.walk(&self.player, moment) {
                    self.tram.leave(&mut self.player, moment, false);
                }
            }
            PlayerMode::Fly => {
                if !moment.legs.fly(moment.dt, &mut self.player, input) {
                    fly::fly(&mut self.player, &mut self.fly_velocity, moment);
                }
            }
            PlayerMode::Glide => self.step_glide(moment),
            PlayerMode::Intro | PlayerMode::Car | PlayerMode::Sub | PlayerMode::Plane | PlayerMode::Fall | PlayerMode::Jet => {}
        }
        if self.player.mode == PlayerMode::Boat {
            self.walking.last = None;
        }
        self.keep_on_map();
        moment.input = input;
    }

    fn step_walk(&mut self, moment: &mut Moment<'_>) {
        let input = moment.input;
        moment.input.forward *= moment.legs.walk_speed();
        moment.input.side *= moment.legs.walk_speed();
        moment.input.is_fast = moment.legs.runs(&mut self.player, input.is_fast, input.forward);
        let Some((id, seat)) = self.walking.step(&mut self.player, moment) else { return };
        if let Some(tram) = moment.around.trams.iter().find(|tram| tram.id == id) {
            self.tram.board(&mut self.player, moment, tram, Some(seat));
        }
    }

    fn step_glide(&mut self, moment: &mut Moment<'_>) {
        let Some((kind, sink)) = self.glide.step(&mut self.player, moment) else { return };
        let (x, y, height) = (self.player.x, self.player.y, self.player.ground);
        match kind {
            SurfaceKind::Roof => {
                self.stand_on_roof(moment, [x, y, height]);
                moment.legs.land(&mut self.player, sink, None);
            }
            // над водой дальше действует ходьба: она роняет в воду и включает плавание, а зимой ставит на лёд
            SurfaceKind::Water => {
                self.player.mode = PlayerMode::Walk;
                self.player.ground = moment.around.water_level;
                self.player.is_in_air = true;
                self.player.rise = -sink;
            }
            SurfaceKind::Ground | SurfaceKind::Sight | SurfaceKind::Loading => {
                self.player.mode = PlayerMode::Walk;
                let pushed = moment.around.ground.push_out_of_walls(x, y, 0.45, height, f64::NEG_INFINITY);
                self.player.stand_at(pushed.x, pushed.y, height);
                self.player.rise = 0.0;
                self.player.shake = LANDING_SHAKE;
                moment.events.push(PlayerEvent::Step);
                moment.legs.land(&mut self.player, sink, None);
            }
        }
    }

    /// Везёт в трамвае. Зовётся каждый кадр после того, как трамваи сдвинулись. `time`: часы игры, секунды.
    pub fn step_tram_ride(&mut self, moment: &mut Moment<'_>, time: f64) {
        self.tram.ride(&mut self.player, moment, time);
    }

    /// Уводит камеру за самолёт и за купол, а после посадки плавно возвращает к глазам.
    pub fn place_camera(&mut self, dt: f64, around: &Around<'_>, pose: &mut CameraPose) {
        let player = &self.player;
        match player.mode {
            PlayerMode::Plane => {
                let Place { x, y, height } = self.ride.camera;
                pose.position = Vec3::new(x, height, -y);
            }
            PlayerMode::Glide | PlayerMode::Walk | PlayerMode::Roof => {
                let mut place = [pose.position.x, -pose.position.z, pose.position.y];
                pose.roll += self.glide.place_camera(dt, player, around, &mut place);
                pose.position = Vec3::new(place[0], place[2], -place[1]);
            }
            _ => {}
        }
    }

    /// Тряска головы затухает. Отвечает, какую показать в этом кадре.
    pub fn calm_shake(&mut self, dt: f64) -> f64 {
        let player = &mut self.player;
        if !matches!(player.mode, PlayerMode::Walk | PlayerMode::Boat) || self.jump.is_some() || player.shake <= FADED_SHAKE {
            return 0.0;
        }
        player.shake *= exp(-dt * 6.0);
        player.shake
    }

    /// Кадр в чужом месте. Пока места нет, его не зовут и всё замирает.
    pub fn step_ride(&mut self, moment: &Moment<'_>, spot: &RideSpot) {
        self.ride.step(&mut self.player, moment, spot);
        self.keep_on_map();
    }

    /// Ставит игрока в точку, ищет свободное место рядом. `fly_height`: сразу в полёт на этой высоте.
    pub fn place(&mut self, moment: &mut Moment<'_>, at: [f64; 2], yaw_degrees: f64, fly_height: Option<f64>) {
        if self.hold == Hold::Race {
            return;
        }
        let ground = moment.around.ground;
        let [x, y] = if fly_height.is_some() { at } else { placement::step_outside(ground, at) };
        if !matches!(self.player.mode, PlayerMode::Fly | PlayerMode::Sub) {
            self.become_walker();
        }
        let player = &mut self.player;
        (player.x, player.y) = (x, y);
        (player.yaw, player.pitch) = (radians(yaw_degrees), LEVEL_LOOK);
        player.rise = 0.0;
        self.glide.stop();
        if let Some(height) = fly_height {
            self.player.mode = PlayerMode::Fly;
            self.player.eye_height = height;
        } else if !self.stand_near(moment, at) {
            return;
        }
        self.fly_velocity = [0.0; 3];
        moment.events.push(PlayerEvent::StreetsEmptied);
    }

    /// Ставит на землю рядом. `false`: земли рядом нет, пересадили в катер.
    fn stand_near(&mut self, moment: &mut Moment<'_>, requested: [f64; 2]) -> bool {
        let (ground, player) = (moment.around.ground, &mut self.player);
        let here = [player.x, player.y];
        let found = ground.height(here[0], here[1], 30.0).map(|height| (here, height)).or_else(|| placement::find_shore(ground, here));
        if found.is_none() && !moment.around.is_frozen() && player.mode == PlayerMode::Walk {
            let spot = find_boat_spot(moment.around, [here[0], here[1], player.ground], here, player.yaw);
            if let Some(spot) = spot {
                self.board_boat(spot);
                moment.say("Берег далеко, дальше на катере");
                return false;
            }
        }
        let ([x, y], height) = found.unwrap_or((here, GROUND_HEIGHT));
        player.ground = height;
        let pushed = ground.push_out_of_walls(x, y, 0.45, height, f64::NEG_INFINITY);
        (player.x, player.y) = (pushed.x, pushed.y);
        placement::turn_to_open_view(player, ground);
        if player.mode == PlayerMode::Walk {
            placement::step_away_from_walls(player, ground);
        }
        player.pitch = placement::viewpoint_pitch(requested).unwrap_or(player.pitch);
        player.eye_height = if player.mode == PlayerMode::Fly { max(player.eye_height, 40.0) } else { player.ground + EYES };
        true
    }

    /// Ставит на ноги. Полёт над крышами при этом забывается.
    fn become_walker(&mut self) {
        if self.player.mode == PlayerMode::Roof {
            (self.player.is_in_air, self.player.is_jumping) = (false, false);
        }
        self.player.mode = PlayerMode::Walk;
    }

    fn place_here(&mut self, moment: &mut Moment<'_>) {
        self.place(moment, [self.player.x, self.player.y], self.player.yaw * 180.0 / PI, None);
    }

    /// Просьба сменить режим кнопкой или клавишей. Из самолёта и из-под купола так не выйти.
    /// Запреты боя проверяет тот, кто зовёт.
    pub fn request_mode(&mut self, moment: &mut Moment<'_>, mode: PlayerMode) {
        if self.hold == Hold::Race || self.player.is_carried() {
            return;
        }
        if let Some(jump) = &mut self.jump {
            jump.mode_after = Some(mode);
        }
        self.set_mode(moment, mode);
    }

    /// Меняет режим передвижения и расставляет игрока.
    pub fn set_mode(&mut self, moment: &mut Moment<'_>, mode: PlayerMode) {
        match self.hold {
            Hold::Race => return,
            Hold::Passenger => {
                if matches!(mode, PlayerMode::Car | PlayerMode::Walk) {
                    moment.events.push(PlayerEvent::SeatLeft);
                }
                return;
            }
            Hold::Free => {}
        }
        if self.player.mode == PlayerMode::Roof && mode != PlayerMode::Fly {
            self.become_walker();
            self.place_here(moment);
            if mode == PlayerMode::Walk {
                return;
            }
        }
        if self.player.mode == PlayerMode::Top && mode != PlayerMode::Fly {
            self.leave_colonnade(moment);
            if mode == PlayerMode::Walk {
                return;
            }
        }
        if self.player.mode == PlayerMode::Tram && mode == PlayerMode::Walk {
            self.tram.leave(&mut self.player, moment, false);
            return;
        }
        let needs_street = matches!(mode, PlayerMode::Walk | PlayerMode::Car);
        if moment.around.is_flooded() && needs_street && self.player.mode == PlayerMode::Boat {
            moment.say("Улицы под водой: можно плыть или лететь");
            return;
        }
        let mode = if moment.around.is_flooded() && needs_street { PlayerMode::Boat } else { mode };
        let before = self.player.mode;
        match mode {
            PlayerMode::Car => {
                if before != PlayerMode::Car {
                    moment.events.push(PlayerEvent::CarWanted);
                }
            }
            PlayerMode::Walk if before == PlayerMode::Car => moment.events.push(PlayerEvent::CarLeft),
            PlayerMode::Boat => self.look_for_boat(moment),
            PlayerMode::Walk if matches!(before, PlayerMode::Boat | PlayerMode::Fly | PlayerMode::Plane | PlayerMode::Glide) => {
                self.player.mode = mode;
                self.place_here(moment);
            }
            _ => {
                if mode == PlayerMode::Fly {
                    self.player.eye_height = max(self.player.eye_height, self.player.ground + 6.0);
                    self.player.rise = 0.0;
                    self.fly_velocity = [0.0, 3.0, 0.0];
                }
                self.player.mode = mode;
            }
        }
    }

    fn look_for_boat(&mut self, moment: &mut Moment<'_>) {
        if self.player.mode == PlayerMode::Boat {
            return;
        }
        let Player { x, y, ground, yaw, .. } = self.player;
        let Some(spot) = find_boat_spot(moment.around, [x, y, ground], [x, y], yaw) else {
            moment.say("Рядом нет воды, где пройдёт катер");
            return;
        };
        if length2(spot.at[0] - x, spot.at[1] - y) < 130.0 || moment.around.is_flooded() {
            self.board_boat(spot);
        } else {
            self.jump_to(Arrival::Boat(spot));
        }
    }

    /// Сажает в катер на этом месте.
    pub fn board_boat(&mut self, spot: BoatSpot) {
        if self.hold == Hold::Race {
            return;
        }
        self.boat.board();
        [self.player.x, self.player.y] = spot.at;
        self.player.yaw = spot.heading;
        self.player.boat_yaw = Some(spot.heading);
        self.player.pitch = 0.02;
        self.fly_velocity = [0.0; 3];
        self.player.mode = PlayerMode::Boat;
    }

    /// Ставит на крышу того, кто прилетел: на крюке, на параплане или к сценке. Пешком с улицы туда не попасть.
    pub fn stand_on_roof(&mut self, moment: &mut Moment<'_>, spot: [f64; 3]) {
        if self.hold == Hold::Race || self.player.mode == PlayerMode::Roof {
            return;
        }
        moment.events.extend([PlayerEvent::MapClosed, PlayerEvent::KeysReleased]);
        if matches!(self.player.mode, PlayerMode::Car | PlayerMode::Tram) {
            self.set_mode(moment, PlayerMode::Walk);
        }
        self.glide.stop();
        self.player.mode = PlayerMode::Roof;
        self.fly_velocity = [0.0; 3];
        self.roof.put(&mut self.player, spot);
    }

    /// Ставит вышедшего из машины: x, y и высота земли.
    pub fn stand_beside_car(&mut self, [x, y, height]: [f64; 3]) {
        if self.hold == Hold::Race {
            return;
        }
        self.player.mode = PlayerMode::Walk;
        self.player.stand_at(x, y, height);
        self.player.rise = 0.0;
        self.player.pitch = LEVEL_LOOK;
    }

    /// Просит поднять на колоннаду Исаакия.
    pub fn climb_colonnade(&mut self, moment: &mut Moment<'_>, yaw_degrees: f64) {
        if self.hold == Hold::Race {
            return;
        }
        moment.events.extend([PlayerEvent::MapClosed, PlayerEvent::KeysReleased]);
        self.jump_to(Arrival::Colonnade { yaw_degrees });
    }

    pub fn leave_colonnade(&mut self, moment: &mut Moment<'_>) {
        if self.hold == Hold::Race {
            return;
        }
        self.player.mode = PlayerMode::Walk;
        moment.events.push(PlayerEvent::SightLabels(false));
        let (at, yaw) = BELOW_COLONNADE;
        self.place(moment, at, yaw, None);
    }

    /// Сажает в трамвай, который стоит рядом.
    pub fn board_tram(&mut self, moment: &mut Moment<'_>, tram: &StreetTram) {
        if self.hold != Hold::Race {
            self.tram.board(&mut self.player, moment, tram, None);
        }
    }

    /// Поездка на трамвае из поиска. Трамвай перед этим зовут к [`super::TRAM_CALL`].
    pub fn ride_called_tram(&mut self, moment: &mut Moment<'_>, tram: &StreetTram) {
        if self.hold == Hold::Race {
            return;
        }
        self.cancel_jump();
        self.become_walker();
        self.place(moment, super::TRAM_CALL, 0.0, None);
        self.board_tram(moment, tram);
    }

    /// Кнопка действия.
    pub fn act(&mut self, moment: &mut Moment<'_>, action: Action) {
        match action {
            Action::Descend if self.player.mode == PlayerMode::Top => self.leave_colonnade(moment),
            Action::Descend => self.set_mode(moment, PlayerMode::Walk),
            Action::LeaveTram => self.tram.leave(&mut self.player, moment, false),
            Action::BoardTram(id) => {
                if let Some(tram) = moment.around.trams.iter().find(|tram| tram.id == id) {
                    self.board_tram(moment, tram);
                }
            }
            Action::Colonnade => self.climb_colonnade(moment, 322.0),
        }
    }

    /// Поезд до другой станции метро. Под землю игра не спускает: гул поезда и выход на улицу.
    pub fn ride_metro(&mut self, moment: &mut Moment<'_>, name: &str, at: [f64; 2]) {
        if self.hold == Hold::Race {
            return;
        }
        moment.events.extend([PlayerEvent::MapClosed, PlayerEvent::MetroTrain]);
        self.jump_to(Arrival::Station { name: name.to_owned(), at });
    }

    /// Выходит из машины, катера и трамвая перед полётом.
    fn leave_own_mode(&mut self, moment: &mut Moment<'_>) {
        self.cancel_jump();
        if !matches!(self.player.mode, PlayerMode::Walk | PlayerMode::Fly | PlayerMode::Plane | PlayerMode::Glide) {
            self.set_mode(moment, PlayerMode::Walk);
        }
        let player = &mut self.player;
        (player.rise, player.roll) = (0.0, 0.0);
        (player.is_in_air, player.is_swimming) = (false, false);
    }

    /// Сажает в чужое место, например в самолёт.
    pub fn start_ride(&mut self, moment: &mut Moment<'_>, spot: Option<&RideSpot>) {
        if self.hold == Hold::Race {
            return;
        }
        self.leave_own_mode(moment);
        self.glide.stop();
        if spot.is_some_and(|spot| is_far(&self.player, spot.place)) {
            moment.events.push(PlayerEvent::ViewCut(600.0));
        }
        self.ride = Ride::default();
        self.player.mode = PlayerMode::Plane;
        self.player.pitch = RIDE_LOOK;
        if let Some(spot) = spot {
            let dt = std::mem::replace(&mut moment.dt, 0.0);
            self.ride.step(&mut self.player, moment, spot);
            moment.dt = dt;
        }
    }

    /// Начинает полёт на параплане или падение к нему.
    pub fn start_glide(&mut self, moment: &mut Moment<'_>, start: FlightStart) {
        if self.hold == Hold::Race {
            return;
        }
        let ride_camera = (self.player.mode == PlayerMode::Plane).then_some(self.ride.camera);
        self.leave_own_mode(moment);
        self.glide.start(&mut self.player, start, ride_camera);
    }

    /// Раскрывает параплан в падении. Отвечает, получилось ли.
    pub fn open_glider(&mut self, moment: &mut Moment<'_>) -> bool {
        if !Glide::can_open(&self.player, moment.around) {
            return false;
        }
        let start = Glide::jump_start(&self.player);
        self.start_glide(moment, start);
        true
    }

    /// Складывает купол в полёте или раскрывает его снова.
    pub fn toggle_glider(&mut self) {
        self.glide.toggle();
    }

    /// Просит перенести, когда место построится.
    pub fn jump_to(&mut self, arrival: Arrival) {
        if self.hold == Hold::Free {
            self.jump = Some(PendingJump::new(arrival));
        }
    }

    /// Хватит малого круга плиток: первый вход в город с телефона.
    pub fn hurry_jump(&mut self) {
        if let Some(jump) = &mut self.jump {
            jump.is_quick = true;
        }
    }

    pub fn cancel_jump(&mut self) {
        self.jump = None;
    }

    /// Ждёт место и переносит. `now`: часы, мс. `true`: игрок только что оказался на новом месте.
    pub fn step_jump(&mut self, moment: &mut Moment<'_>, now: f64, place: &mut dyn JumpReadiness) -> bool {
        let Some(mut jump) = self.jump.take() else { return false };
        if !jump.step(moment, now, place) {
            self.jump = Some(jump);
            return false;
        }
        moment.events.push(PlayerEvent::ViewCut(900.0));
        self.arrive(moment, jump.arrival);
        if let Some(mode) = jump.mode_after.filter(|&mode| mode != self.player.mode) {
            self.set_mode(moment, mode);
        }
        true
    }

    /// Переносит сразу, не дожидаясь плиток.
    pub fn arrive(&mut self, moment: &mut Moment<'_>, arrival: Arrival) {
        match arrival {
            Arrival::Walk { at, yaw_degrees } => {
                self.become_walker();
                self.place(moment, at, yaw_degrees, None);
            }
            Arrival::Map { at, keeps_flying } => {
                if !keeps_flying {
                    self.become_walker();
                }
                self.place(moment, at, self.player.yaw * 180.0 / PI, None);
            }
            Arrival::Boat(spot) => self.board_boat(spot),
            Arrival::Colonnade { yaw_degrees } => {
                if matches!(self.player.mode, PlayerMode::Car | PlayerMode::Tram) {
                    self.set_mode(moment, PlayerMode::Walk);
                }
                colonnade::climb(&mut self.player, yaw_degrees);
                moment.events.push(PlayerEvent::SightLabels(true));
                moment.say("262 ступени позади. Внизу 43 метра");
            }
            Arrival::Station { name, at } => {
                self.become_walker();
                self.place(moment, at, self.player.yaw * 180.0 / PI, None);
                placement::look_at_open_side(&mut self.player, moment.around.ground);
                placement::step_away_from_walls(&mut self.player, moment.around.ground);
                moment.say(format!("Станция «{name}»"));
            }
            Arrival::Scene { at, yaw_degrees, pitch_degrees, roof } => self.arrive_at_scene(moment, at, [yaw_degrees, pitch_degrees], roof),
            Arrival::Building { at, facade, pitch } => {
                self.become_walker();
                self.place(moment, at, 0.0, None);
                let away = [facade[0] - self.player.x, facade[1] - self.player.y];
                self.player.yaw = atan2(away[0], away[1]);
                self.player.pitch = pitch.unwrap_or_else(|| clamp(0.3 - length2(away[0], away[1]) * 0.008, 0.06, 0.2));
            }
        }
    }

    fn arrive_at_scene(&mut self, moment: &mut Moment<'_>, at: [f64; 2], angles: [f64; 2], roof: Option<f64>) {
        let ground = moment.around.ground;
        self.become_walker();
        self.place(moment, at, angles[0], None);
        if !ground.is_inside_building(at[0], at[1]) && !ground.landmark_walls.contains(at[0], at[1]) {
            [self.player.x, self.player.y] = at;
        }
        if let Some(height) = roof {
            self.stand_on_roof(moment, [at[0], at[1], height]);
        }
        [self.player.yaw, self.player.pitch] = angles.map(radians);
    }
}
