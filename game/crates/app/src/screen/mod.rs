//! Экран поверх игры: приборы, подсказки, меню и карта.
//!
//! Панели рисуются на холсте и кладутся поверх кадра видеокартой. Каждый кадр их раскладывают заново,
//! но перерисовывается только то, что изменилось.

pub mod command;
pub mod controls;
pub mod desk;
pub mod draw;
pub mod hero;
pub mod hud;
pub mod instruments;
pub mod last_walk;
pub mod layer;
pub mod map;
pub mod menu;
pub mod pages;
pub mod shown;
pub mod source;
pub mod start;
