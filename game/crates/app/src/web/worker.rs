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

/// За что воркер взялся: бригады дел не смешивают, а двух копий города ему не надо.
enum Desk {
    Office(Office),
    /// Город уже разложен по плиткам.
    Tiles(CityGenerator),
    /// Сюда воркер попадает, только если сломался посреди перехода.
    Closed,
}

fn tell(told: &Told) -> Result<(), BadParcel> {
    let scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    let bytes = Uint8Array::from(pack(told)?.as_slice()).buffer();
    scope.post_message_with_transfer(&bytes, &Array::of1(&bytes)).expect("странице можно отдать байты");
    Ok(())
}

impl Desk {
    fn generator(&mut self) -> &mut CityGenerator {
        if let Self::Office(_) = self
            && let Self::Office(office) = std::mem::replace(self, Self::Closed)
        {
            *self = Self::Tiles(office.into_generator());
        }
        let Self::Tiles(generator) = self else { panic!("воркер сломался раньше") };
        generator
    }

    fn fulfil(&mut self, ask: Ask) -> Result<(), BadParcel> {
        match ask {
            Ask::Tile(job) => tell(&Told::Tile(BuiltTile::build(self.generator(), job)))?,
            Ask::Errand(errand) => {
                let Self::Office(office) = self else { panic!("этот воркер строит плитки") };
                let mut failure = None;
                // если страница передумала, она закроет воркер сама
                let _ = office.carry_out(errand, &mut |done| {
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
pub fn serve(packed: Vec<u8>, routes: Vec<u8>, is_mobile: bool) -> Result<(), String> {
    std::panic::set_hook(Box::new(|panic| complain(&format!("Воркер: {panic}"))));
    let city = City::open(&packed, &routes).map_err(|error| format!("карта города не разобралась: {error:?}"));
    drop((packed, routes));
    let mut desk = Desk::Office(Office::new(Arc::new(city?), Studio::new(), is_mobile));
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
