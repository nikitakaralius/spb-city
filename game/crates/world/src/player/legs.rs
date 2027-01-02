use super::{Input, Player};

/// Как ходьба двигает бегущего.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Running {
    pub velocity: [f64; 2],
    /// Вбок, от -1 до 1.
    pub side: f64,
    /// Вперёд, от -1 до 1.
    pub forward: f64,
    pub is_in_air: bool,
    pub is_on_ice: bool,
}

/// Чем игра вмешивается в движение: силы, присед, подкат, крюк, самокат, оружие, самолёт.
/// Ответы по умолчанию у того, у кого ничего этого нет.
pub trait Legs {
    /// Доля обычной скорости с этим оружием.
    fn walk_speed(&mut self) -> f64 {
        1.0
    }

    /// Бежит ли тот, кто об этом просит.
    fn runs(&mut self, _player: &mut Player, is_wanted: bool, _forward: f64) -> bool {
        is_wanted
    }

    /// Во сколько раз рывок быстрее бега.
    fn boost(&mut self) -> f64 {
        1.0
    }

    /// Доля обычной скорости шага: пригнувшись медленнее.
    fn pace(&self) -> f64 {
        1.0
    }

    /// На сколько метров глаза ниже, чем у стоящего.
    fn lowered(&self) -> f64 {
        0.0
    }

    /// Частота шага на такой скорости.
    fn cadence(&self, speed: f64) -> f64;

    /// Скорость, если игрока несёт подкат, самокат или крюк.
    fn carry(&mut self, _dt: f64, _player: &mut Player, _running: Running) -> Option<[f64; 2]> {
        None
    }

    /// То же на крыше, где своей скорости у игрока нет.
    fn roof_carry(&mut self, _dt: f64, _player: &mut Player, _forward: f64, _side: f64) -> Option<[f64; 2]> {
        None
    }

    /// Прыжок. `false`: прыгнуть сейчас нельзя.
    fn jump(&mut self, _player: &mut Player) -> bool {
        true
    }

    /// Удар о землю. `velocity` пустая под куполом. `true`: ушёл в подкат.
    fn land(&mut self, _player: &mut Player, _speed: f64, _velocity: Option<[f64; 2]>) -> bool {
        false
    }

    /// Ведёт полёт сам, как истребитель.
    fn fly(&mut self, _dt: f64, _player: &mut Player, _input: Input) -> bool {
        false
    }
}
