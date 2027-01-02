const PUBLIC: &str = "wss://nikitakaralius-spb-city-a1b9.twc1.net/play";

/// Игра открыта на своём компьютере, а не на сайте.
pub fn is_local(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1")
}

/// Адрес сервера: тот, что попросили, на своём компьютере местный, иначе общий. Пусто: играем без других.
/// `asked` это значение `server` из ссылки или из строки запуска.
pub fn choose_server(host: &str, asked: Option<&str>) -> Option<String> {
    match asked {
        Some(address) => (address.starts_with("ws://") || address.starts_with("wss://")).then(|| address.to_owned()),
        None if is_local(host) => Some(format!("ws://{host}:5190/play")),
        None => Some(PUBLIC.to_owned()),
    }
}
