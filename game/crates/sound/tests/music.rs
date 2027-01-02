#![cfg(not(target_arch = "wasm32"))]

mod stand;

use shared::random::Random;
use sound::graph::Gain;
use sound::graph::journal::Kind;
use sound::music::{
    BattleFacts, BattlePhase, Choice, Circle, Ending, LONGEST, MusicOut, Pauses, Player, Radio, Tune, choose_for_battle, pieces_ahead,
};
use stand::{Shelves, Stand, client};

const STEP: f64 = 8.0;
const TUNE: Tune = Tune {
    name: "storm",
    pieces: &["a", "b"],
    step: STEP,
    level: 0.5,
    fade: 3.0,
    once: false,
    ending: Some(Ending { piece: "end", bar: 2.0 }),
};
const PAUSES: Pauses = Pauses { first: (10_000.0, 10_000.0), pause: (60_000.0, 60_000.0) };
const FACTS: BattleFacts =
    BattleFacts { phase: Some(BattlePhase::Fight), zone: Some(Circle { stage: 1, since: 1000.0, until: 3000.0 }), now: 1500.0, out: false };

struct Hall {
    stand: Stand,
    output: Gain,
    player: Player,
}

impl Hall {
    fn new() -> Self {
        let stand = Stand::new(Shelves::default());
        Self { output: stand.context.gain(1.0), stand, player: Player::default() }
    }

    fn play(&mut self, from: f64, to: f64, tune: Option<Tune>, ahead: &[&'static str], is_done: bool) {
        let out = MusicOut { context: &self.stand.context, output: &self.output, files: &self.stand.files };
        for quarter in (from * 4.0) as u32..=(to * 4.0) as u32 {
            self.stand.go_to(f64::from(quarter) / 4.0);
            self.player.step(&out, tune, ahead, is_done);
        }
    }

    fn heard(&self) -> Vec<(String, f64)> {
        self.stand.played().iter().map(|clip| (clip.name.replace("music/", ""), clip.at())).collect()
    }

    /// Куда и когда ушла громкость первой музыки.
    fn fading(&self) -> (f64, f64) {
        let journal = self.stand.journal();
        let gain = journal.nodes.values().filter(|node| node.kind == Kind::Gain).nth(1).unwrap();
        (gain.params[0].goal(), gain.params[0].plans[0].at())
    }
}

#[test]
fn player_long_tune_joins_pieces_in_a_circle_without_gaps() {
    // Arrange
    let mut hall = Hall::new();

    // Act
    hall.play(0.0, 20.0, Some(TUNE), &[], false);

    // Assert
    let heard = hall.heard();
    let begin = heard[0].1;
    assert_eq!(heard, [("a".into(), begin), ("b".into(), begin + STEP), ("a".into(), begin + 2.0 * STEP)]);
}

#[test]
fn player_tune_gets_angrier_turns_at_the_end_of_the_piece() {
    // Arrange
    let mut hall = Hall::new();
    hall.play(0.0, 3.0, Some(TUNE), &[], false);

    // Act
    hall.play(3.25, 12.0, Some(Tune { pieces: &["c", "d"], ..TUNE }), &[], false);

    // Assert
    let heard = hall.heard();
    assert_eq!((heard[0].0.as_str(), &heard[1]), ("a", &("c".to_owned(), heard[0].1 + STEP)));
}

#[test]
fn player_circle_stopped_strikes_once_on_the_bar_and_cuts_the_rest() {
    // Arrange
    let mut hall = Hall::new();
    hall.play(0.0, 3.0, Some(TUNE), &["end"], false);

    // Act
    hall.play(3.25, 14.0, None, &["end"], true);

    // Assert
    let heard = hall.heard();
    let strike = heard[0].1 + 4.0;
    assert_eq!(heard[1..], [("end".to_owned(), strike)]);
    assert_eq!(hall.fading(), (0.0, strike));
}

#[test]
fn player_player_died_fades_without_strike() {
    // Arrange
    let mut hall = Hall::new();
    hall.play(0.0, 3.0, Some(TUNE), &["end"], false);

    // Act
    hall.play(3.25, 14.0, None, &[], false);

    // Assert
    assert_eq!(hall.heard().len(), 1);
    assert_eq!(hall.fading(), (0.0, 3.25));
}

#[test]
fn player_fade_outlasts_the_piece_next_piece_fills_it() {
    // Arrange
    let mut hall = Hall::new();
    hall.play(0.0, 7.0, Some(TUNE), &[], false);

    // Act
    hall.play(7.25, 14.0, None, &[], false);

    // Assert
    let heard = hall.heard();
    assert_eq!(heard[1..], [("b".to_owned(), heard[0].1 + STEP)]);
}

#[test]
fn player_once_tune_does_not_repeat() {
    // Arrange
    let mut hall = Hall::new();

    // Act
    hall.play(0.0, 30.0, Some(Tune { pieces: &["a"], once: true, ..TUNE }), &[], false);

    // Assert
    assert_eq!(hall.heard().len(), 1);
}

/// Слушает по секунде и отдаёт каждую перемену: секунду и мелодию.
fn listen(seconds: u32, random: &mut dyn Random, room: fn(u32) -> f64) -> Vec<(u32, Option<&'static str>)> {
    let mut radio = Radio::new(PAUSES);
    let mut changes = Vec::new();
    for second in 0..=seconds {
        let name = radio.step(f64::from(second) * 1000.0, room(second), random).map(|tune| tune.name);
        if name != changes.last().and_then(|&(_, name)| name) {
            changes.push((second, name));
        }
    }
    changes
}

#[test]
fn radio_calm_city_plays_short_tunes_with_long_pauses() {
    // Act
    let changes = listen(115, &mut || 0.0, |_| f64::INFINITY);

    // Assert
    assert_eq!(changes, [(10, Some("lull-1")), (52, None), (112, Some("lull-2"))]);
}

#[test]
fn radio_many_tunes_never_repeats_the_last_one() {
    // Arrange
    let mut seed = 7u64;
    let mut random = || {
        seed = seed * 16807 % 2_147_483_647;
        seed as f64 / 2_147_483_647.0
    };

    // Act
    let names: Vec<&str> = listen(6000, &mut random, |_| f64::INFINITY).into_iter().filter_map(|(_, name)| name).collect();

    // Assert
    let different: std::collections::HashSet<_> = names.iter().collect();
    assert!(different.len() == 5 && names.len() > 20, "{names:?}");
    assert!(names.windows(2).all(|pair| pair[0] != pair[1]), "{names:?}");
}

#[test]
fn radio_trouble_begins_stops_and_waits_for_full_pause() {
    // Act
    let changes = listen(90, &mut || 0.0, |second| if (15..20).contains(&second) { 0.0 } else { f64::INFINITY });

    // Assert
    assert_eq!(changes, [(10, Some("lull-1")), (15, None), (75, Some("lull-2"))]);
}

#[test]
fn radio_not_enough_room_stays_silent() {
    // Act
    let changes = listen(60, &mut || 0.0, |_| LONGEST - 1.0);

    // Assert
    assert_eq!(changes, []);
}

fn name_of(facts: BattleFacts) -> Option<&'static str> {
    choose_for_battle(&facts).play.map(|tune| tune.name)
}

