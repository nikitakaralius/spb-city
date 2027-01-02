//! Полигоны, дома, крыши и дороги, сетки памятников до раскладки по клеткам.

pub mod clip;
mod facade_grid;
pub mod mesh_processing;
mod outline;
mod polygons;
pub mod roads;
mod triangulation;
pub mod wall_colors;

pub use facade_grid::FacadeGrid;
pub use outline::is_inside_rings;
pub use polygons::{add_upward_triangle, fill_polygon};
pub use triangulation::triangulate;
