//! Значки оружия: те же контуры SVG, что в `client/src/weapon/icons.ts`.

use std::sync::LazyLock;

use super::names::WeaponName;

const SOURCE: &str = include_str!("../../../../../client/src/weapon/icons.ts");

static ICONS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let icon_of = |name: &WeaponName| {
        let start = SOURCE.split_once(&format!("\n  {}: '", name.key())).expect("у каждого оружия есть значок").1;
        start.split_once('\'').expect("значок в кавычках").0
    };
    WeaponName::ALL.iter().map(icon_of).collect()
});

/// Аптечка.
pub const MEDKIT: &str = r#"<svg viewBox="0 0 24 24"><path d="M9 3h6v6h6v6h-6v6H9v-6H3V9h6z"/></svg>"#;
/// Ключ: на оружие есть что повесить.
pub const WRENCH: &str = r#"<svg viewBox="0 0 24 24"><path d="M22.700 19l-9.100-9.100c.9-2.300.4-5-1.500-6.900-2-2-5-2.400-7.400-1.300L9 6 6 9 1.600 4.700C.4 7.100.9 10.100 2.900 12.100c1.900 1.900 4.600 2.400 6.900 1.500l9.100 9.100c.4.4 1 .4 1.400 0l2.300-2.300c.5-.4.5-1.100.1-1.400z"/></svg>"#;
/// Рюкзак со стрелкой внутрь: забрать всё.
pub const TAKE_ALL: &str = r#"<svg viewBox="0 0 24 24"><path d="M8 6V5a4 4 0 0 1 8 0v1a4 4 0 0 1 4 4v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-9a4 4 0 0 1 4-4zm2 0h4V5a2 2 0 0 0-4 0zm1 3v5H8.500l3.500 4 3.500-4H13V9z"/></svg>"#;
pub const CLOSE: &str = r#"<svg viewBox="0 0 24 24"><path d="M6.400 5 12 10.600 17.600 5 19 6.400 13.400 12l5.600 5.600-1.400 1.400L12 13.400 6.400 19 5 17.600 10.600 12 5 6.400z"/></svg>"#;

/// Силуэт оружия, страница SVG целиком.
pub fn icon(name: WeaponName) -> &'static str {
    ICONS[name as usize]
}
