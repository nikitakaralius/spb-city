use play::battle::orders::{KeptPlace, Leap};
use play::battle::round::BattleRound;
use play::battle::story::{Gliding, Page, Screen, Setting, StatValue, Story, StoryKey};
use play::battle::{BattleTown, Order};
use play::net::peers::Mark;
use play::net::protocol::{ClientMessage, Died, Flight, Mode, Phase, PlayerId, Reason, Refused, Round, ServerMessage, Weapon, Zone};
use shared::js::hypot;
use shared::motion::PlayerMode;

use crate::support::{OWN, RIVAL, mark, placed, ring, round_at, welcome};
use crate::town::Town;

/// Игрок и его бой: просьбы к игре выполняет сразу.
struct Stand {
    story: Story,
    round: BattleRound,
    town: Town,
    marks: Vec<Mark>,
    mode: PlayerMode,
    can_open_glider: bool,
    is_ready: bool,
    is_touch: bool,
    knows_jump: bool,
    now: f64,
    log: Vec<Order>,
    page: Page,
}

impl Stand {
    fn new() -> Self {
        let mut stand = Self {
            story: Story::default(),
            round: BattleRound::default(),
            town: Town::default(),
            marks: vec![mark(RIVAL, 30.0, Mode::Walk)],
            mode: PlayerMode::Walk,
            can_open_glider: false,
            is_ready: true,
            is_touch: false,
            knows_jump: false,
            now: 0.0,
            log: Vec::new(),
            page: Page::default(),
        };
        stand.receive(&welcome(OWN, false));
        stand
    }

    fn with<Out>(&mut self, act: impl FnOnce(&mut Story, &Setting, &mut Vec<Order>) -> Out) -> Out {
        let town: &dyn BattleTown = &self.town;
        let setting = Setting {
            round: &self.round,
            town,
            marks: &self.marks,
            names: &|id: PlayerId| if id == RIVAL { "Боря" } else { "Ты" }.to_owned(),
            place: [0.0, 0.0],
            yaw: 0.0,
            mode: self.mode,
            glider: (self.mode == PlayerMode::Glide).then_some(Gliding { above: 300.0, is_open: false }),
            can_open_glider: self.can_open_glider,
            is_dead: false,
            is_out: false,
            cause: "",
            is_ready: self.is_ready,
            is_touch: self.is_touch,
            knows_jump: self.knows_jump,
            now: self.now,
            time: self.now,
        };
        let mut orders = Vec::new();
        let out = act(&mut self.story, &setting, &mut orders);
        for order in &orders {
            match order {
                Order::Ride => self.mode = PlayerMode::Plane,
                Order::Leap(_) => self.mode = PlayerMode::Glide,
                Order::LearnJump => self.knows_jump = true,
                _ => {}
            }
        }
        self.log.extend(orders);
        out
    }

    fn hear(&mut self, message: &ServerMessage) {
        self.round.receive(message);
        self.with(|story, setting, orders| story.receive(message, setting, orders));
    }

    fn frame(&mut self, ms: f64) {
        self.now += ms;
        self.page = self.with(|story, setting, orders| story.step(setting, orders));
    }

    fn receive(&mut self, message: &ServerMessage) {
        self.hear(message);
        self.frame(16.0);
    }

    fn enter_with(&mut self, round: Round) {
        self.receive(&ServerMessage::Round(round));
    }

    /// Полёт начинается сейчас и длится десять секунд.
    fn enter(&mut self, phase: Phase) {
        let round = round_at(phase);
        let flight = Flight { since: self.now, until: self.now + 10_000.0, ..round.flight.clone() };
        self.enter_with(Round { flight, ..round });
    }

    fn press(&mut self, key: StoryKey) -> bool {
        let is_used = self.with(|story, setting, orders| story.press(key, false, setting, orders));
        self.frame(16.0);
        is_used
    }

    fn fall(&mut self, by: PlayerId) {
        self.receive(&ServerMessage::Died(Died { id: OWN, by, weapon: Weapon::Rifle }));
        self.receive(&placed(OWN, 7, 2));
    }

