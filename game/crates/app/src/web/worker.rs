//! Та же игра внутри воркера: строит плитки и памятники и шлёт их странице.

use super::complain;
use super::listen::listen;
use canvas::Studio;
use city::tiles::CityGenerator;
use js_sys::{Array, Uint8Array};
use shared::city::City;
use shared::parcel::{BadParcel, pack, unpack};
use std::sync::Arc;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};
use wincode::{SchemaRead, SchemaWrite};
use world::office::{Abandoned, Done, Errand, Office};
use world::town::{BuiltTile, TileJob};

/// Просьба страницы.
#[derive(SchemaRead, SchemaWrite)]
pub enum Ask {
    Tile(TileJob),
    Errand(Errand),
}

/// Ответ воркера. На одну просьбу их бывает несколько, последний всегда `Free`.
#[derive(SchemaRead, SchemaWrite)]
pub enum Told {
    Tile(BuiltTile),
    Done(Done),
    /// Можно просить ещё.
    Free,
}

struct Desk {
    office: Office,
    generator: Option<CityGenerator>,
}

fn tell(told: &Told) -> Result<(), BadParcel> {
    let scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    let bytes = Uint8Array::from(pack(told)?.as_slice()).buffer();
    scope.post_message_with_transfer(&bytes, &Array::of1(&bytes)).expect("странице можно отдать байты");
    Ok(())
}

impl Desk {
    fn fulfil(&mut self, ask: Ask) -> Result<(), BadParcel> {
        match ask {
            Ask::Tile(job) => {
                let Self { generator, office } = self;
                let generator = generator.get_or_insert_with(|| office.generator());
                tell(&Told::Tile(BuiltTile::build(generator, job)))?;
            }
            Ask::Errand(errand) => {
                let mut failure = None;
                // если страница передумала, она закроет воркер сама
                let _ = self.office.carry_out(errand, &mut |done| {
                    tell(&Told::Done(done)).map_err(|error| {
                        failure = Some(error);
                        Abandoned
                    })
                });
                failure.map_or(Ok(()), Err)?;
            }
        }
        tell(&Told::Free)
    }
}

/// Открывает город и ждёт просьб.
pub fn serve(city: &[u8], routes: &[u8], is_mobile: bool) -> Result<(), String> {
    std::panic::set_hook(Box::new(|panic| complain(&format!("Воркер: {panic}"))));
    let city = City::open(city, routes).map_err(|error| format!("карта города не разобралась: {error:?}"))?;
    let mut desk = Desk { office: Office::new(Arc::new(city), Studio::new(), is_mobile), generator: None };
    let scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    listen(&scope, "message", move |event: MessageEvent| {
        let bytes = Uint8Array::new(&event.data()).to_vec();
        let done = unpack(&bytes).and_then(|ask| desk.fulfil(ask));
        if let Err(error) = done {
            // ошибка уйдёт странице, и она поднимет другого
            wasm_bindgen::throw_val(JsValue::from_str(&error.to_string()));
        }
    });
    tell(&Told::Free).map_err(|error| error.to_string())
}
