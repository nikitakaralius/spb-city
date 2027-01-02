use crate::health::PlayerBody;
use crate::net::protocol::{ClientMessage, Park, Parked};
use crate::net::wire::Angle;
use crate::weapon::crates::{Cell, Stock};
use crate::weapon::names::WeaponName;
use crate::weapon::pack::Pack;

/// Откуда прыгнуть из самолёта.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leap {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

/// Место, вокруг которого город грузится заранее.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptPlace {
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

/// О чём бой просит игру.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Send(ClientMessage),
    Say(&'static str),
    /// Здоровье полное, оружие как в начале боя.
    Refresh,
    /// Поставить на ноги здесь, взгляд в градусах, как в адресе. Место сначала грузится: ставить, только если сбор ещё идёт.
    Gather {
        place: [f64; 2],
        yaw: f64,
    },
    /// Игрок едет в чужом месте, каждый кадр спрашивать `Story::ride`.
    Ride,
    /// Прыгнуть с закрытым парашютом. Пробел при этом отпустить.
    Leap(Leap),
    ToggleGlider,
    OpenGlider,
    KeepPlaces(Vec<KeptPlace>),
    /// Салют на столько секунд.
    Salute(f64),
    /// Снова подключиться к серверу, чтобы попасть в новый бой.
    Again,
    LockCursor,
    /// Закрыть меню и карту, отпустить курсор.
    FreeCursor,
    /// Позвать друзей: показать или скопировать ссылку `passage::invite_link`.
    Invite,
    /// В город.
    CrossOver,
    /// Вышла новая версия: ждать её и обновиться.
    AwaitUpdate,
    Reload,
    LearnJump,
    LearnScooter,
    FillCrates(Vec<(Cell, Stock)>),
    /// Из ящика или рюкзака забрали `pack`, см. `Gun::lift_things`.
    Lifted {
        number: u32,
        pack: Pack,
        is_own: bool,
        left: Option<WeaponName>,
    },
}

/// Где стоит машина или самокат.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

impl From<&Spot> for Park {
    fn from(&Spot { x, y, height, yaw }: &Spot) -> Self {
        Self { x: x as f32, y: y as f32, height: height as f32, yaw: Angle(yaw) }
    }
}

impl From<&Parked> for Spot {
    fn from(parked: &Parked) -> Self {
        Self { x: parked.x.into(), y: parked.y.into(), height: parked.height.into(), yaw: parked.yaw.0 }
    }
}

pub(super) fn distance([x, y]: [f64; 2], player: &PlayerBody) -> f64 {
    shared::js::hypot(&[x - player.x, y - player.y])
}
