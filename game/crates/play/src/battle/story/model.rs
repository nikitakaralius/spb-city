use shared::js::{max, round};

use super::rules::{Screen, Table, WayBack, describe_table, plural};
use crate::battle::round::Outcome;
use crate::net::protocol::{Round, Weapon};

/// Что делает кнопка.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Готов начать или передумал.
    Vote,
    Invite,
    Again,
    Watch,
    Previous,
    Next,
    Leave,
    Reload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    pub label: &'static str,
    pub key: Option<&'static str>,
    pub is_main: bool,
    pub action: Action,
}

/// Кто выбил игрока и из чего.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Killer {
    pub name: String,
    pub weapon: Weapon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatValue {
    Text(String),
    Rival(Killer),
}

/// Строка итогов на карточке.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stat {
    pub label: &'static str,
    pub value: StatValue,
}

/// Карточка во весь экран. Пустые строки не рисуются.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub title: String,
    pub big: String,
    pub text: String,
    pub stats: Vec<Stat>,
    pub buttons: Vec<Button>,
}

/// Клавиша и что она делает.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyHint {
    pub key: &'static str,
    pub label: &'static str,
}

/// Подсказка посередине.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hint {
    pub title: &'static str,
    pub big: String,
    pub key: Option<KeyHint>,
    /// Пора действовать, подсказка выделена.
    pub is_hot: bool,
    /// Падает с закрытым парашютом.
    pub is_falling: bool,
}

/// За кем смотрит игрок.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watched {
    pub name: String,
    pub health: u8,
    /// Можно выбрать другого.
    pub has_others: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchPanel {
    pub title: &'static str,
    pub name: String,
    pub health: Option<u8>,
    pub has_others: bool,
    pub buttons: Vec<Button>,
}

/// Кнопки на сборе.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gathering {
    pub note: String,
    pub buttons: Vec<Button>,
}

/// Всё, что бой показывает на экране.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub table: Option<Table>,
    pub gathering: Option<Gathering>,
    pub way_back: Option<WayBack>,
    pub hint: Option<Hint>,
    /// Прыжок сейчас раскроет парашют.
    pub can_glide: bool,
    pub watch: Option<WatchPanel>,
    pub card: Option<Card>,
}

/// Всё, что известно о бое игроку.
#[derive(Clone, Debug)]
pub struct Facts<'a> {
    pub data: Option<&'a Round>,
    pub result: Option<Outcome>,
    /// Часы сервера.
    pub now: f64,
    pub kills: u8,
    pub winner: Option<String>,
    pub rival: Option<&'a Killer>,
    /// От чего погиб, если не от игрока.
    pub cause: &'a str,
    pub has_voted: bool,
    /// Что стало со ссылкой для друзей.
    pub invited: Option<&'static str>,
    pub is_touch: bool,
    /// Высота над землёй под парапланом.
    pub above: f64,
    pub is_open: bool,
    pub can_glide: bool,
    /// Уже умеет прыгать из самолёта.
    pub knows_jump: bool,
    pub way_back: Option<WayBack>,
    pub watched: Option<Watched>,
}

const AGAIN: Button = Button { label: "Ещё раз", key: Some("Enter"), is_main: true, action: Action::Again };
const LEAVE: Button = Button { label: "В город", key: None, is_main: false, action: Action::Leave };
const WATCH: Button = Button { label: "Смотреть", key: Some("Пробел"), is_main: false, action: Action::Watch };
const RELOAD: Button = Button { label: "Обновить", key: Some("Enter"), is_main: true, action: Action::Reload };
const PARACHUTE: KeyHint = KeyHint { key: "Пробел", label: "парашют" };
const JUMP: KeyHint = KeyHint { key: "Пробел", label: "прыгнуть" };
const TOO_LOW: f64 = 110.0;

fn trouble(screen: Screen) -> Option<Card> {
    let only_leave = || vec![Button { is_main: true, ..LEAVE }];
    let (big, text, buttons) = match screen {
        Screen::Offline => ("Нет связи с сервером", "Пробую снова. Как только получится, бой начнётся сам", only_leave()),
        Screen::Full => ("Все места заняты", "Пробую снова. Как только место освободится, бой начнётся сам", only_leave()),
        Screen::Outdated => ("Вышла новая версия", "Страница обновится сама, это займёт около минуты", vec![RELOAD, LEAVE]),
        _ => return None,
    };
    Some(Card { big: big.to_owned(), text: text.to_owned(), buttons, ..Card::default() })
}

