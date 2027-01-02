//! Бинарный пакет `city.bin`: заголовок, потоки чисел переменной длины, колонки и списки строк.

use std::collections::HashMap;

use serde::Deserialize;

/// Пакет повреждён или это не он.
#[derive(Debug)]
pub struct BadPack(pub String);

impl std::fmt::Display for BadPack {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "карта города не читается: {}", self.0)
    }
}

impl std::error::Error for BadPack {}

/// Начало, длина в байтах, сколько чисел.
type StreamPlace = (usize, usize, usize);

#[derive(Deserialize)]
pub(super) struct Header {
    s: HashMap<String, StreamPlace>,
    pub pal: Vec<[f64; 3]>,
    #[serde(rename = "nb")]
    pub buildings: usize,
    #[serde(rename = "npas")]
    pub passages: usize,
    #[serde(rename = "narch")]
    pub arches: usize,
    #[serde(rename = "nbn")]
    pub building_names: usize,
    #[serde(rename = "npoi")]
    pub points_of_interest: usize,
    #[serde(rename = "wl")]
    pub water_lines: usize,
    pub roads: usize,
    pub paths: usize,
    pub tram: usize,
    pub rail: usize,
    #[serde(rename = "nd")]
    pub street_nodes: usize,
    #[serde(rename = "wt")]
    pub water_tiles: usize,
    #[serde(rename = "gt")]
    pub green_tiles: usize,
}

pub(super) struct Pack<'a> {
    pub header: Header,
    body: &'a [u8],
}

impl<'a> Pack<'a> {
    pub fn open(bytes: &'a [u8]) -> Result<Self, BadPack> {
        let length = bytes.first_chunk::<4>().map(|head| u32::from_le_bytes(*head) as usize);
        let length = length.ok_or_else(|| BadPack("файл пуст".into()))?;
        let header = bytes.get(4..4 + length).ok_or_else(|| BadPack("заголовок оборван".into()))?;
        let header: Header = serde_json::from_slice(header).map_err(|error| BadPack(error.to_string()))?;
        let pack = Self { header, body: &bytes[4 + length..] };
        for key in STREAMS {
            let &(start, size, _) = pack.header.s.get(key).ok_or_else(|| BadPack(format!("нет части {key}")))?;
            if start + size > pack.body.len() {
                return Err(BadPack(format!("часть {key} оборвана")));
            }
        }
        Ok(pack)
    }

    pub fn stream(&self, key: &str) -> Stream<'a> {
        let (start, size, count) = self.header.s[key];
        Stream { bytes: self.body[start..start + size].iter(), count }
    }

    pub fn column<Cell: TryFrom<u64> + Default>(&self, key: &str) -> Vec<Cell> {
        let mut stream = self.stream(key);
        (0..stream.count).map(|_| Cell::try_from(stream.unsigned()).unwrap_or_default()).collect()
    }

    pub fn lines(&self, key: &str) -> Vec<String> {
        let (start, size, _) = self.header.s[key];
        String::from_utf8_lossy(&self.body[start..start + size]).split('\n').map(String::from).collect()
    }
}

const STREAMS: [&str; 32] = [
    "b_xy0", "b_n", "b_d", "b_h", "b_mh", "b_st", "b_bc", "b_rc", "b_rs", "b_rh", "b_fl", "b_street", "b_tile", "b_arch", "b_pas",
    "b_bname", "g_rd", "g_rp", "g_rz", "g_pt", "g_pp", "g_wt", "g_wp", "g_gt", "g_gp", "g_tr", "g_rl", "g_nd", "g_wl", "poi", "pnames",
    "names",
];

pub(super) struct Stream<'a> {
    bytes: std::slice::Iter<'a, u8>,
    pub count: usize,
}

impl Stream<'_> {
    pub fn unsigned(&mut self) -> u64 {
        let (mut value, mut shift) = (0, 0);
        for &byte in self.bytes.by_ref() {
            value |= u64::from(byte & 127) << shift;
            shift += 7;
            if byte < 128 {
                break;
            }
        }
        value
    }

    pub fn size(&mut self) -> usize {
        self.unsigned() as usize
    }

    pub fn signed(&mut self) -> i64 {
        unzigzag(self.unsigned())
    }
}

/// Чётные числа это плюс, нечётные минус.
pub(super) fn unzigzag(raw: u64) -> i64 {
    if raw & 1 == 1 { -(raw.div_ceil(2) as i64) } else { (raw / 2) as i64 }
}

/// Точка, которую поток двигает приращениями.
#[derive(Default)]
pub(super) struct Pen {
    x: i64,
    y: i64,
}

impl Pen {
    pub fn step(&mut self, stream: &mut Stream<'_>) -> [f64; 2] {
        self.x += stream.signed();
        self.y += stream.signed();
        [self.x as f64, self.y as f64]
    }
}
