//! Кадр: материалы, проходы, тени, небо, погода, вода, отражения, обработка и свет ночью.

// в игре оборот местами записан как 6.283, точная постоянная дала бы другие числа
#![allow(clippy::approx_constant)]

pub mod ambient_map;
pub mod camera;
pub mod camera_rig;
pub mod device;
pub mod far_ground;
pub mod film_look;
pub mod frame;
pub mod frame_view;
pub mod gpu_workshop;
pub mod grass;
pub mod instances;
pub mod landmarks;
pub mod material_bake;
pub mod materials;
pub mod meshes;
pub mod mirror;
pub mod new_year;
pub mod night;
pub mod occlusion;
pub mod outdoors;
pub mod particles;
pub mod pass;
pub mod patterns;
pub mod post;
pub mod quality;
pub mod scene;
pub mod screen_pass;
pub mod settings;
pub mod shadows;
pub mod shared_uniforms;
pub mod sight;
pub mod sky;
pub mod stage;
pub mod tiles;
pub mod time_of_day;
pub mod water;
pub mod weather;
mod workshop;

pub use workshop::Workshop;