    fn leaps(&self) -> Vec<Leap> {
        self.log.iter().filter_map(|order| if let Order::Leap(leap) = order { Some(*leap) } else { None }).collect()
    }

    fn count(&self, wanted: &Order) -> usize {
        self.log.iter().filter(|order| *order == wanted).count()
    }

    fn kept(&self) -> Vec<KeptPlace> {
        let kept = self.log.iter().rev().find_map(|order| if let Order::KeepPlaces(places) = order { Some(places.clone()) } else { None });
        kept.expect("места уже просили")
    }

    fn screen(&self) -> Option<Screen> {
        self.story.screen()
    }

    fn hints_jump(&self) -> bool {
        self.page.hint.as_ref().and_then(|hint| hint.key).is_some_and(|key| key.label == "прыгнуть")
    }
}

#[test]
fn fight_tab_was_hidden_all_flight_still_jumps_from_the_plane() {
    // Arrange
    let mut stand = Stand::new();
    let flight = Flight { since: stand.now - 20_000.0, until: stand.now - 10_000.0, ..round_at(Phase::Flight).flight };

    // Act
    for phase in [Phase::Flight, Phase::Fight] {
        stand.hear(&ServerMessage::Round(Round { flight: flight.clone(), ..round_at(phase) }));
    }

    // Assert
    assert_eq!(stand.leaps(), [Leap { x: 500.0, y: 0.0, height: 300.0, yaw: 0.0 }]);
}

#[test]
fn gathering_begins_brings_player_to_camp_with_fresh_weapon_and_health() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.enter(Phase::Gathering);

    // Assert
    let place = stand.log.iter().find_map(|order| if let Order::Gather { place, .. } = order { Some(*place) } else { None });
    let [x, y] = place.expect("позвали на сбор");
    assert!(hypot(&[x - 100.0, y - 200.0]) <= 20.0);
    assert_eq!((stand.count(&Order::Refresh), stand.screen()), (1, Some(Screen::Gathering)));
}

#[test]
fn enter_during_gathering_votes_and_takes_vote_back() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Gathering);

    // Act
    stand.press(StoryKey::Enter);
    stand.press(StoryKey::Enter);

    // Assert
    let vote = |order: &Order| if let Order::Send(ClientMessage::Ready(ready)) = order { Some(ready.ready) } else { None };
    assert_eq!(stand.log.iter().filter_map(vote).collect::<Vec<_>>(), [true, false]);
}

#[test]
fn space_in_plane_jumps_once_from_where_plane_is() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Flight);
    stand.frame(2000.0);

    // Act
    let taken = [StoryKey::Space, StoryKey::Space].map(|key| stand.press(key));

    // Assert
    let leaps = stand.leaps();
    assert_eq!((taken, leaps.len()), ([true, true], 1));
    assert!(leaps[0].x > 90.0 && leaps[0].x < 110.0);
    assert_eq!(leaps[0].height, 300.0);
}

#[test]
fn flight_ends_without_jump_player_jumps_by_itself() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Flight);

    // Act
    stand.frame(10_001.0);

    // Assert
    assert_eq!(stand.leaps().iter().map(|leap| leap.x).collect::<Vec<_>>(), [500.0]);
}

#[test]
fn fight_starts_while_player_in_plane_player_jumps() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Flight);

    // Act
    stand.enter(Phase::Fight);

    // Assert
    assert_eq!(stand.leaps().len(), 1);
}

#[test]
fn space_in_air_folds_and_opens_parachute_as_often_as_wanted() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Flight);

    // Act
    let taken = [StoryKey::Space; 3].map(|key| stand.press(key));

    // Assert
    assert_eq!((taken, stand.leaps().len(), stand.count(&Order::ToggleGlider)), ([true; 3], 1, 2));
}

