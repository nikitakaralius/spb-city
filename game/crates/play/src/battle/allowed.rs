use shared::motion::PlayerMode;

/// Действия игры, которые остались в бою.
const FOOT: &[PlayerMode] = &[PlayerMode::Walk, PlayerMode::Roof];
const DRIVING: &[PlayerMode] = &[PlayerMode::Walk, PlayerMode::Car];
const LEAVING: &[PlayerMode] = &[PlayerMode::Car, PlayerMode::Roof];

/// Можно ли в бою действие города с таким именем. Чего здесь нет, не работает ни с клавиатуры, ни с экрана.
/// `mode`: режим игрока. Без него отвечает, бывает ли действие в бою вообще.
pub fn is_allowed(action: &str, mode: Option<PlayerMode>) -> bool {
    let modes = match action {
        "grapple" => FOOT,
        "car" => DRIVING,
        "walk" => LEAVING,
        "map" | "sound" | "graphics" | "hide" => return true,
        _ => return false,
    };
    mode.is_none_or(|mode| modes.contains(&mode))
}
