//! show <пара.json>: печатает фрагментный шейдер после перевода.
use translate::{Integers, Shared, translate};

fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).expect("show <пара.json>")).unwrap();
    let pair: serde_json::Value = serde_json::from_str(&text).unwrap();
    let program =
        translate(pair["vertex"].as_str().unwrap(), pair["fragment"].as_str().unwrap(), &Shared::new([]), &Integers::new()).unwrap();
    println!("{}", program.fragment);
}