fn stats_of(facts: &Facts) -> Vec<Stat> {
    let kills = plural(facts.kills.into(), ["Убийство", "Убийства", "Убийств"]);
    let fate = match (facts.rival, facts.cause) {
        (Some(rival), _) => Some(Stat { label: "Кто выбил", value: StatValue::Rival(rival.clone()) }),
        (None, "") => None,
        (None, cause) => Some(Stat { label: "Что случилось", value: StatValue::Text(cause.to_owned()) }),
    };
    [Some(Stat { label: kills, value: StatValue::Text(facts.kills.to_string()) }), fate].into_iter().flatten().collect()
}

fn describe_card(screen: Screen, facts: &Facts) -> Option<Card> {
    if let Some(card) = trouble(screen) {
        return Some(card);
    }
    let mut stats = stats_of(facts);
    let place = facts.result.map_or(0, |result| result.place);
    let fighters = facts.data.map_or(0, |data| data.fighters);
    let title = if facts.result.is_some() { format!("{place} место из {fighters}") } else { String::new() };
    Some(match screen {
        Screen::Victory => {
            stats.truncate(1);
            Card { title, big: "Победа!".to_owned(), stats, buttons: vec![AGAIN, LEAVE], ..Card::default() }
        }
        Screen::Over => {
            let big = facts.winner.as_ref().map_or_else(|| "Бой завершили досрочно".to_owned(), |winner| format!("Побеждает {winner}"));
            Card { title, big, stats, buttons: vec![AGAIN, LEAVE], ..Card::default() }
        }
        Screen::Defeat => Card {
            title: "Бой для тебя окончен".to_owned(),
            big: format!("{place} место"),
            text: format!("из {fighters}"),
            stats,
            buttons: vec![AGAIN, WATCH, LEAVE],
        },
        _ => return None,
    })
}

fn describe_gathering(facts: &Facts) -> Gathering {
    let note = match facts.data.map_or(0, |data| data.waiting) {
        _ if !facts.has_voted => String::new(),
        0 => "Все готовы".to_owned(),
        waiting => format!("Ждём ещё {waiting}"),
    };
    let label = if facts.has_voted { "Отменить" } else { "Начать сейчас" };
    let vote = Button { label, key: Some("Enter"), is_main: !facts.has_voted, action: Action::Vote };
    let invite =
        Button { label: facts.invited.unwrap_or("Позвать друзей"), key: Some("I"), is_main: false, action: Action::Invite };
    Gathering { note, buttons: vec![vote, invite] }
}

/// Высота, а пока парашют закрыт, ещё и клавиша. На телефоне кнопка и так на экране.
fn describe_air(facts: &Facts) -> Hint {
    let meters = max(0.0, round(facts.above));
    Hint {
        big: format!("{meters} м"),
        is_hot: !facts.is_open && meters < TOO_LOW,
        is_falling: !facts.is_open,
        key: (!facts.is_open && !facts.is_touch).then_some(PARACHUTE),
        ..Hint::default()
    }
}

fn describe_hint(screen: Screen, facts: &Facts) -> Option<Hint> {
    let key = |key| Hint { key: Some(key), ..Hint::default() };
    match screen {
        Screen::Seek => Some(Hint { title: "Ищу бой", ..Hint::default() }),
        Screen::Lost => Some(Hint { title: "Связь пропала, возвращаю в бой", ..Hint::default() }),
        Screen::Plane => (!facts.is_touch && !facts.knows_jump).then(|| key(JUMP)),
        Screen::Fight => (facts.can_glide && !facts.is_touch).then(|| key(PARACHUTE)),
        Screen::Air => Some(describe_air(facts)),
        _ => None,
    }
}

fn describe_watched(watched: Option<&Watched>) -> WatchPanel {
    let buttons = vec![AGAIN, LEAVE];
    let Some(Watched { name, health, has_others }) = watched else {
        return WatchPanel {
            title: "Наблюдение", name: "Никого не видно".to_owned(), health: None, has_others: false, buttons
        };
    };
    WatchPanel { title: "Смотришь за", name: name.clone(), health: Some(*health), has_others: *has_others, buttons }
}

/// Что показать на экране: данные для каждой части или `None`, если её сейчас нет.
pub fn describe(screen: Screen, facts: &Facts) -> Page {
    let is_offline = matches!(screen, Screen::Seek | Screen::Lost | Screen::Offline | Screen::Full | Screen::Outdated);
    Page {
        table: facts.data.filter(|_| !is_offline).and_then(|data| describe_table(screen, data, facts.now, facts.kills)),
        gathering: (screen == Screen::Gathering).then(|| describe_gathering(facts)),
        way_back: facts.way_back.filter(|_| matches!(screen, Screen::Fight | Screen::Air)),
        hint: describe_hint(screen, facts),
        can_glide: facts.can_glide,
        watch: (screen == Screen::Watch).then(|| describe_watched(facts.watched.as_ref())),
        card: describe_card(screen, facts),
    }
}