#[test]
fn space_in_fight_opens_parachute_only_when_falling_and_lets_jump_through() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);
    stand.mode = PlayerMode::Roof;

    // Act
    let has_jumped = stand.press(StoryKey::Space);
    stand.can_open_glider = true;
    let has_opened = stand.press(StoryKey::Space);

    // Assert
    assert_eq!((has_jumped, has_opened, stand.count(&Order::OpenGlider)), (false, true, 1));
}

#[test]
fn placed_own_defeat_falls_then_shows_card_then_watches_killer() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);

    // Act
    stand.fall(RIVAL);
    let first = stand.screen();
    stand.frame(3100.0);
    let second = stand.screen();
    stand.press(StoryKey::Space);

    // Assert
    assert_eq!((first, second, stand.screen()), (Some(Screen::Fall), Some(Screen::Defeat), Some(Screen::Watch)));
    assert_eq!(stand.story.ride(&stand.town).map(|spot| spot.x), Some(30.0));
}

#[test]
fn card_killed_by_player_names_killer_and_weapon() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);

    // Act
    stand.fall(RIVAL);
    stand.frame(3100.0);

    // Assert
    let card = stand.page.card.expect("карточка видна");
    let rival = card.stats.iter().find_map(|stat| if let StatValue::Rival(killer) = &stat.value { Some(killer) } else { None });
    assert_eq!(rival.map(|killer| (killer.name.as_str(), killer.weapon)), Some(("Боря", Weapon::Rifle)));
}

#[test]
fn watch_nobody_is_seen_still_offers_to_play_again() {
    // Arrange
    let mut stand = Stand::new();
    stand.marks.clear();
    stand.enter(Phase::Fight);
    stand.fall(0);
    stand.frame(3100.0);

    // Act
    stand.press(StoryKey::Space);

    // Assert
    assert!(stand.page.watch.expect("наблюдение видно").buttons.iter().any(|button| button.is_main));
}

#[test]
fn over_own_victory_shows_victory_and_salute() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);
    stand.receive(&placed(OWN, 1, 4));

    // Act
    stand.enter(Phase::Over);

    // Assert
    assert_eq!((stand.screen(), stand.count(&Order::Salute(20.0))), (Some(Screen::Victory), 1));
}

#[test]
fn over_nobody_won_shows_card_with_kills_and_no_salute() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);
    stand.receive(&ServerMessage::Died(Died { id: RIVAL, by: OWN, weapon: Weapon::Rifle }));

    // Act
    stand.enter(Phase::Over);

    // Assert
    let card = stand.page.card.clone().expect("карточка видна");
    assert_eq!((stand.screen(), &card.stats[0].value), (Some(Screen::Over), &StatValue::Text("1".to_owned())));
    assert_eq!(stand.count(&Order::Salute(20.0)), 0);
}

#[test]
fn finish_is_offered_only_while_battle_goes() {
    for (phase, is_shown) in [(Phase::Gathering, false), (Phase::Flight, true), (Phase::Fight, true), (Phase::Over, false)] {
        // Arrange
        let mut stand = Stand::new();

        // Act
        stand.enter(phase);

        // Assert
        assert_eq!(stand.story.finish.is_shown, is_shown, "{phase:?}");
    }
}

#[test]
fn finish_must_be_held_to_ask_server_once() {
    for (held, expected) in [(300.0, 0), (900.0, 1)] {
        // Arrange
        let mut stand = Stand::new();
        stand.enter(Phase::Fight);

        // Act
        stand.story.finish.press(stand.now);
        stand.frame(held);
        stand.story.finish.release();
        stand.frame(2000.0);

        // Assert
        let asked = stand.log.iter().filter(|order| matches!(order, Order::Send(ClientMessage::Finish(_)))).count();
        assert_eq!(asked, expected, "{held}");
    }
}

#[test]
fn again_after_defeat_asks_for_new_battle_and_forgets_old_one() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);
    stand.fall(0);
    stand.frame(3100.0);

    // Act
    stand.press(StoryKey::Enter);
    stand.receive(&welcome(OWN, false));
    stand.enter(Phase::Gathering);

    // Assert
    assert_eq!((stand.count(&Order::Again), stand.screen(), stand.page.card.is_none()), (1, Some(Screen::Gathering), true));
}

