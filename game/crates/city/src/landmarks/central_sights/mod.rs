//! Знаменитые здания центра: соборы, театр, Ростральные колонны, дом Елисеевых.

mod alexandrinsky_theatre;
mod eliseyev_emporium;
mod kazan_cathedral;
mod kit;
mod peter_and_paul_cathedral;
mod rostral_columns;
mod rostrum;
mod savior_on_blood;

pub use alexandrinsky_theatre::build_alexandrinsky_theatre;
pub use eliseyev_emporium::build_eliseyev_emporium;
pub use kazan_cathedral::build_kazan_cathedral;
pub use peter_and_paul_cathedral::build_peter_and_paul_cathedral;
pub use rostral_columns::build_rostral_columns;
pub use rostrum::add_rostrum;
pub use savior_on_blood::build_savior_on_blood;
