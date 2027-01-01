//! Кусок города, снятый из игры: вершины, текстуры, свет.

use glam::{DVec2, Vec3};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct Header {
    pub moods: Vec<Mood>,
    pub night: Night,
    pub maps: HashMap<String, Picture>,
    pub textures: Vec<Picture>,
    pub meshes: Vec<Mesh>,
    pub tiles: Vec<Tile>,
}

/// Время суток и погода: числа кадра, оттенки и облака, снятые из игры.
#[derive(Deserialize)]
pub struct Mood {
    pub name: String,
    pub frame: HashMap<String, Vec<f32>>,
    pub grade: Grade,
    pub maps: HashMap<String, Picture>,
}

impl Mood {
    pub fn number(&self, name: &str) -> f32 {
        self.frame.get(name).and_then(|values| values.first()).copied().unwrap_or(0.)
    }

    pub fn sun(&self) -> Vec3 {
        Vec3::from_slice(&self.frame["uSun"]).normalize()
    }

    pub fn is_winter(&self) -> bool {
        self.number("uWinter") > 0.4
    }
}

/// Пятна света по временам года и сами фонари.
#[derive(Deserialize)]
pub struct Night {
    pub summer: Piece,
    pub winter: Piece,
    pub lamps: Piece,
}

#[derive(Deserialize)]
pub struct Grade {
    pub exposure: f32,
    pub highlights: [f32; 3],
    pub shadows: [f32; 3],
    pub saturation: f32,
}

#[derive(Deserialize)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub layers: u32,
    #[serde(default)]
    pub format: Format,
    pub mips: Vec<Piece>,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Byte,
    Half,
}

/// Место массива в файле, в байтах.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub offset: usize,
    pub length: usize,
}

#[derive(Deserialize)]
pub struct Index {
    #[serde(flatten)]
    pub piece: Piece,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Wall,
    Cornice,
    Roof,
    Land,
    Chimneys,
    Short,
    Blocks,
    Props,
    Decal,
    Sign,
    Floor,
    Snow,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mesh {
    pub tile: u32,
    pub detail: bool,
    pub role: Role,
    pub origin: [f32; 3],
    pub scale: f32,
    pub atlas: [f32; 2],
    pub texture: usize,
    pub attributes: HashMap<String, Piece>,
    pub index: Index,
    /// последний каскад теней, куда попадает сетка, -1: не отбрасывает тень
    pub casts_in: i32,
    pub end: Option<u32>,
    pub mid: u32,
    pub far: u32,
    pub merged: Option<u32>,
    pub can_merge: bool,
    pub blocks: Option<Vec<u32>>,
    pub top: Option<f32>,
    pub visible: f32,
}

#[derive(Deserialize)]
pub struct Tile {
    pub index: u32,
    pub detail: bool,
    /// юго-западный угол в метрах города
    pub x: f64,
    pub y: f64,
    /// середина x, y, z и половина высоты
    #[serde(rename = "box")]
    pub bounds: [f32; 4],
}

impl Tile {
    pub const SIDE: f64 = 500.;

    pub fn center(&self) -> DVec2 {
        DVec2::new(self.x + Self::SIDE / 2., self.y + Self::SIDE / 2.)
    }
}

pub struct City {
    pub header: Header,
    bytes: Vec<u8>,
    start: usize,
}

impl City {
    pub fn read(bytes: Vec<u8>) -> Result<Self, String> {
        let length = bytes.first_chunk::<4>().map(|length| u32::from_le_bytes(*length) as usize).ok_or("файл города пуст")?;
        let text = bytes.get(4..4 + length).ok_or("файл города обрезан")?;
        let header = serde_json::from_slice(text).map_err(|error| format!("файл города испорчен: {error}"))?;
        Ok(Self { header, bytes, start: 4 + length })
    }

    pub fn bytes(&self, piece: Piece) -> &[u8] {
        &self.bytes[self.start + piece.offset..][..piece.length]
    }

    pub fn indices(&self, index: &Index) -> Vec<u32> {
        let bytes = self.bytes(index.piece);
        if index.kind == "Uint32Array" {
            bytes.as_chunks::<4>().0.iter().map(|part| u32::from_le_bytes(*part)).collect()
        } else {
            bytes.as_chunks::<2>().0.iter().map(|part| u16::from_le_bytes(*part).into()).collect()
        }
    }

    /// Список четвёрок чисел.
    pub fn rows(&self, piece: Piece) -> Vec<[f32; 4]> {
        let numbers: Vec<f32> = self.bytes(piece).as_chunks::<4>().0.iter().map(|part| f32::from_le_bytes(*part)).collect();
        numbers.as_chunks::<4>().0.to_vec()
    }
}
