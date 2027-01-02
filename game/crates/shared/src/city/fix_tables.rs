//! Ручные правки карты, таблицы переведены из старой игры скриптом `game/tools/map-data.ts`.

use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BuildingFixes {
    /// Дома без стен: место первой точки и, если надо, высота низа.
    roof_base_buildings: Vec<Vec<f64>>,
    /// Сначала цвет, дальше места домов.
    painted_buildings: Vec<Vec<Vec<f64>>>,
    building_overrides: Vec<Vec<Value>>,
    pub building_passages: Vec<Vec<f64>>,
    pub removed_water_rings: Vec<[f64; 2]>,
}

pub(super) struct RoofBase {
    pub at: [f64; 2],
    pub base_quarters: Option<u16>,
}

pub(super) struct Painted {
    pub color: [f64; 3],
    pub spots: Vec<[f64; 2]>,
}

/// Правка одного дома, дом ищется по первой точке контура.
pub(super) struct BuildingOverride {
    pub at: [f64; 2],
    pub wall_color: Option<[f64; 3]>,
    /// Меньше нуля: опустить верх до низа, ноль: не менять.
    pub height: f64,
    pub style: Option<u8>,
    pub roof_color: Option<[f64; 3]>,
    pub is_flat_roof: bool,
    pub has_no_roof_details: bool,
}

pub(super) static FIXES: LazyLock<BuildingFixes> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/building-fixes.json")).expect("таблица правок домов"));

impl BuildingFixes {
    pub fn roof_bases(&self) -> Vec<RoofBase> {
        let base = |row: &Vec<f64>| RoofBase { at: [row[0], row[1]], base_quarters: row.get(2).map(|&quarters| quarters as u16) };
        self.roof_base_buildings.iter().map(base).collect()
    }

    pub fn painted(&self) -> Vec<Painted> {
        let paint = |rows: &Vec<Vec<f64>>| Painted {
            color: [rows[0][0], rows[0][1], rows[0][2]],
            spots: rows[1..].iter().map(|spot| [spot[0], spot[1]]).collect(),
        };
        self.painted_buildings.iter().map(paint).collect()
    }

    pub fn overrides(&self) -> Vec<BuildingOverride> {
        self.building_overrides.iter().map(|row| read_override(row)).collect()
    }
}

fn read_override(row: &[Value]) -> BuildingOverride {
    let number = |index: usize| row.get(index).and_then(Value::as_f64).unwrap_or(0.0);
    let color = |index: usize| {
        let parts = row.get(index)?.as_array()?;
        Some([parts[0].as_f64()?, parts[1].as_f64()?, parts[2].as_f64()?])
    };
    BuildingOverride {
        at: [number(0), number(1)],
        wall_color: color(2),
        height: number(3),
        style: row.get(4).and_then(Value::as_u64).map(|style| style as u8),
        roof_color: color(5),
        is_flat_roof: number(6) != 0.0,
        has_no_roof_details: number(7) != 0.0,
    }
}
