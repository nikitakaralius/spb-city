use crate::wire::{Angle, choice, messages, record};

pub const VERSION: u16 = 28;

pub type PlayerId = u16;

choice!(Mode {
    Walk,
    Car,
    Boat,
    Tram,
    Fly,
    Sub,
    Plane,
    Glide,
    Fall,
    Jet
});

impl Mode {
    /// После прыжка: под куполом или пока без него.
    pub fn is_in_air(self) -> bool {
        matches!(self, Mode::Glide | Mode::Fall)
    }
}

// Ride: стоит на самокате. Остальное он может так же, как пеший.
choice!(Stance {
    Stand,
    Crouch,
    Slide,
    Ride
});
choice!(Game { City, Battle });
choice!(Phase {
    Gathering,
    Flight,
    Fight,
    Over
});
choice!(Weapon {
    Empty,
    Rifle,
    Pistol,
    Shotgun,
    Beretta,
    Mp9,
    Apc9,
    Scar,
    Aa12,
    Mrad,
    Barrett,
    Ak12,
    Akm,
    Vityaz,
    Pp2000,
    Saiga,
    Svch
});
choice!(Caliber {
    Own,
    Light,
    Heavy,
    Slug,
    Auto
});
choice!(Barrel { Usual, Short, Long });
choice!(Module {
    Dot,
    Holographic,
    Magnifier,
    Scope,
    Suppressor,
    Compensator,
    Vertical,
    Angled,
    Pointer,
    Standard,
    Long,
    Light,
    Compact,
    Marksman,
    Silent,
    Folding,
    Steady,
    Drum,
    Small,
    Heavy
});
choice!(Reason { Version, Full });
choice!(Daytime {
    Dawn,
    Day,
    Dusk,
    Autumn,
    White,
    Night,
    Winter,
    Frost
});
choice!(Weather {
    Clear,
    Cloud,
    Rain,
    Storm,
    Snow,
    Aurora
});

record!(Motion {
    at: f64,
    mode: Mode,
    stance: Stance,
    weapon: Weapon,
    x: f32,
    y: f32,
    height: f32,
    yaw: Angle,
    pitch: Angle,
    vx: f32,
    vy: f32,
    spin: f32,
});

record!(
    /// ticket: выдуманный браузером пропуск. С тем же пропуском после обрыва пускают на прежнее место в бою.
    Hello {
        version: u16,
        name: String,
        game: Game,
        ticket: String
    }
);
record!(Ping { stamp: f64 });
record!(
    /// officer: 0, если попали в самого игрока, иначе номер полицейского из погони за ним.
    Ray {
        x: f32,
        y: f32,
        height: f32,
        target: PlayerId,
        officer: u8
    }
);
record!(Shot {
    weapon: Weapon,
    caliber: Caliber,
    barrel: Barrel,
    quiet: bool,
    rays: Vec<Ray>
});
record!(
    /// Крюк зацепился за точку, пока held, иначе трос отпущен.
    Rope {
        held: bool,
        x: f32,
        y: f32,
        height: f32
    }
);
record!(Harm { left: u8 });
record!(Wanted { stars: u8 });
record!(
    /// Клетка города, в которой стоит ящик: в каждой не больше одного, место в ней браузеры находят одинаково.
    Take { column: u16, row: u16 }
);
record!(Officer {
    number: u8,
    health: u8,
    motion: Motion
});
record!(Force { officers: Vec<Officer> });
record!(Reply { number: u8, ray: Ray });
record!(
    /// Толчок чужой машине. car: чем ударили, officer: во что. 0 означает машину самого игрока, иначе номер полицейской.
    Ram {
        car: u8,
        target: PlayerId,
        officer: u8,
        x: f32,
        y: f32,
        spin: f32
    }
);
record!(Scene {
    daytime: Daytime,
    weather: Weather,
    flooded: bool,
    raised: bool
});
record!(Change {
    scene: Scene,
    salute: bool
});

