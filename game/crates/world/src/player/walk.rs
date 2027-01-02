use render::particles::Puff;
use shared::js::{exp, max, min, or};
use shared::math::{Vec3, length2, lerp};

use super::around::TramContact;
use super::barriers::{push_out_of_hulls, resolve_parapets};
use super::camera::{Bounce, Sway};
use super::climb::{Climb, find_climb_spot, find_stairs};
use super::{EYES, GRAVITY, Moment, Player, PlayerEvent, Running, along_look, drift, kept_after_landing, run};

const WALK_SPEED: f64 = 4.2;
const RUN_SPEED: f64 = 11.0;
const JUMP_SPEED: f64 = 6.6;
/// Нажатие чуть раньше приземления не пропадает.
const JUMP_PATIENCE: f64 = 0.16;
/// Дальше этого за кадр не уходят: игрока перенесли.
const TELEPORT: f64 = 1.5;
const SUBSTEP: f64 = 0.25;
const BODY: f64 = 0.38;
const AT_HULLS: f64 = 0.4;
const AT_PARAPETS: f64 = 0.32;
/// Под водой на дне: там, где ничего не держит.
const BOTTOM: f64 = -30.0;
const WET: [f64; 3] = [0.8, 0.85, 0.9];

/// Движение тела между кадрами: общее у ходьбы, плавания и подъёма.
#[derive(Clone, Debug, Default)]
pub struct Walking {
    pub velocity: [f64; 2],
    pub(super) bounce: Bounce,
    sway: Sway,
    /// Где закончился прошлый кадр: большой скачок значит перенос игрока.
    pub(super) last: Option<[f64; 2]>,
    pub(super) climb: Option<Climb>,
    pub(super) jump_buffer: f64,
    has_shown_climb_hint: bool,
    /// Сколько секунд ещё капает с одежды.
    pub(super) drip_timer: f64,
    pub(super) last_stroke: Option<i64>,
    is_vaulting: bool,
    is_on_parapet: bool,
}

/// Чем кончился сдвиг за кадр.
enum Moved {
    Walked {
        /// Место на краю набережной, куда со льда не шагнуть.
        edge: Option<[f64; 2]>,
    },
    /// Вошёл в дверь трамвая.
    Boarded { id: u32, seat: [f64; 2] },
}

/// Дверь трамвая, в которую вошёл игрок: номер трамвая и место в салоне.
pub(super) type Boarding = (u32, [f64; 2]);

impl Walking {
    /// Поднимается ли сейчас на берег.
    pub fn is_climbing(&self) -> bool {
        self.climb.is_some()
    }

    fn forget_motion_after_teleport(&mut self, player: &mut Player, moment: &Moment<'_>) {
        if self.last.is_some_and(|[x, y]| (player.x - x).abs() + (player.y - y).abs() <= TELEPORT) {
            return;
        }
        self.velocity = [0.0; 2];
        self.climb = None;
        self.bounce = Bounce::default();
        player.is_swimming &= moment.around.ground.is_water(player.x, player.y);
    }

    fn read_jump(&mut self, player: &mut Player, moment: &Moment<'_>) {
        self.jump_buffer -= moment.dt;
        if (moment.input.is_up && !player.was_jump_held) || player.wants_jump {
            self.jump_buffer = JUMP_PATIENCE;
            player.wants_jump = false;
        }
        player.was_jump_held = moment.input.is_up;
    }

    fn accelerate(&mut self, player: &mut Player, moment: &mut Moment<'_>) {
        let (dt, is_on_ice) = (moment.dt, player.is_on_ice);
        let (forward, side) = (moment.input.forward, moment.input.side);
        player.drag = max(0.0, player.drag - dt * 1.6);
        let running = Running { velocity: self.velocity, side, forward, is_in_air: player.is_in_air, is_on_ice };
        if let Some(carried) = moment.legs.carry(dt, player, running) {
            self.velocity = carried;
            return;
        }
        let pace = if moment.input.is_fast { RUN_SPEED * moment.legs.boost() } else { WALK_SPEED * moment.legs.pace() };
        let speed = pace * (1.0 - 0.55 * player.drag) / max(1.0, length2(forward, side));
        let wanted = along_look(player.yaw, forward, side).map(|part| part * speed);
        if is_on_ice {
            let grip = if forward != 0.0 || side != 0.0 { 1.05 } else { 0.42 };
            let blend = 1.0 - exp(-dt * grip);
            self.velocity = [0, 1].map(|axis| self.velocity[axis] + (wanted[axis] - self.velocity[axis]) * blend);
            return;
        }
        let change = if player.is_in_air && !self.is_vaulting { drift } else { run };
        self.velocity = change(self.velocity, wanted, dt);
    }

