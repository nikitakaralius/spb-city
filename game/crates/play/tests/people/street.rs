use play::people::{DangerousCar, Man, PeopleWorld, Street, Target, TownPeople, Who};
use play::shots::{Spill, Terrain};
use render::particles::Puff;
use shared::js::{cos, round, sin};
use shared::random::{Random, SeededRandom};
use world::people::clips::Clip;
use world::people::crowd::appearance::Appearance;
use world::people::crowd::pedestrians::PedestrianKind;
use world::people::crowd::person::{People, Person, PersonId, Route, WalkRoad};
use world::people::looks::PersonLook;
use world::people::stage::{Stage, Standing};

pub const STEP: f64 = 1.0 / 30.0;
pub const NORTH: [f64; 3] = [0.0, 0.0, -1.0];
pub const EAST: [f64; 3] = [1.0, 0.0, 0.0];

/// Стоит ли в этой точке дом.
pub type Wall = fn(f64, f64) -> bool;

/// Ровная земля без домов. Пятна, брызги и крики записаны по порядку.
pub struct Ground {
    pub height: fn(f64, f64) -> Option<f64>,
    pub wall: Wall,
    pub spots: Vec<Spill>,
    pub puffs: Vec<Puff>,
    pub moans: Vec<f64>,
}

impl Terrain for Ground {
    fn ground(&self, x: f64, y: f64, _: Option<f64>) -> Option<f64> {
        (self.height)(x, y)
    }
    fn has_water(&self, _: f64, _: f64) -> bool {
        false
    }
    fn water_level(&self) -> f64 {
        -1.5
    }
}

impl PeopleWorld for Ground {
    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        (self.wall)(x, y)
    }
    fn spill(&mut self, spill: Spill, _: &mut dyn Random) {
        self.spots.push(spill);
    }
    fn emit(&mut self, puff: &Puff, _: &mut dyn Random) {
        self.puffs.push(*puff);
    }
    fn cry_out(&mut self, voice: f64) {
        self.moans.push(voice);
    }
}

/// Улица без движка: люди стоят там, где их поставили.
pub struct TestStreet {
    pub ground: Ground,
    pub people: People,
    pub crowd: Vec<PersonId>,
    pub stage: Stage,
    pub viewer: [f64; 3],
    pub car: Option<DangerousCar>,
    pub now: f64,
    pub town: TownPeople,
    pub random: SeededRandom,
}

pub fn look(kind: PedestrianKind, height_scale: f64, walk_clip: Clip) -> Appearance {
    let appearance = Appearance::describe(&mut Person { kind: Some(kind), ..Person::new(0.5, 1.0) }, false, 0.0);
    Appearance { height_scale, walk_clip, ..appearance }
}

/// Прохожий в десяти метрах к северу, смотрит на север.
pub fn create_man() -> Person {
    Person {
        walk_speed: 1.2,
        route: Some(Route::new(WalkRoad::Street(0), false, 0, 0.0)),
        look: Some(look(PedestrianKind::Guy, 1.0, Clip::Walk)),
        ..Person::new(0.5, 1.0)
    }
    .at(0.0, 10.0, 0.0, 0.0)
}

pub fn man_at(x: f64, y: f64) -> Person {
    Person { x, y, ..create_man() }
}

pub fn child_at(x: f64, y: f64) -> Person {
    Person { is_kid: true, ..man_at(x, y) }
}

impl TestStreet {
    pub fn new(people: impl IntoIterator<Item = Person>) -> Self {
        let mut list = People::new();
        let crowd = people.into_iter().map(|person| list.add(person)).collect();
        Self {
            ground: Ground { height: |_, _| Some(0.0), wall: |_, _| false, spots: Vec::new(), puffs: Vec::new(), moans: Vec::new() },
            people: list,
            crowd,
            stage: Stage::default(),
            viewer: [0.0; 3],
            car: None,
            now: 100.0,
            town: TownPeople::default(),
            random: SeededRandom::new(1),
        }
    }

    /// Ставит на площадку полицейского. Смотрит на юг, в сторону игрока, как человек старой сцены.
    pub fn with_cop(mut self, height_scale: f64, place: Standing, pose: &shared::people::Pose) -> Self {
        let look = PersonLook { height: Some(1.84 * height_scale), ..PersonLook::PLAIN };
        self.stage.add_person(&look, false);
        let height = self.ground.height;
        self.stage.call(place.x, place.y, |x, y, _| height(x, y));
        self.stage.show(0, place, pose);
        self
    }

    pub fn use_town<Answer>(&mut self, ask: impl FnOnce(&mut TownPeople, &mut Street<'_>) -> Answer) -> Answer {
        let Self { ground, people, crowd, stage, viewer, car, now, town, random } = self;
        let mut street = Street { world: ground, people, crowd, stage, guests: &[], viewer: *viewer, car: *car, now: *now, random };
        ask(town, &mut street)
    }

    pub fn man(&self, number: usize) -> &Person {
        self.people.get(self.crowd[number]).unwrap()
    }

    pub fn man_mut(&mut self, number: usize) -> &mut Person {
        self.people.get_mut(self.crowd[number]).unwrap()
    }

    pub fn walk_clip(&self, number: usize) -> Clip {
        self.man(number).look.unwrap().walk_clip
    }

    pub fn who(&self, number: usize) -> Who {
        Who::Man(Man::Walker(self.crowd[number]))
    }

    pub fn is_fallen(&self, number: usize) -> bool {
        self.town.fallen(Man::Walker(self.crowd[number])).is_some()
    }

    pub fn trace(&mut self, from: [f64; 3], dir: [f64; 3], limit: f64) -> Option<(Target, f64)> {
        self.use_town(|town, street| town.trace(&street.seen(), from, dir, limit))
    }

    pub fn shoot(&mut self, from: [f64; 3], dir: [f64; 3], force: f64) -> Target {
        let (target, _) = self.trace(from, dir, 200.0).expect("на луче никого");
        self.use_town(|town, street| town.hit(street, &target, dir, force));
        target
    }

    pub fn shoot_down_from(&mut self, number: usize, dir: [f64; 3], force: f64) -> Target {
        let &Person { x, y, z, .. } = self.man(number);
        self.shoot([x - dir[0] * 0.5, 1.2 + z, -y - dir[2] * 0.5], dir, force)
    }

    pub fn shoot_down(&mut self, number: usize) -> Target {
        self.shoot_down_from(number, NORTH, 2.0)
    }

    pub fn panic(&mut self, point: [f64; 3]) {
        self.use_town(|town, street| town.panic(street, point));
    }

    pub fn step(&mut self) {
        self.use_town(|town, street| town.step(street));
    }

    pub fn advance_with(&mut self, seconds: f64, step: f64, mut on_step: impl FnMut(&mut Self)) {
        for _ in 0..round(seconds / step) as usize {
            self.now += step;
            on_step(self);
            self.step();
        }
    }

    pub fn advance(&mut self, seconds: f64) {
        self.advance_with(seconds, STEP, |_| {});
    }

    /// Машина едет, люди отбегают.
    pub fn drive_with(&mut self, seconds: f64, mut on_step: impl FnMut(&mut Self)) {
        self.advance_with(seconds, STEP, |street| {
            if let Some(DangerousCar { x, y, yaw, speed, side_speed }) = &mut street.car {
                *x += (sin(*yaw) * *speed + cos(*yaw) * *side_speed) * STEP;
                *y += (cos(*yaw) * *speed - sin(*yaw) * *side_speed) * STEP;
            }
            on_step(street);
        });
    }

    pub fn drive(&mut self, seconds: f64) {
        self.drive_with(seconds, |_| {});
    }
}
