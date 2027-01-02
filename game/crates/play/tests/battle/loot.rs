use play::battle::loot::{Loot, Looting, lift, surface_below};
use play::battle::{BattleTown, Order};
use play::health::{Health, PlayerBody};
use play::net::protocol::{Bag, Bags, ClientMessage, Healed, Lifted, Module, Pack as NetPack, Phase, Round, ServerMessage, Weapon};
use play::weapon::gun::Gun;
use play::weapon::names::WeaponName;
use play::weapon::pack::Pack;
use shared::motion::PlayerMode;

use crate::support::{OWN, round_at, welcome};
use crate::town::Town;

fn pack() -> NetPack {
    NetPack { weapons: vec![Weapon::Rifle], kits: 1, modules: vec![Module::Dot] }
}

fn bag(number: u16, height: f32) -> Bag {
    Bag { number, pack: pack(), x: 0.0, y: 5.0, height }
}

struct Stand {
    loot: Loot,
    gun: Gun,
    health: Health,
    player: PlayerBody,
    phase: Option<Phase>,
    orders: Vec<Order>,
}

impl Stand {
    fn new(life: f64, kits: u32, phase: Option<Phase>) -> Self {
        let (mut gun, mut health) = (Gun::start(true, 0.0), Health::new(true));
        (0..kits).for_each(|_| gun.kits.add());
        health.life.value = life;
        Loot::apply_phase(&mut gun, &mut health, phase);
        Self { loot: Loot::default(), gun, health, player: PlayerBody::default(), phase, orders: Vec::new() }
    }

    fn wounded() -> Self {
        Self::new(40.0, 1, Some(Phase::Fight))
    }

    fn with<Out>(&mut self, act: impl FnOnce(&mut Loot, &mut Looting, &mut Vec<Order>) -> Out) -> Out {
        let Self { loot, gun, health, player, phase, orders } = self;
        act(loot, &mut Looting { gun, health, player, phase: *phase, is_ready: true }, orders)
    }

    fn press(&mut self) {
        self.with(|loot, looting, _| loot.press_heal(looting));
    }

    fn receive(&mut self, message: &ServerMessage) {
        self.with(|loot, looting, orders| loot.receive(message, Some(OWN), looting, orders));
    }

    fn advance(&mut self, seconds: f64) {
        let town: &dyn BattleTown = &Town::default();
        for _ in 0..(seconds * 10.0).round() as u32 {
            self.with(|loot, looting, orders| loot.step(looting, town, 0.1, orders));
        }
    }

    fn is_healing(&mut self) -> bool {
        self.with(|loot, looting, _| loot.view(looting).progress.is_some())
    }

    fn heals(&self) -> Vec<u8> {
        self.orders
            .iter()
            .filter_map(|order| if let Order::Send(ClientMessage::Heal(heal)) = order { Some(heal.amount) } else { None })
            .collect()
    }

    fn packs(&self) -> Vec<&NetPack> {
        self.orders.iter().filter_map(|order| if let Order::Send(ClientMessage::Pack(pack)) = order { Some(pack) } else { None }).collect()
    }
}

#[test]
fn key_wounded_with_medkit_heals_in_three_seconds() {
    // Arrange
    let mut stand = Stand::wounded();

    // Act
    stand.press();
    stand.advance(2.8);
    let early = stand.heals().len();
    stand.advance(0.4);
    stand.receive(&ServerMessage::Healed(Healed { left: 90 }));

    // Assert
    assert_eq!((early, stand.heals()), (0, vec![50]));
    assert_eq!((stand.gun.kits.count(), stand.health.life.value, stand.is_healing()), (0, 90.0, false));
}

#[test]
fn key_without_need_or_ability_does_not_start() {
    let fight = Some(Phase::Fight);
    for (life, kits, phase, mode) in [
        (100.0, 1, fight, PlayerMode::Walk),
        (40.0, 0, fight, PlayerMode::Walk),
        (0.0, 1, fight, PlayerMode::Walk),
        (40.0, 1, Some(Phase::Gathering), PlayerMode::Walk),
        (40.0, 1, fight, PlayerMode::Car),
    ] {
        // Arrange
        let mut stand = Stand::new(life, kits, phase);
        stand.player.mode = mode;

        // Act
        stand.press();
        stand.advance(4.0);

        // Assert
        assert_eq!((stand.heals().len(), stand.gun.kits.count()), (0, kits), "{life} {kits} {phase:?} {mode:?}");
    }
}

#[test]
fn step_interrupted_healing_stops_and_keeps_medkit() {
    let interrupts: [fn(&mut Stand); 3] =
        [|stand| stand.player.mode = PlayerMode::Car, Stand::press, |stand| stand.health.life.value = 0.0];
    for interrupt in interrupts {
        // Arrange
        let mut stand = Stand::wounded();
        stand.press();
        stand.advance(2.0);

        // Act
        interrupt(&mut stand);
        stand.advance(3.0);

        // Assert
        assert_eq!((stand.heals().len(), stand.gun.kits.count(), stand.is_healing()), (0, 1, false));
    }
}