record!(
    /// Можно начинать, не дожидаясь остальных.
    Ready { ready: bool }
);
record!(
    /// Закончить бой прямо сейчас и для всех. Просить может любой, даже выбывший.
    Finish {}
);
record!(
    /// Сесть в машину с этим номером.
    Board { number: u8 }
);
record!(
    /// Вышел из машины и оставил её здесь.
    Park {
        x: f32,
        y: f32,
        height: f32,
        yaw: Angle
    }
);
record!(
    /// Встать на самокат с этим номером. Сойти: Dismount с тем же Park, что у машины.
    Mount { number: u8 }
);
record!(Heal { amount: u8 });
record!(
    /// Что боец несёт: оружие, аптечки и модули к оружию.
    #[derive(Default)]
    Pack {
        weapons: Vec<Weapon>,
        kits: u8,
        modules: Vec<Module>
    }
);
record!(
    /// Взять из ящика или рюкзака с этим номером то, что перечислено в pack.
    /// left: какое своё оружие оставить взамен, Empty, если место под новое есть.
    Lift {
        number: u16,
        pack: Pack,
        left: Weapon
    }
);
record!(
    /// kills: сколько убил в этом бою.
    Person {
        id: PlayerId,
        name: String,
        bot: bool,
        kills: u8
    }
);
record!(City {
    by: PlayerId,
    scene: Scene,
    salute: f64
});
record!(
    /// Ящик открыл игрок by, новый появится во время until.
    Taken {
        column: u16,
        row: u16,
        by: PlayerId,
        until: f64
    }
);
record!(
    /// back: игрок вернулся на своё место, тогда среди people есть и он сам.
    Welcome {
        id: PlayerId,
        time: f64,
        tick: u16,
        back: bool,
        people: Vec<Person>,
        city: Vec<City>,
        crates: Vec<Taken>
    }
);
record!(Left { id: PlayerId });
record!(Neighbor {
    id: PlayerId,
    health: u8,
    stars: u8,
    motion: Motion
});
record!(Snapshot { time: f64, neighbors: Vec<Neighbor> });
record!(Dot {
    id: PlayerId,
    mode: Mode,
    x: f32,
    y: f32
});
record!(Overview { dots: Vec<Dot> });
record!(Pong { stamp: f64, time: f64 });
record!(Fired {
    id: PlayerId,
    weapon: Weapon,
    caliber: Caliber,
    quiet: bool,
    rays: Vec<Ray>
});
record!(Roped {
    id: PlayerId,
    rope: Rope
});
record!(Struck { by: PlayerId, left: u8 });
record!(Died {
    id: PlayerId,
    by: PlayerId,
    weapon: Weapon
});
record!(Patrol {
    id: PlayerId,
    officers: Vec<Officer>
});
record!(Replied {
    id: PlayerId,
    number: u8,
    ray: Ray
});
record!(Wounded {
    by: PlayerId,
    number: u8,
    damage: u8
});
record!(Rammed {
    by: PlayerId,
    car: u8,
    target: PlayerId,
    officer: u8,
    x: f32,
    y: f32,
    spin: f32
});
record!(Circle {
    x: f32,
    y: f32,
    radius: f32
});
record!(
    /// Круг ждёт до since, потом за время до until сжимается из from в to. harm: сколько здоровья в секунду теряют снаружи.
    Zone {
        stage: u8,
        from: Circle,
        to: Circle,
        since: f64,
        until: f64,
        harm: u8
    }
);
record!(
    /// Самолёт вылетает из x, y во время since и летит прямо со скоростью vx, vy метров в секунду до until.
    Flight {
        x: f32,
        y: f32,
        height: f32,
        vx: f32,
        vy: f32,
        since: f64,
        until: f64
    }
);
record!(
    /// Всё о бое сразу. camp: где ждут начала, until: когда кончится эта часть боя, waiting: сколько людей ещё не нажали «готов».
    Round {
        phase: Phase,
        until: f64,
        place: String,
        camp: Circle,
        flight: Flight,
        zone: Zone,
        fighters: u8,
        left: u8,
        waiting: u8
    }
);
record!(
    /// Боец выбыл на этом месте. Место 1 у победителя.
    Placed {
        id: PlayerId,
        place: u8,
        kills: u8
    }
);
record!(
    /// driver 0 означает, что машина свободна.
    Parked {
        number: u8,
        x: f32,
        y: f32,
        height: f32,
        yaw: Angle,
        driver: PlayerId
    }
);
record!(Cars { cars: Vec<Parked> });
record!(
    /// Самокат: где стоит, кто на нём и на сколько метров хватит заряда.
    Scooter {
        place: Parked,
        charge: f32
    }
);
record!(Scooters { scooters: Vec<Scooter> });
record!(
    /// Рюкзак погибшего и всё, что в нём.
    Bag {
        number: u16,
        pack: Pack,
        x: f32,
        y: f32,
        height: f32
    }
);
record!(
    /// Боец by забрал из ящика или рюкзака pack и оставил там left. Пустой pack видит только тот, кого опередили.
    Lifted {
        number: u16,
        by: PlayerId,
        pack: Pack,
        left: Weapon
    }
);
record!(Bags { bags: Vec<Bag> });
record!(
    /// Ящик боя в этой клетке и всё, что в нём. Номера у ящиков и рюкзаков общие.
    Stock {
        number: u16,
        cell: Take,
        pack: Pack
    }
);
record!(Crates { crates: Vec<Stock> });
record!(Healed { left: u8 });
record!(Refused { reason: Reason });

