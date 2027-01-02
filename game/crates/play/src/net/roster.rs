use std::cmp::Ordering;

use indexmap::IndexMap;

use super::protocol::{Phase, PlayerId, ServerMessage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub is_bot: bool,
    pub is_own: bool,
    pub kills: u8,
    /// Выбыл из боя.
    pub is_out: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RosterGroup {
    pub title: &'static str,
    pub members: Vec<Member>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RosterTable {
    pub groups: Vec<RosterGroup>,
    /// Бой уже идёт, убийства считаются.
    pub is_scored: bool,
}

/// Буквы по русскому алфавиту: знаки, цифры, русские, латинские. Регистр и «ё» важны, только когда остальное равно.
fn letter_order(letter: char) -> (u8, u32) {
    let low = letter.to_lowercase().next().unwrap_or(letter);
    match low {
        'а'..='я' => (2, (low as u32 - 'а' as u32) * 2),
        'ё' => (2, ('е' as u32 - 'а' as u32) * 2),
        _ if low.is_numeric() => (1, low as u32),
        _ if low.is_alphabetic() => (3, low as u32),
        _ => (0, low as u32),
    }
}

fn compare_names(a: &str, b: &str) -> Ordering {
    let same_letters = a.chars().map(letter_order).cmp(b.chars().map(letter_order));
    let accents = || a.to_lowercase().replace('ё', "е\u{1}").cmp(&b.to_lowercase().replace('ё', "е\u{1}"));
    let capitals = || a.chars().map(char::is_uppercase).cmp(b.chars().map(char::is_uppercase));
    same_letters.then_with(accents).then_with(capitals)
}

fn compare(a: &Member, b: &Member) -> Ordering {
    let by_deeds = a.is_out.cmp(&b.is_out).then(b.kills.cmp(&a.kills)).then(b.is_own.cmp(&a.is_own));
    by_deeds.then_with(|| compare_names(&a.name, &b.name))
}

/// Кто сейчас в игре вместе с игроком: в городе все, кто в городе, в бою его участники.
#[derive(Clone, Debug)]
pub struct Roster {
    is_battle: bool,
    /// Ник самого игрока: сервер его в списке не присылает.
    nickname: String,
    members: IndexMap<PlayerId, Member>,
    phase: Option<Phase>,
}

impl Roster {
    pub fn new(is_battle: bool, nickname: String) -> Self {
        Self { is_battle, nickname, members: IndexMap::new(), phase: None }
    }

    pub fn clear(&mut self) {
        self.members.clear();
        self.phase = None;
    }

    pub fn receive(&mut self, message: &ServerMessage) {
        let member = |name: &str, is_bot, is_own, kills| Member { name: name.to_owned(), is_bot, is_own, kills, is_out: false };
        match message {
            ServerMessage::Welcome(welcome) => {
                self.clear();
                for person in &welcome.people {
                    self.members.insert(person.id, member(&person.name, person.bot, person.id == welcome.id, person.kills));
                }
                let name = if self.nickname.is_empty() { format!("Игрок {}", welcome.id) } else { self.nickname.clone() };
                self.members.entry(welcome.id).or_insert_with(|| member(&name, false, true, 0));
            }
            ServerMessage::Joined(person) => {
                self.members.insert(person.id, member(&person.name, person.bot, false, 0));
            }
            ServerMessage::Left(left) => {
                self.members.shift_remove(&left.id);
            }
            ServerMessage::Round(round) => self.phase = Some(round.phase),
            ServerMessage::Died(died) if died.by != died.id => {
                if let Some(killer) = self.members.get_mut(&died.by) {
                    killer.kills = killer.kills.saturating_add(1);
                }
            }
            ServerMessage::Placed(placed) => {
                if let Some(member) = self.members.get_mut(&placed.id) {
                    (member.kills, member.is_out) = (placed.kills, placed.place > 1);
                }
            }
            _ => {}
        }
    }

    fn list(&self, is_bot: bool) -> Vec<Member> {
        let mut members: Vec<Member> = self.members.values().filter(|member| member.is_bot == is_bot).cloned().collect();
        members.sort_by(compare);
        members
    }

    /// Сколько людей вместе с самим игроком, без ботов.
    pub fn people(&self) -> usize {
        self.members.values().filter(|member| !member.is_bot).count()
    }

    pub fn table(&self) -> RosterTable {
        let people = RosterGroup { title: if self.is_battle { "Игроки" } else { "В городе" }, members: self.list(false) };
        let bots = RosterGroup { title: "Боты", members: self.list(true) };
        RosterTable {
            groups: [people, bots].into_iter().filter(|group| !group.members.is_empty()).collect(),
            is_scored: self.is_battle && self.phase.is_some_and(|phase| phase != Phase::Gathering),
        }
    }
}
