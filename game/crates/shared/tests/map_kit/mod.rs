//! Общее для сверок карты: настоящий город и отпечатки старой игры.
#![allow(dead_code)]

use std::collections::BTreeMap;

use shared::city::City;
use shared::digest::Digest;

pub fn client_file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Город без последних правок домов, как его отдаёт старый `decodeCity`.
pub fn decoded_city() -> City {
    City::decode(&client_file("city.bin"), &client_file("roads/routes.json")).unwrap()
}

pub fn assert_print(reference: &str, name: &str, run: impl FnOnce(&mut Digest)) {
    let prints: BTreeMap<String, String> = serde_json::from_str(reference).unwrap();
    let mut digest = Digest::new();
    run(&mut digest);
    assert_eq!(digest.hex(), prints[name], "{name}");
}

pub fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}
