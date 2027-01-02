//! Ящики и рюкзаки под рукой: что в них предложить, как это взять и куда ведёт метка.

use std::collections::HashMap;
use std::f64::consts::PI;

use canvas::Canvas;
use shared::js;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::view::{MapPlace, mark_place};

use super::arsenal::{DealKind, Source};
use super::bags::LyingBag;
use super::catalog::weapon;
use super::city::Moment;
use super::crates::{Cell, Crate, CrateKind, Stock, distance_to};
use super::gun::Gun;
use super::hud::{CrateMark, LootLine};
use super::magazine::Rounds;
use super::map_tile::{TileName, draw_tile, fill_mark};
use super::names::{Find, GunStep, WeaponName};
use super::offers::{Belongings, Offer, Thing, ThingId};
use super::pack::Pack;
use super::search::Choice;

const REACH: f64 = 2.2;
const STEP_UP: f64 = 2.5;
const MARK_HEIGHT: f64 = 0.95;
const REFILL: f64 = 180_000.0;
const DOUBLE_PRESS: f64 = 600.0;
const ANSWER_TIME: f64 = 1500.0;
const NEWS_TIME: f64 = 1800.0;
const DOT: f64 = 7.0;
/// Рюкзак города, в котором лежит последнее оставленное оружие.
const LEFTOVERS: u32 = 1;
/// Сколько мс держать клавишу, чтобы забрать всё, и сколько из них это ещё просто нажатие.
const HOLD: f64 = 600.0;
const TAP: f64 = 120.0;
const MISSED: &str = "Тебя опередили";
/// Как далеко в бою видна метка ящика и точка на миникарте.
const BATTLE_MARK: f64 = 60.0;
const BATTLE_MAP: f64 = 70.0;

/// О чём спросили сервер.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    Crate(Cell),
    Store(u32),
}

/// Клавишу нажали у рюкзака или ящика: если держать, заберётся всё.
#[derive(Clone, Copy, Debug)]
struct Pressed {
    at: f64,
    number: u32,
    opens: bool,
}

/// Видны ли ящики и можно ли их открывать.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootAccess {
    pub is_shown: bool,
    pub is_open: bool,
}

/// В чём роются через меню: рюкзак погибшего или ящик боя.
#[derive(Clone, Debug)]
struct Store {
    number: u32,
    place: [f64; 2],
    height: f64,
    pack: Pack,
    is_bag: bool,
}

/// Что под рукой: ящик города, который открывают сразу, или то, в чём роются.
enum Near {
    Crate(Cell, Offer),
    Store(Store),
}

#[derive(Clone, Debug)]
pub(super) struct Loot {
    time: f64,
    asked: Option<(Asked, f64)>,
    news: Option<(&'static str, f64)>,
    /// Патроны в оружии, которое игрок сам где-то оставил.
    left_rounds: HashMap<(u32, WeaponName), Rounds>,
    /// До этого времени второе нажатие не меняет оружие обратно.
    swapped_until: f64,
    access: LootAccess,
    pressed: Option<Pressed>,
    /// Второе быстрое нажатие относится к той же находке, а не к спуску с крыши.
    deaf_until: f64,
    mark_reach: f64,
    map_reach: f64,
}

impl Loot {
    pub fn new(is_battle: bool) -> Self {
        let [mark_reach, map_reach] = if is_battle { [BATTLE_MARK, BATTLE_MAP] } else { [f64::INFINITY; 2] };
        Self {
            time: 0.0,
            asked: None,
            news: None,
            left_rounds: HashMap::new(),
            swapped_until: 0.0,
            access: LootAccess { is_shown: true, is_open: true },
            pressed: None,
            deaf_until: 0.0,
            mark_reach,
            map_reach,
        }
    }

    fn is_asking(&self) -> bool {
        self.asked.is_some_and(|(_, until)| self.time < until)
    }

