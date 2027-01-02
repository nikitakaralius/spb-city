//! Снимает бой в настоящем городе: каждое оружие от бедра и в прицеле, перезарядку, упавших и погоню.
//! cargo run -p app --example fight_scenes -- папка [сцена …]

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::{capture, hidden_game};
use app::parts::field::{Field, fork};
use app::parts::weapon::with_gun;
use app::world::World;
use play::people::Man;
use play::police::wanted::Crime;
use play::weapon::bags::LyingBag;
use play::weapon::names::WeaponName;
use play::weapon::pack::Pack;
use std::path::{Path, PathBuf};

const SIZE: (u32, u32) = (1280, 720);
const FRAME: f64 = 1. / 60.;

struct Shoot {
    game: Game,
    folder: PathBuf,
}

impl Shoot {
    fn open(folder: &Path, place: &str) -> Self {
        let line = format!("--mute --seed 1 --quality 1 --screen game {place}");
        let command = Command::parse(line.split_whitespace().map(str::to_owned)).expect("строка запуска верная");
        let mut game = hidden_game(&command, SIZE, false).expect("игра открылась");
        let mut now = 0.;
        capture::load(&mut game, |game| {
            now += FRAME * 1000.;
            game.step(now, FRAME);
        })
        .expect("город построился");
        game.lift_veil();
        game.handle(&InputEvent::Captured(true));
        let mut shoot = Self { game, folder: folder.to_owned() };
        shoot.wait(240);
        shoot
    }

    fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            let now = self.game.world.moment.now + FRAME * 1000.;
            self.game.step(now, FRAME);
            self.game.stage.renderer.wait_pipelines();
            self.game.stage.renderer.read_frame();
        }
    }

    fn save(&mut self, name: &str) {
        let now = self.game.world.moment.now + FRAME * 1000.;
        self.game.step(now, FRAME);
        let picture = self.game.stage.renderer.read_frame().expect("кадр прочитался");
        let path = self.folder.join(format!("{name}.png"));
        capture::save(&path, &picture).expect("картинка записалась");
        println!("{}", path.display());
    }

    fn mouse(&mut self, button: MouseButton, is_down: bool) {
        self.game.handle(&if is_down { InputEvent::MouseDown(button) } else { InputEvent::MouseUp(button) });
    }

    fn shot(&mut self, frames: u32) {
        self.mouse(MouseButton::Left, true);
        self.wait(1);
        self.mouse(MouseButton::Left, false);
        self.wait(frames);
    }

    fn tap(&mut self, code: &str) {
        self.game.handle(&InputEvent::KeyDown { code: code.into(), is_repeat: false });
        self.game.handle(&InputEvent::KeyUp { code: code.into() });
    }

    /// Берёт оружие из рюкзака, который лежит под ногами.
    fn take(&mut self, name: WeaponName) {
        with_gun(&mut self.game.world, |gun, moment| {
            if !gun.arsenal.has(name) {
                let (place, height, pack, held) =
                    ([moment.player.look.x, moment.player.look.y], moment.player.feet, Pack::of_weapon(name), gun.name());
                gun.bags.add(LyingBag { number: 1, pack: pack.clone(), x: place[0], y: place[1], height });
                gun.lift_things(moment, 1, &pack, true, held);
                gun.bags.reset();
            }
        });
        if self.game.world.weapon.gun().and_then(play::weapon::gun::Gun::name) != Some(name) {
            with_gun(&mut self.game.world, |gun, moment| gun.select(moment, name));
        }
        self.wait(90);
    }

    fn nearest(&self) -> Option<(Man, [f64; 3])> {
        let (player, around) = (&self.game.world.player, &self.game.world.people.around);
        let people = around.crowd.iter().filter_map(|&id| Some((id, around.folk.get(id)?)));
        let near = people.filter(|(id, man)| man.is_placed() && around.town.fallen(Man::Walker(*id)).is_none());
        let distance = |x: f64, y: f64| (x - player.x).hypot(y - player.y);
        let (id, man) = near.min_by(|(_, one), (_, two)| distance(one.x, one.y).total_cmp(&distance(two.x, two.y)))?;
        Some((Man::Walker(id), [man.x, man.y, man.z]))
    }

    fn look_at(&mut self, [x, y, height]: [f64; 3]) {
        let player = &mut self.game.world.player;
        let (dx, dy) = (x - player.x, y - player.y);
        (player.yaw, player.pitch) = (dx.atan2(dy), (height - player.camera_height).atan2(dx.hypot(dy)));
    }
}

fn arms(folder: &Path) {
    let mut shoot = Shoot::open(folder, "--at 52,-60 --look 318,0");
    for &name in WeaponName::ALL {
        shoot.take(name);
        shoot.save(&format!("{}-hip", name.key()));
        shoot.mouse(MouseButton::Right, true);
        shoot.wait(60);
        shoot.save(&format!("{}-aim", name.key()));
        shoot.mouse(MouseButton::Right, false);
        shoot.wait(20);
    }
}