#[test]
fn healing_shot_stops_it() {
    // Arrange
    let mut healing = play::battle::loot::Healing::default();
    healing.start(4);

    // Act
    let is_done = [healing.step(1.0, true, 4), healing.step(5.0, true, 5)];

    // Assert
    assert_eq!((is_done, healing.is_active()), ([false, false], false));
}

#[test]
fn step_wounded_while_healing_goes_on() {
    // Arrange
    let mut stand = Stand::wounded();
    stand.press();
    stand.advance(2.0);

    // Act
    stand.health.life.value = 20.0;
    stand.advance(1.2);

    // Assert
    assert_eq!(stand.heals(), [50]);
}

#[test]
fn offer_only_to_wounded_with_medkit_who_is_not_healing() {
    for (life, kits, is_healing, is_offered) in
        [(40.0, 1, false, true), (100.0, 1, false, false), (40.0, 0, false, false), (40.0, 1, true, false)]
    {
        // Arrange
        let mut stand = Stand::new(life, kits, Some(Phase::Fight));
        if is_healing {
            stand.press();
        }

        // Act
        stand.advance(0.2);

        // Assert
        let has_button = stand.with(|loot, looting, _| loot.view(looting).has_button);
        assert_eq!((stand.gun.kits.is_offered, has_button), (is_offered, is_offered || is_healing), "{life} {kits} {is_healing}");
    }
}

#[test]
fn round_opens_crates_and_player_is_mortal_only_in_battle() {
    for (phase, is_open, is_shown) in
        [(Phase::Gathering, false, false), (Phase::Flight, true, true), (Phase::Fight, true, true), (Phase::Over, false, true)]
    {
        // Arrange
        let mut stand = Stand::wounded();

        // Act
        stand.phase = Some(phase);
        stand.receive(&ServerMessage::Round(Round { ..round_at(phase) }));

        // Assert
        assert_eq!((stand.health.life.is_safe, stand.gun.is_loot_shown()), (!is_open, is_shown), "{phase:?}");
    }
}

#[test]
fn bags_lie_then_taken_appear_and_tell_who_got_what() {
    // Arrange
    let mut stand = Stand::wounded();
    stand.receive(&ServerMessage::Bags(Bags { bags: vec![bag(3, 0.0), bag(4, 0.0)] }));

    // Act
    for (number, by) in [(3, OWN), (4, 9)] {
        stand.receive(&ServerMessage::Lifted(Lifted { number, by, pack: pack(), left: Weapon::Mp9 }));
    }

    // Assert
    assert_eq!(stand.gun.bags.all().map(|bag| bag.number).collect::<Vec<_>>(), [3, 4]);
    let lifted = |number, is_own| Order::Lifted { number, pack: Pack::from(&pack()), is_own, left: Some(WeaponName::Mp9) };
    assert_eq!(stand.orders, [lifted(3, true), lifted(4, false)]);
}

#[test]
fn lift_message_carries_pack_and_weapon_left() {
    // Act
    let message = lift(3, &Pack::from(&pack()), None);

    // Assert
    let ClientMessage::Lift(asked) = message else { panic!("это просьба забрать") };
    assert_eq!((asked.number, asked.pack, asked.left), (3, pack(), Weapon::Empty));
}

#[test]
fn step_belongings_change_server_is_told_once() {
    // Arrange
    let mut stand = Stand::new(40.0, 0, Some(Phase::Fight));
    stand.advance(0.3);
    let before = stand.packs().len();

    // Act
    stand.gun.kits.add();
    stand.advance(0.3);

    // Assert
    assert_eq!((before, stand.packs().len(), stand.packs()[0].kits), (0, 1, 1));
}

#[test]
fn step_bag_dropped_from_sky_lies_on_ground() {
    // Arrange
    let mut stand = Stand::wounded();
    stand.receive(&ServerMessage::Bags(Bags { bags: vec![bag(3, 80.0)] }));

    // Act
    stand.advance(0.1);

    // Assert
    assert_eq!(stand.gun.bags.get(3).map(|bag| bag.height), Some(0.0));
}

#[test]
fn surface_below_is_roof_only_when_thing_is_above_it() {
    type Roof = fn(f64, f64) -> f64;
    let roofs: [(f64, Roof, f64); 3] = [(60.0, |_, _| 20.0, 20.0), (20.2, |_, _| 20.4, 20.4), (0.2, |_, _| 20.0, 0.0)];
    for (height, roof, expected) in roofs {
        // Act
        let surface = surface_below(&Town { roof, ..Town::default() }, 0.0, 0.0, height);

        // Assert
        assert_eq!(surface, expected);
    }
}

#[test]
fn welcome_to_new_battle_forgets_previous_one() {
    // Arrange
    let mut stand = Stand::new(40.0, 1, None);

    // Act
    stand.receive(&welcome(OWN, false));

    // Assert
    assert_eq!((&stand.orders, stand.health.life.is_safe), (&vec![Order::Refresh], true));
}

#[test]
fn welcome_to_same_battle_keeps_things_and_tells_pack_again() {
    // Arrange
    let mut stand = Stand::wounded();
    stand.advance(0.1);
    let before = stand.packs().len();

    // Act
    stand.receive(&welcome(OWN, true));
    stand.advance(0.1);

    // Assert
    assert_eq!((before, stand.packs().len(), stand.orders.contains(&Order::Refresh)), (1, 2, false));
}
