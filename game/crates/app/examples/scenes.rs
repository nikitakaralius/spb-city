//! Проходит те же шаги, что client/scripts/play, и снимает новую игру: рядом со старой сразу видно, что отличается.
//! cargo run --release -p app --example scenes -- 'at=52,-60&q=2' car:bmw330i snap:салон.png key:KeyV snap:снаружи.png

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::{capture, hidden_game};
use app::parts::weapon::with_gun;
use app::screen::command::Command as Wish;
use app::world::World;
use play::weapon::bags::LyingBag;
use play::weapon::names::WeaponName;
use play::weapon::pack::Pack;
use shared::driving::vehicles::vehicles;
use std::path::Path;

const SIZE: (u32, u32) = (1280, 720);
const FRAME: f64 = 1. / 60.;
const SECOND: u32 = 60;

struct Scene(Game);

impl Scene {
    fn open(query: &str) -> Self {
        let line = ["--mute", "--server", "", "--seed", "1", "--screen", "game", "--query", query];
        let command = Command::parse(line.into_iter().map(str::to_owned)).expect("строка запуска верная");
        let mut scene = Self(hidden_game(&command, SIZE, false).expect("игра открылась"));
        scene.load();
        scene.0.lift_veil();
        scene.0.handle(&InputEvent::Captured(true));
        scene.wait(4 * SECOND);
        scene
    }

    fn load(&mut self) {
        capture::load(&mut self.0, |game| game.step(game.world.moment.now + FRAME * 1000., FRAME)).expect("город построился");
    }

    fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            let now = self.0.world.moment.now + FRAME * 1000.;
            self.0.step(now, FRAME);
            self.0.stage.renderer.wait_pipelines();
            self.0.stage.renderer.read_frame();
        }
    }

    fn key(&mut self, code: &str, is_down: bool) {
        let code = code.to_owned();
        self.0.handle(&if is_down { InputEvent::KeyDown { code, is_repeat: false } } else { InputEvent::KeyUp { code } });
    }

    fn tap(&mut self, code: &str) {
        self.key(code, true);
        self.wait(4);
        self.key(code, false);
        self.wait(1);
    }

    fn mouse(&mut self, button: MouseButton, is_down: bool) {
        self.0.handle(&if is_down { InputEvent::MouseDown(button) } else { InputEvent::MouseUp(button) });
    }

    /// Привозит машину, ставит игрока у двери и сажает.
    fn take_car(&mut self, id: &str) {
        if let Some(vehicle) = vehicles().iter().find(|vehicle| vehicle.id == id) {
            self.0.world.screen.ask(Wish::Car(vehicle.id));
            self.wait(SECOND);
        }
        let World { car, streets, player, .. } = &mut self.0.world;
        let parked = car.vehicle.own.parked.and_then(|id| streets.standing.get(id)).expect("машину привезли");
        (player.x, player.y) = (parked.x - parked.yaw.cos() * 1.9, parked.y + parked.yaw.sin() * 1.9);
        self.load();
        self.wait(SECOND);
        self.tap("KeyF");
        self.wait(2 * SECOND);
    }

    /// Берёт оружие из рюкзака, который лежит под ногами.
    fn take_gun(&mut self, name: WeaponName) {
        with_gun(&mut self.0.world, |gun, moment| {
            if !gun.arsenal.has(name) {
                let (pack, held) = (Pack::of_weapon(name), gun.name());
                let [x, y] = [moment.player.look.x, moment.player.look.y];
                gun.bags.add(LyingBag { number: 1, pack: pack.clone(), x, y, height: moment.player.feet });
                gun.lift_things(moment, 1, &pack, true, held);
                gun.bags.reset();
            }
            if gun.name() != Some(name) {
                gun.select(moment, name);
            }
        });
        self.wait(2 * SECOND);
    }

    fn look(&mut self, angles: &str) {
        let mut angles = angles.split(',').map(|angle| angle.parse::<f64>().expect("угол в градусах").to_radians());
        let player = &mut self.0.world.player;
        (player.yaw, player.pitch) = (angles.next().unwrap_or(0.), angles.next().unwrap_or(0.));
    }

    fn save(&mut self, path: &str) {
        let now = self.0.world.moment.now + FRAME * 1000.;
        self.0.step(now, FRAME);
        let picture = self.0.stage.renderer.read_frame().expect("кадр прочитался");
        capture::save(Path::new(path), &picture).expect("картинка записалась");
        println!("{path}");
    }

    fn act(&mut self, step: &str) {
        let (name, value) = step.split_once(':').unwrap_or((step, ""));
        match name {
            "car" => self.take_car(value),
            "gun" => self.take_gun(WeaponName::from_key(value).expect("такое оружие есть")),
            "aim" => {
                self.mouse(MouseButton::Right, value != "off");
                self.wait(SECOND);
            }
            "fire" => {
                self.mouse(MouseButton::Left, true);
                self.wait(frames(value));
                self.mouse(MouseButton::Left, false);
            }
            "key" => self.tap(value),
            "down" => value.split('+').for_each(|code| self.key(code, true)),
            "up" => value.split('+').for_each(|code| self.key(code, false)),
            "hold" => {
                let (codes, time) = value.split_once(',').expect("клавиши и время");
                codes.split('+').for_each(|code| self.key(code, true));
                self.wait(frames(time));
                codes.split('+').for_each(|code| self.key(code, false));
            }
            "look" => self.look(value),
            "wait" => self.wait(frames(value)),
            "snap" => self.save(value),
            _ => panic!("нет такого шага: {step}"),
        }
    }
}

fn frames(milliseconds: &str) -> u32 {
    milliseconds.parse::<u32>().expect("миллисекунды") * SECOND / 1000
}

fn main() {
    let mut words = std::env::args().skip(1);
    let mut scene = Scene::open(&words.next().expect("первым идёт место: at=52,-60&q=2"));
    words.for_each(|step| scene.act(&step));
    for complaint in capture::complaints(&scene.0) {
        eprintln!("видеокарта жалуется: {complaint}");
    }
}