impl Rammed {
    pub fn from(by: PlayerId, ram: Ram) -> Self {
        let Ram {
            car,
            target,
            officer,
            x,
            y,
            spin,
        } = ram;
        Self {
            by,
            car,
            target,
            officer,
            x,
            y,
            spin,
        }
    }
}

// Negotiated via a crew1: ticket prefix. Legacy v24 peers never receive Seats.
record!(Seat {
    driver: PlayerId,
    seat: u8,
    model: u8
});
record!(Occupant {
    id: PlayerId,
    driver: PlayerId,
    seat: u8,
    model: u8
});
record!(Seats { rows: Vec<Occupant> });

messages!(ClientMessage {
    1 => Hello(Hello),
    2 => Move(Motion),
    3 => Ping(Ping),
    4 => Shoot(Shot),
    5 => Harm(Harm),
    6 => Change(Change),
    7 => Police(Force),
    8 => Reply(Reply),
    9 => Wanted(Wanted),
    10 => Ram(Ram),
    11 => Take(Take),
    12 => Ready(Ready),
    13 => Board(Board),
    14 => Park(Park),
    15 => Heal(Heal),
    16 => Lift(Lift),
    22 => Pack(Pack),
    24 => Mount(Mount),
    25 => Dismount(Park),
    26 => Finish(Finish),
    27 => Seat(Seat),
    28 => Rope(Rope),
});

messages!(ServerMessage {
    1 => Welcome(Welcome),
    2 => Joined(Person),
    3 => Left(Left),
    4 => Snapshot(Snapshot),
    5 => Overview(Overview),
    6 => Pong(Pong),
    7 => Refused(Refused),
    8 => Fired(Fired),
    9 => Struck(Struck),
    10 => Died(Died),
    11 => City(City),
    12 => Police(Patrol),
    13 => Replied(Replied),
    14 => Wounded(Wounded),
    15 => Rammed(Rammed),
    16 => Taken(Taken),
    17 => Round(Round),
    18 => Placed(Placed),
    19 => Cars(Cars),
    20 => Bags(Bags),
    22 => Healed(Healed),
    23 => Lifted(Lifted),
    24 => Scooters(Scooters),
    25 => Crates(Crates),
    26 => Seats(Seats),
    27 => Roped(Roped),
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_code_tail_and_cut_are_malformed() {
        let ping = ClientMessage::Ping(Ping { stamp: 5.0 }).encode();
        assert!(ClientMessage::decode(&ping).is_ok());
        assert!(ClientMessage::decode(&[ping.as_slice(), &[0]].concat()).is_err());
        assert!(ClientMessage::decode(&ping[..ping.len() - 1]).is_err());
        assert!(ClientMessage::decode(&[99]).is_err());
        assert!(ClientMessage::decode(&[]).is_err());
    }
}