    /// Сервер ответил. `true`: спрашивал сам игрок.
    fn answer(&mut self, about: Asked) -> bool {
        let is_mine = self.asked.is_some_and(|(asked, _)| asked == about);
        if is_mine {
            self.asked = None;
        }
        is_mine
    }

    fn show_missed(&mut self) {
        self.news = Some((MISSED, self.time + NEWS_TIME));
    }

    /// Какая доля удержания клавиши прошла.
    fn held_share(&self) -> f64 {
        self.pressed.map_or(0.0, |pressed| js::min(1.0, js::max(0.0, self.time - pressed.at - TAP) / (HOLD - TAP)))
    }
}

impl From<&LyingBag> for Store {
    fn from(bag: &LyingBag) -> Self {
        Self { number: bag.number, place: [bag.x, bag.y], height: bag.height, pack: bag.pack.clone(), is_bag: true }
    }
}

fn store_of_crate(found: &Crate) -> Option<Store> {
    let Stock { number, pack } = found.stock.clone()?;
    Some(Store { number, place: [found.place.x, found.place.y], height: found.place.height, pack, is_bag: false })
}

fn distance([x, y]: [f64; 2], place: [f64; 2]) -> f64 {
    js::hypot(&[place[0] - x, place[1] - y])
}

fn nearest<Found>(finds: impl Iterator<Item = Found>, away: impl Fn(&Found) -> f64) -> Option<Found> {
    finds.reduce(|best, find| if away(&find) < away(&best) { find } else { best })
}

impl Gun {
    fn belongings(&self) -> Belongings<'_> {
        Belongings { arsenal: &self.arsenal, kits: &self.kits, stash: &self.stash, held: self.trigger.name }
    }

    fn things(&self, store: &Store) -> Vec<Thing> {
        self.belongings().of_pack(&store.pack, store.is_bag)
    }

    fn stores(&self) -> impl Iterator<Item = Store> {
        self.bags.all().map(Store::from).chain(self.crates.all().filter_map(store_of_crate))
    }

    fn store(&self, number: u32) -> Option<Store> {
        self.bags.get(number).map(Store::from).or_else(|| self.crates.get(number).and_then(store_of_crate))
    }

    fn is_at_hand(&self, moment: &Moment, store: &Store) -> bool {
        distance(moment.place(), store.place) < REACH
            && (store.height - moment.player.feet).abs() < STEP_UP
            && !self.things(store).is_empty()
    }

    fn can_loot(&self, moment: &Moment) -> bool {
        self.loot.access.is_open && matches!(moment.player.mode, PlayerMode::Walk | PlayerMode::Roof) && moment.player.can_use_hands()
    }

    /// Предложение ящика города.
    fn offer_of(&self, found: &Crate) -> Option<Offer> {
        match found.kind {
            CrateKind::Weapon(name) => self.belongings().of_weapon(name),
            CrateKind::Medkit | CrateKind::Module => None,
        }
    }

    fn within(&self, moment: &Moment) -> Option<Near> {
        if !self.can_loot(moment) {
            return None;
        }
        let here = moment.place();
        let store = nearest(self.stores().filter(|store| self.is_at_hand(moment, store)), |store| distance(here, store.place));
        let is_city = !self.is_battle && moment.player.mode == PlayerMode::Walk;
        let close = self.crates.all().filter(|found| is_city && distance_to(here, &found.place) < REACH);
        let offered = close.filter_map(|found| Some((found, self.offer_of(found)?)));
        let found = nearest(offered, |(found, _)| distance_to(here, &found.place));
        match (found, store) {
            (Some((found, offer)), None) => Some(Near::Crate(found.cell, offer)),
            (Some((found, offer)), Some(store)) if distance_to(here, &found.place) < distance(here, store.place) => {
                Some(Near::Crate(found.cell, offer))
            }
            (_, store) => store.map(Near::Store),
        }
    }