fn blood(folder: &Path) {
    let mut shoot = Shoot::open(folder, "--at 52,-60 --look 318,0");
    for _ in 0..12 {
        let Some((man, [x, y, height])) = shoot.nearest() else { return };
        shoot.look_at([x, y, height + 1.1]);
        shoot.shot(3);
        shoot.save("blood-hit");
        shoot.wait(60);
        if shoot.game.world.people.around.town.fallen(man).is_some() {
            shoot.look_at([x, y, height]);
            shoot.wait(60);
            shoot.save("blood-down");
            return;
        }
    }
}

fn chase(folder: &Path) {
    let mut shoot = Shoot::open(folder, "--at 320,-260 --look 120,0");
    for _ in 0..14 {
        let Some((_, [x, y, height])) = shoot.nearest() else { break };
        shoot.look_at([x, y, height + 1.1]);
        shoot.shot(25);
        shoot.tap("KeyR");
        shoot.wait(100);
    }
    for second in 0..40 {
        shoot.wait(60);
        let World { police, .. } = &shoot.game.world;
        let Some(force) = &police.police else { return };
        let cop = force.patrol.alive().next().map(|cop| [cop.x, cop.y, cop.height + 1.2]);
        println!("{second}: звёзд {}, пеших {}, машин {}", police.level(), force.patrol.alive().count(), force.chase.units().len());
        if let Some(cop) = cop.filter(|_| second % 5 == 0) {
            shoot.look_at(cop);
            shoot.wait(2);
            shoot.save(&format!("chase-{second}"));
        }
    }
}

fn pursuit(folder: &Path) {
    let mut shoot = Shoot::open(folder, "--at 201.375,-311.5 --look 258,0");
    let World { car, streets, player, .. } = &mut shoot.game.world;
    let parked = car.vehicle.own.parked.and_then(|id| streets.standing.get(id)).expect("машину привезли");
    (player.x, player.y) = (parked.x, parked.y);
    shoot.tap("KeyF");
    shoot.wait(30);
    shoot.tap("KeyL");
    let world = &mut shoot.game.world;
    println!("режим {:?}", world.player.mode);
    shoot.game.handle(&InputEvent::KeyDown { code: "KeyW".into(), is_repeat: false });
    let world = &mut shoot.game.world;
    let mut random = fork(&mut world.random);
    Field::new(world).with_police(&mut random, |police, beat| (0..3).for_each(|_| police.accuse(beat, Crime::Police)));
    for second in 0..45 {
        shoot.wait(60);
        let World { police, streets, .. } = &shoot.game.world;
        let Some(force) = &police.police else { return };
        let car = force.chase.units().first().and_then(|unit| streets.standing.get(unit.car)).map(|car| [car.x, car.y, car.z + 0.8]);
        println!(
            "{second}: звёзд {}, пеших {}, машин {}, машина {car:?}",
            police.level(),
            force.patrol.alive().count(),
            force.chase.units().len()
        );
        if let Some([x, y, height]) = car.filter(|_| second == 9) {
            shoot.tap("KeyF");
            shoot.wait(2);
            (shoot.game.world.player.x, shoot.game.world.player.y) = (x + 5., y + 5.);
            shoot.look_at([x, y, height]);
            shoot.wait(3);
            shoot.save("pursuit-car");
            return;
        }
        if second % 3 == 0 {
            shoot.save(&format!("pursuit-{second}"));
        }
    }
}

/// Открывает рюкзак под ногами: меню рюкзака.
fn loot(folder: &Path) {
    let mut shoot = Shoot::open(folder, "--at 52,-60 --look 318,-25");
    with_gun(&mut shoot.game.world, |gun, moment| {
        let pack = Pack { weapons: vec![WeaponName::Ak12, WeaponName::Saiga], ..Pack::default() };
        let (x, y) = (moment.player.look.x - 0.9, moment.player.look.y + 1.);
        gun.bags.add(LyingBag { number: 7, pack, x, y, height: moment.player.feet });
    });
    shoot.wait(30);
    shoot.save("loot-near");
    shoot.game.handle(&InputEvent::KeyDown { code: "KeyE".into(), is_repeat: false });
    shoot.wait(5);
    shoot.game.handle(&InputEvent::KeyUp { code: "KeyE".into() });
    shoot.wait(40);
    shoot.save("loot-open");
}

fn hook(folder: &Path) {
    let mut shoot = Shoot::open(folder, "--at 320,-260 --look 120,35");
    shoot.tap("KeyQ");
    shoot.wait(20);
    shoot.save("hook");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("первым идёт папка для картинок"));
    std::fs::create_dir_all(&folder).expect("папка создалась");
    let asked: Vec<String> = args.collect();
    for (name, scene) in
        [("arms", arms as fn(&Path)), ("blood", blood), ("chase", chase), ("pursuit", pursuit), ("loot", loot), ("hook", hook)]
    {
        if asked.is_empty() || asked.iter().any(|one| one == name) {
            scene(&folder);
        }
    }
}