#[test]
fn connection_lost_for_long_shows_card_until_it_returns() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);

    // Act
    stand.is_ready = false;
    stand.frame(16.0);
    let first = stand.screen();
    stand.frame(26_000.0);
    let second = stand.screen();
    stand.is_ready = true;
    stand.frame(16.0);

    // Assert
    assert_eq!((first, second, stand.screen()), (Some(Screen::Lost), Some(Screen::Offline), Some(Screen::Fight)));
}

#[test]
fn hint_in_plane_shown_only_until_first_jump() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.enter(Phase::Flight);
    let before = stand.hints_jump();
    stand.press(StoryKey::Space);
    stand.enter(Phase::Gathering);
    stand.enter(Phase::Flight);

    // Assert
    assert_eq!((before, stand.hints_jump()), (true, false));
}

#[test]
fn phone_shows_height_and_lit_button_without_words() {
    // Arrange
    let mut stand = Stand::new();
    stand.is_touch = true;

    // Act
    stand.enter(Phase::Flight);
    let in_plane = stand.page.hint.clone();
    stand.press(StoryKey::Space);
    let in_air = stand.page.hint.clone().expect("высота видна");
    (stand.mode, stand.can_open_glider) = (PlayerMode::Walk, true);
    stand.enter(Phase::Fight);
    let falling = (stand.page.hint.clone(), stand.page.can_glide);
    stand.can_open_glider = false;
    stand.frame(16.0);

    // Assert
    assert_eq!((in_plane, in_air.big.as_str(), in_air.key), (None, "300 м", None));
    assert_eq!((falling, stand.page.can_glide), ((None, true), false));
}

#[test]
fn welcome_back_to_same_battle_continues_fight_without_reset() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Flight);
    stand.press(StoryKey::Space);
    stand.mode = PlayerMode::Walk;
    stand.enter(Phase::Fight);

    // Act
    stand.receive(&welcome(OWN, true));
    stand.enter(Phase::Fight);

    // Assert
    assert_eq!((stand.screen(), stand.count(&Order::Refresh), stand.leaps().len()), (Some(Screen::Fight), 0, 1));
}

#[test]
fn refused_by_version_asks_to_wait_for_update() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.receive(&ServerMessage::Refused(Refused { reason: Reason::Version }));

    // Assert
    assert_eq!(stand.count(&Order::AwaitUpdate), 1);
}

#[test]
fn keys_enter_and_slash_never_reach_the_game() {
    // Arrange
    let mut stand = Stand::new();
    stand.enter(Phase::Fight);

    // Act
    let taken = [StoryKey::Enter, StoryKey::Slash, StoryKey::Left].map(|key| stand.press(key));

    // Assert
    assert_eq!(taken, [true, true, false]);
}

fn ahead(phase: Phase) -> Round {
    let calm = round_at(phase);
    Round {
        flight: Flight { x: -600.0, y: 10.0, height: 320.0, vx: 50.0, vy: 0.0, since: 1000.0, until: 25_000.0 },
        zone: Zone { stage: 0, from: ring(5.0, 6.0, 600.0), to: ring(5.0, 6.0, 600.0), since: 25_000.0, until: 25_000.0, harm: 0 },
        ..calm
    }
}

#[test]
fn keep_places_by_phase_prepares_field_and_both_ends_of_flight() {
    // Arrange
    let mut stand = Stand::new();
    let field = KeptPlace { x: 5.0, y: 6.0, height: 0.0 };
    let end = |x| KeptPlace { x, y: 10.0, height: 320.0 };

    // Act
    let kept = [Phase::Gathering, Phase::Fight, Phase::Over].map(|phase| {
        stand.enter_with(ahead(phase));
        stand.kept()
    });

    // Assert
    assert_eq!(kept, [vec![field, end(-600.0), end(600.0)], vec![field], vec![]]);
}
