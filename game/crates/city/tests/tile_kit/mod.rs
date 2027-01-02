//! Ответы генератора в виде, в каком их отдавал старый воркер: те же поля, те же типы массивов, те же отпечатки.
#![allow(dead_code)]

use std::collections::BTreeMap;

use city::landmarks::statue_models::StatueModel;
use city::tiles::{BuildingTile, StreetTile, TileMesh, WallSet};
use shared::js::to_text;

/// Плитки эталонов в том порядке, в каком их строил старый воркер: маска земли зависит от всех прошлых рисунков.
pub fn golden_tiles() -> Vec<usize> {
    let centre = [2362, 2427, 2428, 2429, 2492];
    centre.into_iter().chain((0..16).map(|index| 97 + index * 401)).collect()
}

/// Остров из client/tests/city/worker.test.ts.
pub const ISLAND_TILE: usize = 2235;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Array { kind: &'static str, length: usize, bytes: Vec<u8> },
    Fields(BTreeMap<String, Value>),
    Text(String),
}

macro_rules! array_of {
    ($($name:ident = $kind:literal, $number:ty;)*) => {$(
        pub fn $name(values: impl IntoIterator<Item = $number>) -> Value {
            let bytes: Vec<u8> = values.into_iter().flat_map(<$number>::to_le_bytes).collect();
            Value::Array { kind: $kind, length: bytes.len() / size_of::<$number>(), bytes }
        }
    )*};
}

array_of! {
    signed_bytes = "Int8Array", i8;
    bytes = "Uint8Array", u8;
    signed_shorts = "Int16Array", i16;
    shorts = "Uint16Array", u16;
    words = "Uint32Array", u32;
    floats = "Float32Array", f32;
}

