//! Какой громкости и глухоты звуки машины: с улицы и из салона.

use shared::js;

/// Откуда слышно машину: громкость и глухота каждого звука.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub exhaust: f64,
    pub intake: f64,
    pub engine_tone: f64,
    pub tyres: f64,
    pub tyre_tone: f64,
    pub road: f64,
    pub road_tone: f64,
    pub cabin: f64,
    pub horn: f64,
}

pub const STREET: Seat = Seat {
    exhaust: 1.0,
    intake: 0.16,
    engine_tone: 3000.0,
    tyres: 1.0,
    tyre_tone: 12000.0,
    road: 0.45,
    road_tone: 3200.0,
    cabin: 0.12,
    horn: 0.5,
};
pub const CABIN: Seat = Seat {
    exhaust: 0.62,
    intake: 0.42,
    engine_tone: 1900.0,
    tyres: 0.75,
    tyre_tone: 4200.0,
    road: 0.4,
    road_tone: 1500.0,
    cabin: 0.5,
    horn: 0.3,
};

/// Как катится машина.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rolling {
    pub speed: f64,
    pub slide: f64,
    pub spin: f64,
    pub braking: bool,
    pub wet: f64,
}

const IGNITION_RPM: [(f64, f64); 9] = [
    (0.0, 1000.0),
    (0.35, 1700.0),
    (0.55, 2600.0),
    (0.75, 3500.0),
    (1.0, 3240.0),
    (1.35, 2700.0),
    (1.75, 2050.0),
    (2.4, 1300.0),
    (3.0, 900.0),
];
pub const STARTING_RPM: f64 = IGNITION_RPM[0].1;

fn lerp(from: f64, to: f64, part: f64) -> f64 {
    from + (to - from) * part
}

/// Обороты запуска через `age` секунд после поворота ключа.
pub fn ignition_rpm(age: f64) -> f64 {
    if age >= 3.0 {
        return 0.0;
    }
    let Some(next) = IGNITION_RPM.iter().position(|(edge, _)| *edge > age) else { return 0.0 };
    if next < 1 {
        return STARTING_RPM;
    }
    let ((x0, y0), (x1, y1)) = (IGNITION_RPM[next - 1], IGNITION_RPM[next]);
    lerp(y0, y1, (age - x0) / (x1 - x0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TyreMix {
    pub slide: f64,
    pub handbrake_slide: f64,
    pub burnout: f64,
    pub rate: f64,
}

pub fn mix_tyres(Rolling { speed, slide, spin, braking, wet }: Rolling, seat: &Seat) -> TyreMix {
    let clamp01 = |value: f64| js::clamp(value, 0.0, 1.0);
    let moving = clamp01(speed / 5.0);
    let dry = seat.tyres * (1.0 - wet * 0.65);
    let cry = clamp01((slide - 0.2) / 0.5) * moving * dry;
    let fast = clamp01((speed - 6.0) / 10.0);
    let launch = clamp01((spin - 0.2) / 0.6) * clamp01(1.15 - speed / 8.0);
    TyreMix {
        slide: cry * if braking { 1.25 * lerp(0.6, 1.0, fast) } else { 0.75 * fast },
        handbrake_slide: cry * if braking { 0.75 } else { 0.6 * (1.0 - fast) },
        burnout: dry * if braking { 0.3 * clamp01(spin) * moving } else { 0.22 * launch },
        rate: 0.88 + js::min(0.16, speed * 0.005),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadMix {
    pub level: f64,
    pub rate: f64,
    pub tone: f64,
}

pub fn mix_road(speed: f64, wet: f64, seat: &Seat) -> RoadMix {
    let roll = js::clamp(speed / 32.0, 0.0, 1.0);
    RoadMix {
        level: js::pow(roll, 1.2) * seat.road * (1.1 + wet * 0.5),
        rate: 0.7 + roll * 0.5,
        tone: seat.road_tone * (0.35 + roll + wet * 0.8),
    }
}
