use shared::js;
use std::collections::VecDeque;

/// Дело, которое можно делать не каждый кадр.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chore {
    People,
    Cars,
    Scenes,
    LooseProps,
    Animals,
    Effects,
    /// поставить приехавшую плитку
    Tile,
}

const CHORES: usize = 7;

impl Chore {
    /// В каком из двух, трёх и четырёх кадров его черёд. У плитки своего кадра нет.
    const fn phases(self) -> [u32; 3] {
        match self {
            Self::People | Self::Effects | Self::Tile => [0, 0, 0],
            Self::Cars => [1, 1, 1],
            Self::Scenes => [1, 2, 2],
            Self::LooseProps => [1, 2, 3],
            Self::Animals => [0, 1, 3],
        }
    }
}

/// Что пейсеру надо знать об игре в этом кадре.
#[derive(Clone, Copy, Debug, Default)]
pub struct PacerState {
    /// город открыт, а уровень нулевой: можно прореживать
    pub is_adaptive: bool,
    /// игрок высоко: в кадре пол-города
    pub is_heavy_scene: bool,
    /// устройство слабое
    pub is_throttled: bool,
}

/// Раздаёт дела по кадрам, когда кадр не успевает.
#[derive(Clone, Debug)]
pub struct Pacer {
    pending: [f64; CHORES],
    is_stale: [bool; CHORES],
    jobs: VecDeque<Chore>,
    frame_time: f64,
    cpu_time: f64,
    divisor: u32,
    frame: u32,
    cooldown_until: f64,
    job: Option<Chore>,
    is_job_taken: bool,
    is_on: bool,
}

/// Самый короткий шаг: ноль значит «не сейчас».
const TINY_STEP: f64 = 0.000001;

impl Default for Pacer {
    fn default() -> Self {
        Self {
            pending: [0.; CHORES],
            is_stale: [false; CHORES],
            jobs: VecDeque::new(),
            frame_time: 1. / 60.,
            cpu_time: 5.,
            divisor: 1,
            frame: 0,
            cooldown_until: 0.,
            job: None,
            is_job_taken: false,
            is_on: false,
        }
    }
}

impl Pacer {
    pub fn is_on(&self) -> bool {
        self.is_on
    }

    /// Раз во сколько кадров делать тяжёлое.
    pub fn divisor(&self) -> u32 {
        self.divisor
    }

    /// Миллисекунд процессора на кадр, сглаженно.
    pub fn cpu_time(&self) -> f64 {
        self.cpu_time
    }

    /// Дело, которому отдан этот кадр.
    pub fn job_now(&self) -> Option<Chore> {
        self.job
    }

    pub fn is_job_taken(&self) -> bool {
        self.is_job_taken
    }

    /// Новый кадр. dt в секундах, now в миллисекундах.
    pub fn step(&mut self, dt: f64, now: f64, state: PacerState) {
        self.is_on = state.is_adaptive;
        if dt > 0. && dt < 0.2 {
            self.frame_time += (dt - self.frame_time) * 0.1;
        }
        self.divisor = if self.is_on { self.choose_divisor(state) } else { 1 };
        self.frame = (self.frame + 1) % self.divisor;
        self.is_job_taken = false;
        self.job = None;
        if now > self.cooldown_until {
            self.job = self.jobs.pop_front();
        }
    }

    fn choose_divisor(&self, state: PacerState) -> u32 {
        let is_divided = self.divisor > 1;
        let by_time = match self.frame_time {
            time if time < 0.0105 => 3,
            time if time < if is_divided { 0.0225 } else { 0.02 } => 2,
            _ => 1,
        };
        let load = self.cpu_time * if is_divided { 1.15 } else { 1. };
        let by_load = match load {
            load if load > 25. => 4,
            load if load > 16. => 3,
            load if load > 9. => 2,
            _ => 1,
        };
        // дольше четырёх не бывает: больше 25 мс работы перебивает быстрый экран
        let wanted = if by_load == 4 { 4 } else { by_time.max(by_load) }.max(if state.is_heavy_scene { 3 } else { 1 });
        let longest = js::max(1., js::round(0.13 / self.frame_time)) as u32;
        wanted.min(longest).max(if state.is_throttled { 2 } else { 1 }).max(if self.cpu_time > 25. { 2 } else { 1 })
    }

    /// Кадр закончен и занял столько миллисекунд.
    pub fn work(&mut self, work: f64, now: f64) {
        self.cpu_time += (js::min(work, 120.) - self.cpu_time) * 0.12;
        if self.is_job_taken {
            self.cooldown_until = now + js::min(250., work * 1.5);
        }
    }

    /// Сколько секунд делу шагнуть сейчас; 0: в другом кадре.
    pub fn go(&mut self, chore: Chore, dt: f64) -> f64 {
        self.advance(chore, dt, false)
    }

    /// Шаг в любом случае, вместе с накопленным временем.
    pub fn go_now(&mut self, chore: Chore, dt: f64) -> f64 {
        self.advance(chore, dt, true)
    }

    fn advance(&mut self, chore: Chore, dt: f64, is_forced: bool) -> f64 {
        let at = chore as usize;
        let pending = self.pending[at] + dt;
        if self.is_on && self.is_stale[at] && !is_forced {
            if self.job(chore) {
                self.is_stale[at] = false;
                self.pending[at] = 0.;
                return js::or(js::min(pending, 0.05), TINY_STEP);
            }
            self.pending[at] = pending;
            return 0.;
        }
        let is_due = match self.job {
            _ if is_forced => true,
            Some(job) if self.is_on => job == chore || pending > 0.4,
            _ => self.divisor == 1 || self.frame == chore.phases()[self.divisor as usize - 2] % self.divisor,
        };
        self.pending[at] = if is_due { 0. } else { pending };
        if is_due { js::or(js::min(pending, 0.15), TINY_STEP) } else { 0. }
    }

    /// Игрок на новом месте: всё делается заново и по очереди.
    pub fn refresh(&mut self) {
        self.is_stale = [true; CHORES];
        self.is_stale[Chore::Tile as usize] = false;
        self.pending[Chore::Scenes as usize] = 0.;
        self.cpu_time = js::max(self.cpu_time, 22.);
    }

    /// Сколько времени дело ещё не отработало.
    pub fn pending(&self, chore: Chore) -> f64 {
        js::min(self.pending[chore as usize], 0.2)
    }

    /// Можно ли сделать тяжёлое дело в этом кадре. Нет: оно встаёт в очередь.
    pub fn job(&mut self, chore: Chore) -> bool {
        if !self.is_on {
            return true;
        }
        if self.job == Some(chore) && !self.is_job_taken {
            self.is_job_taken = true;
            return true;
        }
        if !self.jobs.contains(&chore) {
            self.jobs.push_back(chore);
        }
        false
    }
}