    fn collect_modules(&mut self, moment: &mut Moment, finds: &[Find]) {
        finds.iter().for_each(|&find| self.stash.add(find));
        moment.hear(GunStep::Pickup, None);
        if let Some(name) = self.trigger.name {
            self.dress(name, moment.sight.is_touch);
        }
    }

    fn collect_kits(&mut self, moment: &mut Moment, count: u32) {
        (0..count).for_each(|_| self.kits.add());
        moment.hear(GunStep::Pickup, None);
    }

    /// Отдаёт оружие, которое пришлось оставить, с его патронами.
    fn collect_weapon(&mut self, moment: &mut Moment, name: WeaponName, from: Source) -> Option<(WeaponName, Rounds)> {
        let before: Vec<(WeaponName, Rounds)> = self.arsenal.owned().into_iter().map(|own| (own, self.arsenal.rounds(own))).collect();
        let deal = self.arsenal.take(name, self.trigger.name, from)?;
        moment.hear(GunStep::Pickup, None);
        if deal.kind != DealKind::Ammo {
            // Найденное оружие со штатными модулями, а своё возвращается с теми, что были.
            if !self.is_battle && from.rounds.is_none() {
                self.modules.reset(name);
            }
            self.dress(name, moment.sight.is_touch);
            self.hold(moment, Some(name));
        }
        let dropped = deal.dropped()?;
        self.loot.swapped_until = self.loot.time + DOUBLE_PRESS;
        before.into_iter().find(|(own, _)| *own == dropped)
    }

    /// В городе отданное оружие ложится у ног. Помнится только последнее.
    fn lay_down(&mut self, moment: &Moment, name: WeaponName, rounds: Rounds) {
        let [x, y] = moment.place();
        self.bags.reset();
        self.loot.left_rounds.clear();
        self.bags.add(LyingBag { number: LEFTOVERS, pack: Pack::of_weapon(name), x, y, height: moment.player.feet });
        self.loot.left_rounds.insert((LEFTOVERS, name), rounds);
    }

    fn collect_pack(&mut self, moment: &mut Moment, number: u32, got: &Pack, from: Source) {
        if !got.modules.is_empty() {
            self.collect_modules(moment, &got.modules);
        }
        if got.kits > 0 {
            self.collect_kits(moment, got.kits);
        }
        for &name in &got.weapons {
            let rounds = self.loot.left_rounds.get(&(number, name)).copied();
            if let Some((dropped, rounds)) = self.collect_weapon(moment, name, Source { rounds, ..from }) {
                self.loot.left_rounds.insert((number, dropped), rounds);
            }
        }
    }

    /// Ящик города открыт на `wait` миллисекунд. `is_own`: открыл его сам игрок.
    pub fn open_crate(&mut self, moment: &mut Moment, cell: Cell, wait: f64, is_own: bool) {
        let is_mine = self.loot.answer(Asked::Crate(cell));
        if !self.crates.is_full(cell) {
            return;
        }
        self.crates.open(cell, wait);
        let kind = if is_own { self.crates.at(moment.city, cell).map(|found| found.kind) } else { None };
        if let Some(CrateKind::Weapon(name)) = kind {
            if let Some((dropped, rounds)) = self.collect_weapon(moment, name, Source::default()) {
                self.lay_down(moment, dropped, rounds);
            }
        } else if is_mine {
            self.loot.show_missed();
        }
    }

    /// Из рюкзака или ящика боя забрали `got`. `is_own`: забрал сам игрок, пустой `got` значит, что его опередили, `left`: оружие взамен.
    pub fn lift_things(&mut self, moment: &mut Moment, number: u32, got: &Pack, is_own: bool, left: Option<WeaponName>) {
        if is_own {
            self.loot.answer(Asked::Store(number));
            if got.is_empty() {
                return self.loot.show_missed();
            }
        }
        let is_bag = !self.crates.lift(number, got, left);
        if is_bag {
            self.bags.lift(number, got, left);
        }
        if is_own {
            self.collect_pack(moment, number, got, Source { is_bag, drop: left, rounds: None });
        }
        for &name in &got.weapons {
            self.loot.left_rounds.remove(&(number, name));
        }
    }

