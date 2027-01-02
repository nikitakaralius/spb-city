//! Экран поверх игры: панели, карта, меню. Один для окна и веба.
//!
//! Панель это [`layer::Face`]: данные, по которым она нарисована. Пока данные те же, картинка не трогается.

pub mod controls;
pub mod desk;
pub mod draw;
pub mod hud;
pub mod layer;
pub mod map;
pub mod source;
