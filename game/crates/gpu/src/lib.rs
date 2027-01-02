//! Сцена и видеокарта: что рисовать, чем и как.
//!
//! - [`scene`]: сетки, картинки, материалы и узлы в хранилище [`scene::Store`], адресуются ключами;
//! - [`draw`]: [`draw::Renderer`] рисует сцену или список узлов в картинку или на экран;
//! - [`wgsl`]: собирает пары шейдеров игры, [`shaders`]: их тексты;
//! - [`device`]: сама видеокарта, соседям обычно не нужна.
//!
//! ```no_run
//! use gpu::draw::Renderer;
//! use gpu::scene::{Attribute, Geometry, Material, Node, Store, Uniform, Uniforms, View};
//! use shared::math::{Mat4, Vec3};
//!
//! # async fn example() -> Result<(), gpu::device::OpenError> {
//! const VERTEX: &str = "in position: vec3f;
//! uniform modelMatrix: mat4x4f;
//! uniform uVP: mat4x4f;
//! fn main() { clipPosition = uVP * modelMatrix * vec4f(position, 1); }";
//! const FRAGMENT: &str = "uniform uTint: vec3f;
//! out color: vec4f;
//! fn main() { color = vec4f(uTint, 1); }";
//!
//! // общие значения одни на все шейдеры: поменял в одном месте, увидели все
//! let view = View::perspective(60., 1.5, 0.1, 1000., Mat4::translation(0., 0., 5.));
//! let shared = Uniforms::new().with("uVP", view.to_screen()).with("uCam", view.world.position());
//!
//! let mut store = Store::new();
//! let scene = store.add_node(Node::scene());
//! let corners = vec![-1f32, 0., 0., 1., 0., 0., 0., 1., 0.];
//! let triangle = store.add_geometry(Geometry::new().with("position", Attribute::vertices(corners, 3)));
//! let tint = Uniform::new(Vec3::new(1., 0.5, 0.));
//! let paint = Material::new(VERTEX, FRAGMENT).with_uniforms(Uniforms::new().with_shared("uTint", &tint));
//! let paint = store.add_material(paint);
//! let mesh = store.add_child(scene, Node::mesh(triangle, paint));
//!
//! let mut renderer = Renderer::headless(600, 400, &shared).await?;
//! store[mesh].position.x = 1.;
//! tint.set(Vec3::new(0., 1., 0.));
//! renderer.clear();
//! renderer.render(&mut store, scene, &view);
//! renderer.finish();
//! # Ok(())
//! # }
//! ```
//!
//! Что стоит знать:
//! - глубина кадра хранится наоборот (`depth32float`, 1 у глаз), но материалам это не видно: сравнения и сдвиги
//!   пишут как для обычной, рендер переворачивает их сам. Проекции пишут как в WebGL, от -1 до 1;
//! - `uVP` и `uCam` среди общих значений рендер узнаёт по имени: из них считается место на экране от камеры;
//! - `Renderer::sort_objects = false` рисует узлы как лежат и не ждёт сборки конвейеров: чего ещё нет, то
//!   пропускается или рисуется упрощённым материалом из `Node::stand_in`;
//! - кадр уходит в видеокарту по `Renderer::finish`, удалённое из хранилища освобождается само.

pub mod device;
pub mod draw;
pub mod scene;
pub mod shaders;
pub mod wgsl;

pub use wgpu::{BlendFactor, BlendOperation, CompareFunction, SurfaceTarget, TextureFormat};