    fn request_things(&mut self, moment: &mut Moment, number: u32, pack: &Pack, left: Option<WeaponName>) {
        if pack.is_empty() {
            return;
        }
        if moment.city.ask_things(number, pack, left) {
            self.loot.asked = Some((Asked::Store(number), self.loot.time + ANSWER_TIME));
        } else {
            self.lift_things(moment, number, pack, true, left);
        }
    }

    fn request_crate(&mut self, moment: &mut Moment, cell: Cell) {
        if moment.city.ask_crate(cell) {
            self.loot.asked = Some((Asked::Crate(cell), self.loot.time + ANSWER_TIME));
        } else {
            self.open_crate(moment, cell, if self.is_battle { f64::INFINITY } else { REFILL }, true);
        }
    }

    fn request_all(&mut self, moment: &mut Moment, store: &Store) {
        let pack = self.belongings().all_of(&self.things(store));
        self.request_things(moment, store.number, &pack, None);
    }

    /// Берёт то, что в меню под курсором.
    pub fn choose(&mut self, moment: &mut Moment) {
        let (Some(number), Some(choice)) = (self.search.store(), self.search.choice()) else { return };
        if self.loot.is_asking() || self.loot.time < self.loot.swapped_until {
            return;
        }
        match choice {
            Choice::Close => self.search.close(),
            Choice::Thing(thing) => self.request_things(moment, number, &thing.pack, thing.offer.dropped()),
            Choice::All => {
                if let Some(store) = self.store(number) {
                    self.request_all(moment, &store);
                }
            }
        }
    }

    /// Одну вещь берут сразу, ради нескольких открывают меню.
    fn reach_into(&mut self, moment: &mut Moment, store: &Store) {
        let opens = self.search.store() != Some(store.number);
        self.loot.pressed = Some(Pressed { at: self.loot.time, number: store.number, opens });
        if !opens {
            return;
        }
        let inside = self.things(store);
        if let [thing] = &inside[..] {
            self.request_things(moment, store.number, &thing.pack, thing.offer.dropped());
        } else {
            self.search.open(moment, store.number, store.place, inside);
        }
    }

    /// Нажали клавишу у находки. `true`: было что брать.
    pub fn take(&mut self, moment: &mut Moment) -> bool {
        let opened = self.search.store().and_then(|number| self.store(number));
        let Some(find) = opened.map(Near::Store).or_else(|| self.within(moment)) else { return self.loot.time < self.loot.deaf_until };
        self.loot.deaf_until = self.loot.time + DOUBLE_PRESS;
        if self.loot.is_asking() || self.loot.time < self.loot.swapped_until {
            return true;
        }
        match find {
            Near::Store(store) => self.reach_into(moment, &store),
            Near::Crate(cell, _) => self.request_crate(moment, cell),
        }
        true
    }

    /// Клавишу отпустили, не додержав: в открытом меню берётся вещь под курсором.
    pub fn release_loot(&mut self, moment: &mut Moment) {
        let is_chosen = self.loot.pressed.take().is_some_and(|pressed| !pressed.opens) && self.search.is_open();
        if !is_chosen {
            return;
        }
        if self.search.choice().is_some() {
            self.choose(moment);
        } else {
            self.search.close();
        }
    }

    /// Клавишу держат: забирается всё полезное, кроме обмена оружия.
    fn take_all(&mut self, moment: &mut Moment) {
        let Some(pressed) = self.loot.pressed.filter(|pressed| self.loot.time - pressed.at >= HOLD) else { return };
        if self.loot.is_asking() {
            return;
        }
        self.loot.pressed = None;
        if let Some(store) = self.store(pressed.number).filter(|store| self.can_loot(moment) && self.is_at_hand(moment, store)) {
            self.request_all(moment, &store);
        }
    }

