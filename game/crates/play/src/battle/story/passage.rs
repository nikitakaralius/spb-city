const BATTLE: &str = "battle";

/// Адрес, разрезанный на страницу, части после `?` и отметку после `#`.
fn cut(address: &str) -> (&str, Vec<&str>, Option<&str>) {
    let (rest, mark) = address.split_once('#').map_or((address, None), |(rest, mark)| (rest, Some(mark)));
    let (page, search) = rest.split_once('?').unwrap_or((rest, ""));
    (page, search.split('&').filter(|part| !part.is_empty()).collect(), mark)
}

fn join(page: &str, parts: &[&str], mark: Option<&str>) -> String {
    let search = if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) };
    format!("{page}{search}{}", mark.map(|mark| format!("#{mark}")).unwrap_or_default())
}

fn name(part: &str) -> &str {
    part.split('=').next().unwrap_or(part)
}

/// Бой включает ссылка `?battle`: по ней же можно позвать друзей.
pub fn is_battle(address: &str) -> bool {
    cut(address).1.iter().any(|part| name(part) == BATTLE)
}

/// Та же страница на другой стороне: из города в бой или обратно. Остальное в адресе сохраняется.
pub fn other_side(address: &str) -> String {
    let (page, mut parts, mark) = cut(address);
    let was_battle = is_battle(address);
    parts.retain(|part| name(part) != BATTLE);
    if !was_battle {
        parts.push(BATTLE);
    }
    join(page, &parts, mark)
}

/// Ссылка для друзей: без своего места в городе.
pub fn invite_link(address: &str) -> String {
    let (page, mut parts, _) = cut(address);
    parts.retain(|part| name(part) != "at");
    join(page, &parts, None)
}