const fn circle(stage: i32) -> Option<Circle> {
    Some(Circle { stage, since: 1000.0, until: 3000.0 })
}

#[test]
fn choose_every_phase_plays_its_own_tune() {
    // Act
    let phases = [Some(BattlePhase::Gathering), Some(BattlePhase::Flight), Some(BattlePhase::Fight), Some(BattlePhase::Over), None];
    let names = phases.map(|phase| name_of(BattleFacts { phase, ..FACTS }));

    // Assert
    assert_eq!(names, [Some("wait"), Some("flight"), Some("storm"), None, None]);
}

#[test]
fn choose_circle_stands_leaves_room_until_it_shrinks() {
    // Act
    let choice = choose_for_battle(&BattleFacts { now: 200.0, ..FACTS });

    // Assert
    assert_eq!(choice, Choice { play: None, room: 800.0 });
}

#[test]
fn choose_circle_after_circle_never_gets_calmer_and_ends_with_the_angriest() {
    // Act
    let ends = [1000.0, 2500.0].map(|now| {
        [1, 2, 3, 4, 5].map(|stage| {
            let tune = choose_for_battle(&BattleFacts { zone: circle(stage), now, ..FACTS }).play.unwrap();
            tune.pieces.last().unwrap().split('-').nth(1).unwrap().parse::<u32>().unwrap()
        })
    });

    // Assert
    assert_eq!((ends[0][0], ends[1][4]), (2, 9));
    assert!(ends.iter().all(|line| line.is_sorted()), "{ends:?}");
}

#[test]
fn choose_quiet_circle_fades_and_loud_one_ends_with_strike() {
    // Act
    let endings = [1, 5].map(|stage| choose_for_battle(&BattleFacts { zone: circle(stage), ..FACTS }).play.unwrap().ending);

    // Assert
    assert_eq!(endings.map(|ending| ending.map(|ending| ending.piece)), [None, Some("storm-end")]);
}

#[test]
fn choose_last_circle_closed_keeps_playing() {
    // Act
    let name = name_of(BattleFacts { zone: circle(5), now: 9000.0, ..FACTS });

    // Assert
    assert_eq!(name, Some("storm"));
}

#[test]
fn choose_player_is_out_is_silent_but_next_gathering_plays() {
    // Act
    let phases = [BattlePhase::Flight, BattlePhase::Fight, BattlePhase::Gathering];
    let names = phases.map(|phase| name_of(BattleFacts { phase: Some(phase), out: true, ..FACTS }));

    // Assert
    assert_eq!(names, [None, None, Some("wait")]);
}

#[test]
fn pieces_ahead_before_shrinking_hold_everything_it_will_need() {
    // Arrange
    let facts = BattleFacts { zone: circle(2), ..FACTS };

    // Act
    let ahead = pieces_ahead(&BattleFacts { now: 0.0, ..facts });

    // Assert
    for now in [1000.0, 2900.0] {
        let Tune { pieces, ending, .. } = choose_for_battle(&BattleFacts { now, ..facts }).play.unwrap();
        assert!(pieces.iter().copied().chain(ending.map(|ending| ending.piece)).all(|piece| ahead.contains(&piece)));
    }
}

#[test]
fn pieces_of_every_tune_have_files() {
    // Arrange
    let phases = [BattlePhase::Gathering, BattlePhase::Flight].map(|phase| BattleFacts { phase: Some(phase), ..FACTS });
    let fights = [1, 2, 3, 4, 5].map(|stage| BattleFacts { zone: circle(stage), ..FACTS });
    let facts: Vec<BattleFacts> = phases.into_iter().chain(fights).collect();

    // Act
    let mut pieces: Vec<&str> = facts.iter().flat_map(pieces_ahead).collect();
    pieces.extend(facts.iter().flat_map(|facts| choose_for_battle(facts).play.unwrap().pieces));

    // Assert
    assert!(pieces.len() > 20);
    for piece in pieces {
        assert!(client("sounds/music").join(format!("{piece}.m4a")).exists(), "{piece}");
    }
}