pub fn fields<const COUNT: usize>(list: [(&str, Value); COUNT]) -> Value {
    Value::Fields(list.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

pub fn number(value: impl Into<f64>) -> Value {
    Value::Text(to_text(value.into()))
}

pub fn count(value: usize) -> Value {
    number(value as f64)
}

pub fn null() -> Value {
    Value::Text("null".into())
}

/// Строки таблицы подряд в `Float32Array`.
pub fn rows<const WIDTH: usize>(rows: impl IntoIterator<Item = [f64; WIDTH]>) -> Value {
    floats(rows.into_iter().flatten().map(|value| value as f32))
}

pub fn mesh(mesh: &TileMesh) -> Value {
    let indices = mesh.indices.iter().copied();
    let mut entries = vec![
        ("positions", signed_shorts(mesh.positions.iter().copied())),
        ("normals", signed_bytes(mesh.normals.iter().copied())),
        ("colors", bytes(mesh.colors.iter().copied())),
        ("uvs", signed_shorts(mesh.uvs.iter().copied())),
        ("indices", if mesh.has_short_indices() { shorts(indices.map(|index| index as u16)) } else { words(indices) }),
    ];
    if let Some(split) = &mesh.split {
        entries.extend([("b", count(split.main_count)), ("blockStarts", words(split.block_starts)), ("top", number(split.top))]);
    }
    Value::Fields(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

pub fn mesh_or_null(part: &Option<TileMesh>) -> Value {
    part.as_ref().map_or_else(null, mesh)
}

fn walls(set: &WallSet) -> Value {
    fields([
        ("0", signed_shorts(set.positions.iter().copied())),
        ("1", shorts(set.heights.iter().copied())),
        ("2", bytes(set.colors.iter().copied())),
        ("3", bytes(set.params.iter().copied())),
    ])
}

pub fn building_answer(tile: &BuildingTile) -> Value {
    let caps = |range: &std::ops::Range<usize>| fields([("0", count(range.start)), ("1", count(range.end))]);
    fields([
        ("tileIndex", count(tile.tile)),
        ("kind", count(0)),
        ("originX", number(tile.origin[0])),
        ("originY", number(tile.origin[1])),
        ("top", number(tile.top)),
        ("walls", walls(&tile.walls)),
        ("corn", walls(&tile.cornices)),
        ("wallCount", count(tile.walls.count())),
        ("roofIndexCount", count(tile.building_index_count)),
        ("fullRangeEnd", count(tile.index_count)),
        ("roofIndexStart", count(tile.sizes.ground_details_end)),
        ("startWithoutTiny", count(tile.sizes.tiny_end)),
        ("startWithoutSmall", count(tile.sizes.small_end)),
        ("startWithoutMedium", count(tile.sizes.medium_end)),
        ("compactRangeStart", count(tile.sizes.coarse_start)),
        ("roofCapRange", tile.roof_caps.as_ref().map_or_else(null, caps)),
        ("roof", mesh_or_null(&tile.mesh)),
        ("land", mesh_or_null(&tile.land)),
        ("groundImage", shorts(tile.ground_image.iter().copied())),
        ("trees", rows(tile.plants.iter().map(|plant| [plant.x, plant.z, plant.height, plant.variant]))),
        ("chimneys", rows(tile.roof_items.iter().map(|item| [item.at[0], item.at[1], item.at[2], item.packed()]))),
        (
            "dormersAndAntennas",
            rows(tile.dormers.iter().map(|item| [item.at[0], item.at[1], item.at[2], item.angle, f64::from(u8::from(item.is_antenna))])),
        ),
        (
            "lamps",
            rows(tile.lamps.iter().map(|lamp| [lamp.at[0], lamp.at[1], lamp.at[2], lamp.packed_angle(), f64::from(lamp.kind as u8)])),
        ),
        (
            "parapets",
            rows(tile.parapets.iter().map(|part| {
                let ([ax, ay], [bx, by], [nx, ny]) = (part.from, part.to, part.normal);
                [ax, ay, bx, by, part.thickness, part.height, nx, ny]
            })),
        ),
        ("waterStairs", rows(tile.water_stairs.iter().map(|stairs| [stairs.at[0], stairs.at[1], stairs.normal[0], stairs.normal[1]]))),
        ("fences", rows(tile.fences.iter().map(|part| [part.from[0], part.from[1], part.to[0], part.to[1], part.top]))),
    ])
}

fn statue(model: &StatueModel) -> Value {
    fields([
        ("positions", floats(model.positions.iter().copied())),
        ("normals", floats(model.normals.iter().copied())),
        ("colors", floats(model.colors.iter().copied())),
        ("indices", words(model.indices.iter().copied())),
    ])
}

pub fn street_answer(tile: &StreetTile) -> Value {
    let statues =
        tile.statues().map_or_else(|| count(0), |models| fields([("stat", statue(&models.statue)), ("bust", statue(&models.bust))]));
    let models = tile.models.iter().map(|(model, items)| (model.name().to_string(), rows(items.iter().map(|item| item.packed()))));
    let yard_paths = tile.yard_paths.iter().flat_map(|path| {
        let head = [path.points.len() as f64 * 2.0, path.width];
        head.into_iter().chain(path.points.iter().copied().flatten())
    });
    let mut answer = vec![
        ("tileIndex", count(tile.tile)),
        ("kind", count(1)),
        ("originX", number(tile.origin[0])),
        ("originY", number(tile.origin[1])),
        ("ground", mesh_or_null(&tile.ground)),
        ("decals", mesh_or_null(&tile.decals)),
        ("snow", mesh_or_null(&tile.snow)),
        ("prop", mesh_or_null(&tile.solids)),
        ("solidCells", tile.solid_cells.as_ref().map_or_else(null, |cells| words(cells.iter().copied()))),
        ("inst", Value::Fields(models.collect())),
        ("park", rows(tile.parked_cars.iter().map(|car| [car.at[0], car.at[1], car.yaw, car.look]))),
        ("loose", rows(tile.loose.iter().map(|prop| [f64::from(prop.kind as u8), prop.at[0], prop.at[1], prop.yaw, prop.seed]))),
        ("seat", rows(tile.seats.iter().copied())),
        ("vases", rows(tile.vases.iter().copied())),
        ("yardPaths", floats(yard_paths.map(|value| value as f32))),
        ("facadeLights", rows(tile.lights.iter().map(|light| light.packed()))),
        ("statueGeometries", statues),
        ("groundImage", shorts(tile.ground_image.iter().copied())),
        ("grassMask", bytes(tile.grass_mask.iter().copied())),
    ];
    if let Some(signs) = &tile.signs {
        answer.extend([
            ("sign", mesh(&signs.mesh)),
            ("simg", shorts(signs.pixels.iter().copied())),
            ("signImageHeight", count(signs.image_height as usize)),
        ]);
    }
    Value::Fields(answer.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

fn print_into(context: &mut md5::Context, value: &Value) {
    match value {
        Value::Array { kind, length, bytes } => {
            context.consume(format!("{kind}{length}"));
            context.consume(bytes);
        }
        Value::Fields(entries) => {
            for (key, value) in entries {
                context.consume(key);
                print_into(context, value);
            }
        }
        Value::Text(text) => context.consume(text),
    }
}

/// Отпечаток каждого поля ответа, тот же, что в client/tests/support/worker-stand.ts.
pub fn prints(answer: &Value) -> BTreeMap<String, String> {
    let Value::Fields(entries) = answer else { return BTreeMap::new() };
    let print = |value: &Value| {
        let mut context = md5::Context::new();
        print_into(&mut context, value);
        format!("{:x}", context.finalize())[..12].to_string()
    };
    entries.iter().map(|(key, value)| (key.clone(), print(value))).collect()
}
