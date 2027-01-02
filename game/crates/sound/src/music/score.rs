use shared::js;

/// Последний удар и сколько секунд длится такт: обрывать можно только на его границе.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ending {
    pub piece: &'static str,
    pub bar: f64,
}

/// Одна музыка: куски играют подряд, последний переходит в первый.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub name: &'static str,
    pub pieces: &'static [&'static str],
    /// Через сколько секунд вступает следующий кусок; файл длиннее, в нём ещё хвост эха.
    pub step: f64,
    pub level: f64,
    /// За сколько секунд затихает, когда её сменили.
    pub fade: f64,
    /// Сыграть один раз.
    pub once: bool,
    pub ending: Option<Ending>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattlePhase {
    Gathering,
    Flight,
    Fight,
    Over,
}

/// Круг: который по счёту и когда сжимается, миллисекунды сервера.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub stage: i32,
    pub since: f64,
    pub until: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BattleFacts {
    pub phase: Option<BattlePhase>,
    pub zone: Option<Circle>,
    pub now: f64,
    /// Игрок выбыл или победил.
    pub out: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Choice {
    pub play: Option<Tune>,
    /// Сколько миллисекунд тишины впереди, когда не играет ничего.
    pub room: f64,
}

const BAR: f64 = (60.0 / 88.0) * 4.0;
const BARS_IN_PIECE: f64 = 4.0;
const WAIT: Tune = Tune { name: "wait", pieces: &["wait"], step: 41.048, level: 0.5, fade: 5.0, once: false, ending: None };
const FLIGHT: Tune = Tune { name: "flight", pieces: &["leap"], step: BAR * 28.0, level: 0.4, fade: 8.0, once: false, ending: None };

/// Чем дальше, тем злее.
const STORMS: [&[&str]; 4] =
    [&["storm-1", "storm-2"], &["storm-3", "storm-4"], &["storm-5", "storm-6"], &["storm-7", "storm-8", "storm-9"]];
/// Злость первой и второй половины каждого сжатия.
const STAGES: [[usize; 2]; 5] = [[0, 1], [1, 2], [1, 2], [2, 3], [3, 3]];
const ENDING: Ending = Ending { piece: "storm-end", bar: BAR };
/// С какой злости сжатие кончается ударом; тихое затихает само.
const LOUD: usize = 2;
const SILENCE: Choice = Choice { play: None, room: 0.0 };

fn anger_of(stage: i32) -> [usize; 2] {
    STAGES[stage.clamp(1, STAGES.len() as i32) as usize - 1]
}

fn create_storm(anger: usize) -> Tune {
    Tune {
        name: "storm",
        pieces: STORMS[anger],
        step: BAR * BARS_IN_PIECE,
        level: 0.4,
        fade: 7.0,
        once: false,
        ending: (anger >= LOUD).then_some(ENDING),
    }
}

fn choose_for_fight(Circle { stage, since, until }: Circle, now: f64) -> Choice {
    if now < since {
        return Choice { play: None, room: since - now };
    }
    let [first, second] = anger_of(stage);
    Choice { play: Some(create_storm(if now < (since + until) / 2.0 { first } else { second })), room: 0.0 }
}

/// Музыка боя: сбор, полёт и сжатие круга. Пока круг стоит, играть может случайная.
pub fn choose_for_battle(BattleFacts { phase, zone, now, out }: &BattleFacts) -> Choice {
    let tune = |play: Tune| Choice { play: Some(play), room: 0.0 };
    match (phase, zone) {
        (Some(BattlePhase::Gathering), _) => tune(WAIT),
        (Some(BattlePhase::Flight), Some(_)) if !out => tune(FLIGHT),
        (Some(BattlePhase::Fight), Some(zone)) if !out => choose_for_fight(*zone, *now),
        _ => SILENCE,
    }
}

/// Что понадобится скоро: сжатие должно начаться без ожидания загрузки.
pub fn pieces_ahead(facts: &BattleFacts) -> Vec<&'static str> {
    let (false, Some(zone), Some(BattlePhase::Flight | BattlePhase::Fight)) = (facts.out, facts.zone, facts.phase) else {
        return Vec::new();
    };
    let mut pieces: Vec<&str> = Vec::new();
    for piece in anger_of(zone.stage).into_iter().flat_map(|anger| STORMS[anger]) {
        if !pieces.contains(piece) {
            pieces.push(piece);
        }
    }
    pieces.push(ENDING.piece);
    pieces
}

/// Ближайшая граница такта после этого времени.
pub(super) fn next_bar(started: f64, now: f64, bar: f64) -> f64 {
    started + js::max(0.0, ((now - started) / bar).ceil()) * bar
}
