//! Ник игрока. Поле для него рисует `app`.

/// Под этим именем ник хранится между запусками.
pub const KEY: &str = "nickname";
/// Длиннее поле не принимает.
pub const LONGEST: usize = 20;
pub const PLACEHOLDER: &str = "Твой ник";

/// Что запомнить и послать серверу из введённого. Длина, как в браузере, в единицах UTF-16.
pub fn clean(typed: &str) -> String {
    let mut length = 0;
    let kept: String = typed
        .chars()
        .take_while(|letter| {
            length += letter.len_utf16();
            length <= LONGEST
        })
        .collect();
    kept.trim().to_owned()
}
