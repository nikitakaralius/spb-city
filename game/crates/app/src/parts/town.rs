use crate::part::{Part, Setup};
use std::collections::HashMap;

/// Плитки города: дома, земля, улицы, деревья и фонари.
pub struct Town {
    /// газоны построенных плиток: бит на точку, 1024 на 1024
    pub lawns: HashMap<usize, Vec<u8>>,
}

impl Town {
    pub fn new(_setup: &mut Setup) -> Self {
        Self { lawns: HashMap::new() }
    }
}

impl Part for Town {}