    /// Сдвигает игрока мелкими шагами.
    fn travel(&mut self, player: &mut Player, moment: &Moment<'_>) -> Moved {
        let around = moment.around;
        let [move_x, move_y] = self.velocity.map(|part| part * moment.dt);
        let steps = max(1.0, (length2(move_x, move_y) / SUBSTEP).ceil());
        let feet = player.feet();
        self.is_vaulting &= player.is_in_air;
        for _ in 0..steps as usize {
            let from = [player.x, player.y];
            let to = around.streets.push_from_cars(from, [player.x + move_x / steps, player.y + move_y / steps], feet);
            let [x, y] = match around.push_from_trams(to, player.eye_height) {
                TramContact::To(at) => around.streets.push_from_scenes(at),
                TramContact::Boarded { id, seat } => return Moved::Boarded { id, seat },
            };
            let over = if player.is_in_air { feet } else { f64::NEG_INFINITY };
            let pushed = around.ground.push_out_of_walls(x, y, BODY, player.ground, over);
            self.is_vaulting |= pushed.is_at_low_fence && player.is_in_air && player.rise > 0.0;
            let mut at = around.streets.push_from_props([pushed.x, pushed.y], feet);
            if feet < 0.2 && player.ground < 0.0 {
                at = push_out_of_hulls(&around.hulls_near(from), at, AT_HULLS);
            }
            let parapets = around.tile_at(at[0], at[1]).map_or(&[][..], |tile| &tile.parapets);
            let parapet = resolve_parapets(parapets, at, AT_PARAPETS, feet);
            let Some(([x, y], ground)) = self.footing(player, moment, parapet.at, parapet.top, feet) else { break };
            if player.ground < 0.0 && ground > player.ground + 1.0 && feet < ground - 0.6 {
                return Moved::Walked { edge: Some([x, y]) };
            }
            (player.x, player.y, player.ground) = (x, y, ground);
            self.is_on_parapet = parapet.top == Some(ground);
        }
        Moved::Walked { edge: None }
    }

    /// На чём стоит тот, кто шагнул сюда, и куда он шагнул на самом деле. Пусто: шагнуть некуда.
    fn footing(&self, player: &Player, moment: &Moment<'_>, [x, y]: [f64; 2], parapet: Option<f64>, feet: f64) -> Option<([f64; 2], f64)> {
        let around = moment.around;
        let height = |x: f64, y: f64| around.ground.height(x, y, feet);
        if let Some(ground) = height(x, y) {
            return Some(([x, y], parapet.map_or(ground, |top| max(top, ground))));
        }
        if let Some(top) = parapet {
            return Some(([x, y], top));
        }
        if player.is_in_air || self.is_on_parapet || player.ground < 0.0 {
            let ground = if around.is_on_ice(x, y) { around.water_level + 0.05 } else { BOTTOM };
            return Some(([x, y], ground));
        }
        let along_x = || height(x, player.y).map(|ground| ([x, player.y], ground));
        let along_y = || height(player.x, y).map(|ground| ([player.x, y], ground));
        along_x().or_else(along_y)
    }

    fn slide_along_obstacle(&mut self, player: &mut Player, moment: &mut Moment<'_>, before: [f64; 2]) {
        let dt = moment.dt;
        if dt <= 0.0 {
            return;
        }
        let real = [(player.x - before[0]) / dt, (player.y - before[1]) / dt];
        let real_speed = length2(real[0], real[1]);
        let speed = length2(self.velocity[0], self.velocity[1]);
        if real_speed >= speed - 0.15 {
            return;
        }
        if player.is_on_ice && speed > 2.4 && real_speed < speed * 0.4 {
            self.velocity = [0, 1].map(|axis| real[axis] - (self.velocity[axis] - real[axis]) * 0.35);
            self.bounce.land(player, moment, speed * 0.7);
        } else {
            let blend = 1.0 - exp(-dt * if player.is_on_ice { 30.0 } else { 24.0 });
            self.velocity = [0, 1].map(|axis| self.velocity[axis] + (real[axis] - self.velocity[axis]) * blend);
        }
    }

    /// Со льда на набережную. `true`: начал подниматься.
    fn climb_from_ice(&mut self, player: &mut Player, moment: &mut Moment<'_>, is_at_edge: bool) -> bool {
        let (around, at) = (moment.around, [player.x, player.y]);
        let is_moving = moment.input.forward != 0.0 || moment.input.side != 0.0;
        if let Some(stairs) = find_stairs(around, at, 5.2).filter(|_| is_moving) {
            self.start_climb(player, around, stairs.landing, 1.0, None);
            return true;
        }
        let has_jumped = self.jump_buffer > 0.0;
        if let Some(spot) = (has_jumped && (is_at_edge || !player.is_in_air)).then(|| find_climb_spot(around, at)).flatten() {
            self.jump_buffer = 0.0;
            self.start_climb(player, around, spot, 1.0, None);
            return true;
        }
        if is_at_edge && !self.has_shown_climb_hint {
            self.has_shown_climb_hint = true;
            moment.events.push(PlayerEvent::JumpHint(" — забраться на набережную"));
        }
        false
    }