    fn prompt_of(&self, find: &Near) -> String {
        match find {
            Near::Crate(_, offer) => offer.describe(),
            Near::Store(store) => match &self.things(store)[..] {
                [thing] => thing.offer.describe(),
                _ => if store.is_bag { "Рюкзак" } else { "Ящик" }.to_owned(),
            },
        }
    }

    fn loot_line(&mut self, moment: &Moment) -> Option<LootLine> {
        self.loot.news = self.loot.news.filter(|(_, until)| self.loot.time <= *until);
        let find = if self.search.is_open() { None } else { self.within(moment) };
        if let Some(find) = find {
            return Some(LootLine { text: self.prompt_of(&find), is_ready: true });
        }
        let (text, _) = self.loot.news.filter(|_| moment.player.can_use_hands())?;
        Some(LootLine { text: text.to_owned(), is_ready: false })
    }

    /// Оружия не хватает или кончаются патроны.
    fn is_wanting(&self) -> bool {
        let is_low = |name: WeaponName| self.arsenal.rounds(name).reserve < weapon(name).capacity;
        let has_room = if self.is_battle { self.arsenal.owned().is_empty() } else { self.arsenal.slots().contains(&None) };
        has_room || self.trigger.name.is_some_and(is_low)
    }

    /// Оружие вокруг, которое игроку пригодится.
    fn arms_around(&self) -> impl Iterator<Item = (WeaponName, [f64; 2], f64)> {
        let crates = self.crates.all().filter(|found| found.stock.is_none()).filter_map(|found| match found.kind {
            CrateKind::Weapon(name) => self.offer_of(found).map(|_| (name, [found.place.x, found.place.y], found.place.height)),
            CrateKind::Medkit | CrateKind::Module => None,
        });
        let stores = self.stores().filter_map(|store| {
            let gun = self.things(&store).into_iter().find_map(|thing| match thing.id {
                ThingId::Weapon(name) => Some(name),
                ThingId::Medkit | ThingId::Module(_) => None,
            });
            Some((gun?, store.place, store.height))
        });
        crates.chain(stores)
    }

    /// Метка ведёт к ближайшему полезному оружию.
    fn crate_mark(&self, moment: &Moment) -> Option<CrateMark> {
        let player = &moment.player;
        let is_looking = self.loot.access.is_open && player.mode == PlayerMode::Walk && player.can_use_hands() && self.is_wanting();
        let here = moment.place();
        let (name, place, height) = nearest(self.arms_around().filter(|_| is_looking), |(_, place, _)| distance(here, *place))?;
        let away = distance(here, place);
        if away < REACH || away > self.loot.mark_reach {
            return None;
        }
        let sight = moment.sight;
        let [across, up] = mark_place(sight.camera.to_clip(Vec3::new(place[0], height + MARK_HEIGHT, -place[1])));
        let at = [((across + 1.0) / 2.0) * sight.screen.width, ((1.0 - up) / 2.0) * sight.screen.height];
        Some(CrateMark { name, at, distance: away })
    }

    pub(super) fn step_loot(&mut self, moment: &mut Moment, dt: f64) {
        self.loot.time = moment.now;
        let here = moment.place();
        self.crates.step(moment.now, here, moment.city);
        self.take_all(moment);
        let store = self.search.store().and_then(|number| self.store(number)).filter(|_| self.can_loot(moment));
        match store {
            Some(store) => {
                let (things, held) = (self.things(&store), self.loot.held_share());
                self.search.step(moment, things, dt, held);
            }
            None => self.search.close(),
        }
        self.hud.loot = self.loot_line(moment);
        self.hud.mark = self.crate_mark(moment);
    }

