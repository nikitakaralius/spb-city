//! Сборка сеток: бруски, тела вращения, трубы, арки, надписи, лепнина.

mod builder;
mod lettering;
mod mesh;
mod packed;
mod prop_shape;
mod relief;
mod shapes;
mod trim;

pub use builder::{LatticePanel, LatticePanelDrawer, MeshBuilder};
pub use mesh::{BuiltMesh, Mesh, MeshSettings, Rgb};
pub use packed::{
    CHUNKED_MAGIC, CompressedMesh, DRAWN_ORIGIN_Y, DRAWN_UNIT_SIZE, DRAWN_VERTEX_LIMIT, InflateError, MeshColumn, PackedIndices,
    PackedMesh, SIMPLIFY_TOLERANCES, inflate, mesh_column_layout, shuffle_mesh_bytes, view_mesh_buffer,
};
pub use prop_shape::{Loft, PropMesh};
pub use relief::{GILT_COLOR, Medallion, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
pub use shapes::{ArchOptions, HullOptions, LatheOptions, LatheUv, OnionOptions, TubeOptions};
pub use trim::FacadeTrim;