    fn jump_if_asked(&mut self, player: &mut Player, moment: &mut Moment<'_>) {
        if self.jump_buffer <= 0.0 || player.is_in_air {
            return;
        }
        self.jump_buffer = 0.0;
        if !moment.legs.jump(player) {
            return;
        }
        player.rise = JUMP_SPEED;
        player.is_in_air = true;
        player.eye_height = max(player.eye_height, player.ground + EYES);
        self.bounce.speed += 0.5;
    }

    fn hit_ground(&mut self, player: &mut Player, moment: &mut Moment<'_>) {
        let speed = -player.rise;
        let is_sliding = moment.legs.land(player, speed, Some(self.velocity));
        self.bounce.land(player, moment, if is_sliding { 3.0 } else { speed });
        let kept = if is_sliding { 1.0 } else { kept_after_landing(speed) };
        self.velocity = self.velocity.map(|part| part * kept);
        player.eye_height = player.ground + EYES;
        player.rise = 0.0;
        player.is_in_air = false;
    }

    /// `true`: игрок упал в воду.
    fn fall_or_stand(&mut self, player: &mut Player, moment: &mut Moment<'_>) -> bool {
        let (dt, around) = (moment.dt, moment.around);
        let standing = player.ground + EYES;
        if !player.is_in_air && player.eye_height <= standing + 0.36 {
            player.eye_height = max(lerp(player.eye_height, standing, min(1.0, dt * 16.0)), standing - 0.6);
            player.rise = 0.0;
            return false;
        }
        player.is_in_air = true;
        player.rise -= GRAVITY * dt;
        player.eye_height += player.rise * dt;
        if player.eye_height <= standing && player.rise <= 0.0 {
            self.hit_ground(player, moment);
            return false;
        }
        let (x, y) = (player.x, player.y);
        let is_in_water = !around.is_on_ice(x, y)
            && around.ground.is_water(x, y)
            && player.feet() < around.wave(x, y)
            && player.ground < around.water_level;
        if is_in_water {
            self.fall_into_water(player, moment);
        }
        is_in_water
    }

    fn drip(&mut self, player: &Player, moment: &mut Moment<'_>) {
        if self.drip_timer <= 0.0 {
            return;
        }
        self.drip_timer -= moment.dt;
        if self.drip_timer != 0.0 && moment.random.unit() < moment.dt * 22.0 {
            let height = player.camera_height - 0.5 - moment.random.unit();
            moment.events.push(PlayerEvent::Puff(Puff {
                count: 1,
                place: Vec3::new(player.x, height, -player.y),
                velocity: Vec3::new(0.0, 0.0, 0.0),
                spread: 0.3,
                size: 0.018,
                life: 0.6,
                gravity: 9.8,
                color: WET,
                alpha: 0.6,
            }));
        }
    }

    /// Кадр пешком: разгон, препятствия, лёд, прыжок, падение, плавание. Отвечает, в какой трамвай вошёл.
    pub(super) fn step(&mut self, player: &mut Player, moment: &mut Moment<'_>) -> Option<Boarding> {
        let (dt, around, input) = (moment.dt, moment.around, moment.input);
        self.forget_motion_after_teleport(player, moment);
        if let Some(climb) = self.climb {
            self.step_climb(player, climb, dt);
            return None;
        }
        player.is_on_ice = around.is_frozen() && !player.is_in_air && player.ground < around.water_level + 0.4;
        self.read_jump(player, moment);
        if player.is_swimming {
            let length = max(1.0, length2(input.forward, input.side));
            let direction = along_look(player.yaw, input.forward, input.side).map(|part| part / length);
            self.swim(player, moment, direction);
            return None;
        }
        self.accelerate(player, moment);
        let before = [player.x, player.y];
        let edge = match self.travel(player, moment) {
            Moved::Walked { edge } => edge,
            Moved::Boarded { id, seat } => return Some((id, seat)),
        };
        self.slide_along_obstacle(player, moment, before);
        if player.is_on_ice && self.climb_from_ice(player, moment, edge.is_some()) {
            return None;
        }
        self.jump_if_asked(player, moment);
        if self.fall_or_stand(player, moment) {
            return None;
        }
        let moved = length2(player.x - before[0], player.y - before[1]) / or(dt, 1.0);
        if !player.is_in_air {
            let is_idle = input.forward == 0.0 && input.side == 0.0;
            let most = if !player.is_on_ice {
                20.0
            } else if is_idle {
                0.0
            } else {
                2.2
            };
            player.bob_phase += moment.legs.cadence(min(moved, most)) * dt;
        }
        player.velocity = self.velocity;
        let sway = self.sway.step(player, &mut self.bounce, self.velocity, dt, moved);
        player.camera_height = player.eye_height - moment.legs.lowered() + sway;
        self.drip(player, moment);
        self.last = Some([player.x, player.y]);
        None
    }
}
