//! Что происходит с городом от выстрелов: полёт пули, попадания, пятна крови.

/// Земля и вода города. Места в осях города.
pub trait Terrain {
    /// Высота опоры под точкой. `below`: искать не выше этой высоты.
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64>;

    fn has_water(&self, x: f64, y: f64) -> bool;

    fn water_level(&self) -> f64;
}
