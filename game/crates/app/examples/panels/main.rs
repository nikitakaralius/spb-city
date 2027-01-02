//! `cargo run -p app --example panels -- <папка> [часть имени]`: снимки всех панелей экрана.

mod fight;
mod gallery;
mod hud;
mod map;
mod menu;

use gallery::Gallery;

fn main() {
    let mut arguments = std::env::args().skip(1);
    let folder = arguments.next().expect("первый аргумент: папка для снимков");
    let wanted = arguments.next().unwrap_or_default();
    let mut gallery = Gallery::open(folder.into());
    hud::shoot(&mut gallery, &wanted);
    map::shoot(&mut gallery, &wanted);
    fight::shoot(&mut gallery, &wanted);
    menu::shoot(&mut gallery, &wanted);
}