    /// Главное, что игроку нужно из ящика: таким цветом он и светится.
    pub fn useful_in(&self, found: &Crate) -> Option<CrateKind> {
        let Some(store) = store_of_crate(found) else { return Some(found.kind) };
        self.things(&store).first().map(|first| match first.id {
            ThingId::Weapon(name) => CrateKind::Weapon(name),
            ThingId::Medkit => CrateKind::Medkit,
            ThingId::Module(_) => CrateKind::Module,
        })
    }

    /// Есть ли в рюкзаке нужное игроку.
    pub fn is_useful(&self, bag: &LyingBag) -> bool {
        !self.things(&bag.into()).is_empty()
    }

    pub const fn is_loot_shown(&self) -> bool {
        self.loot.access.is_shown
    }

    pub fn allow_loot(&mut self, access: LootAccess) {
        if access.is_shown && !self.loot.access.is_shown {
            self.crates.settle();
        }
        self.loot.access = access;
    }

    pub(super) fn reset_loot(&mut self) {
        self.loot = Loot { time: self.loot.time, access: self.loot.access, deaf_until: self.loot.deaf_until, ..Loot::new(self.is_battle) };
        self.search.close();
        self.crates.reset();
        self.bags.reset();
        self.kits.reset();
        self.stash.reset();
    }

    /// Находки вокруг игрока, которые видны на миникарте.
    pub fn finds_on_map(&self, [x, y]: [f64; 2]) -> MapFinds {
        let is_near = |place: [f64; 2]| distance([x, y], place) <= self.loot.map_reach;
        let crates = self.crates.all().filter(|_| self.is_loot_shown()).filter_map(|found| {
            let kind = self.useful_in(found)?;
            Some((Some(kind), [found.place.x, found.place.y]))
        });
        let bags = self.bags.all().filter(|bag| self.is_useful(bag)).map(|bag| (None, [bag.x, bag.y]));
        let finds = crates.chain(bags).filter(|(_, place)| is_near(*place)).collect();
        MapFinds { finds, player: [x, y], is_battle: self.is_battle }
    }
}

/// Находки на миникарте: что лежит и где в городе. `None`: рюкзак.
#[derive(Clone, Debug)]
pub struct MapFinds {
    finds: Vec<(Option<CrateKind>, [f64; 2])>,
    player: [f64; 2],
    is_battle: bool,
}

impl MapFinds {
    /// Места в точках от середины миникарты.
    pub fn places(&self, yaw: f64, scale: f64, edge: f64) -> Vec<(Option<CrateKind>, [f64; 2])> {
        let map = MapPlace::new(self.player, yaw, scale, edge);
        let seen = self.finds.iter().filter(|(_, place)| distance(self.player, *place) * scale <= edge);
        seen.map(|&(kind, place)| (kind, map.place(place))).collect()
    }

    /// У ящика точка квадратная, у рюкзака круглая, в бою вместо точек плитки.
    pub fn draw(&self, canvas: &mut Canvas, yaw: f64, scale: f64, edge: f64) {
        for (kind, [x, y]) in self.places(yaw, scale, edge) {
            if self.is_battle {
                let tile = match kind {
                    Some(CrateKind::Weapon(_)) => TileName::Gun,
                    Some(CrateKind::Medkit) => TileName::Kit,
                    Some(CrateKind::Module) => TileName::Module,
                    None => TileName::Bag,
                };
                draw_tile(canvas, [x, y], tile);
                continue;
            }
            canvas.begin_path();
            if kind.is_some() {
                canvas.rect(x - DOT, y - DOT, DOT * 2.0, DOT * 2.0);
            } else {
                canvas.arc(x, y, DOT, 0.0, PI * 2.0);
            }
            fill_mark(
                canvas,
                match kind {
                    Some(CrateKind::Weapon(_)) => "#ffce54",
                    Some(CrateKind::Medkit) => "#2fc774",
                    Some(CrateKind::Module) => "#4aa8ff",
                    None => "#ff8a3c",
                },
            );
        }
    }
}
