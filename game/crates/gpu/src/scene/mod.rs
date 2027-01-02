//! Из чего складывается картинка: сетки, геометрии, картинки, материалы и узлы сцены в одном хранилище [`Store`].

mod buffer;
mod geometry;
mod material;
mod node;
mod store;
mod target;
mod texture;
mod uniform;
mod view;

pub use buffer::{Buffer, Element, Numbers};
pub use geometry::{Attribute, DrawRange, Geometry, Group, WHOLE};
pub use material::{Blend, Blending, Material, Side};
pub use node::{Body, Node, Sight, StandIn};
pub use store::{GeometryKey, MaterialKey, NodeKey, Store, TargetKey, TextureKey};
pub use target::{DepthKind, RenderTarget, TargetOptions};
pub use texture::{MagFilter, MinFilter, PixelFormat, Pixels, Sampling, Shape, Texture, Wrap};
pub use uniform::{Uniform, UniformValue, Uniforms};
pub use view::View;

pub(crate) use buffer::{Arriving, BufferData};
pub(crate) use texture::{Role, expand_shorts};
