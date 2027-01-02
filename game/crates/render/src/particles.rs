use crate::materials::MaterialOptions;
use crate::scene::Scene;
use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, Node, NodeKey, Uniform, Uniforms};
use gpu::shaders::engine::page::render::shaders::{PARTICLE_FRAG, PARTICLE_VERT};
use shared::js;
use shared::math::Vec3;
use shared::random::Random;
use std::f64::consts::PI;

const LIMIT: usize = 420;

/// Пучок частиц.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub count: usize,
    pub place: Vec3,
    pub velocity: Vec3,
    /// разлёт в стороны, м/с
    pub spread: f64,
    pub size: f64,
    /// секунды
    pub life: f64,
    /// меньше 4: лёгкая пыль, она тормозит и растёт
    pub gravity: f64,
    pub color: [f64; 3],
    pub alpha: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Particle {
    velocity: [f32; 3],
    life: f32,
    gravity: f32,
    alpha: f32,
}

/// Расчёт частиц без видеокарты. Место с размером и цвет лежат подряд: так их и рисуют.
#[derive(Clone, Debug, Default)]
pub struct ParticleCloud {
    particles: Vec<Particle>,
    /// x, y, z, размер
    pub places: Vec<[f32; 4]>,
    pub colors: Vec<[f32; 4]>,
    /// всплески, от которых по воде ещё не пошли круги: место на карте и сила
    pub rings: Vec<[f64; 3]>,
}

fn round4(values: [f64; 4]) -> [f32; 4] {
    values.map(|v| v as f32)
}

impl ParticleCloud {
    pub fn count(&self) -> usize {
        self.particles.len()
    }

    /// Выпускает пучок. Когда место кончилось, новые заменяют случайные старые.
    pub fn emit(&mut self, puff: &Puff, random: &mut (impl Random + ?Sized)) {
        for _ in 0..puff.count {
            let slot = if self.count() < LIMIT {
                self.particles.push(Particle::default());
                self.places.push([0.; 4]);
                self.colors.push([0.; 4]);
                self.count() - 1
            } else {
                (random.unit() * LIMIT as f64) as usize
            };
            let speed = random.unit();
            let angle = random.unit() * 6.283;
            let vertical = random.unit() * 2. - 1.;
            let radial = (1. - vertical * vertical).sqrt() * puff.spread * speed;
            let Vec3 { x, y, z } = puff.place;
            self.places[slot] = round4([x, y, z, puff.size * (0.6 + random.unit() * 0.9)]);
            let [r, g, b] = puff.color;
            self.colors[slot] = round4([r, g, b, puff.alpha]);
            self.particles[slot] = Particle {
                velocity: [
                    puff.velocity.x * (0.6 + speed * 0.6) + js::cos(angle) * radial,
                    puff.velocity.y * (0.5 + speed * 0.7) + vertical * puff.spread * speed * 0.6,
                    puff.velocity.z * (0.6 + speed * 0.6) + js::sin(angle) * radial,
                ]
                .map(|v| v as f32),
                life: (puff.life * (0.6 + random.unit() * 0.7)) as f32,
                gravity: puff.gravity as f32,
                alpha: puff.alpha as f32,
            };
        }
    }

    /// Всплеск воды: капли вверх, капли в стороны и облачко.
    pub fn splash(&mut self, place: Vec3, strength: f64, random: &mut (impl Random + ?Sized)) {
        let power = strength.sqrt();
        let water = [0.82, 0.87, 0.9];
        let up = |y: f64| Vec3::new(0., y, 0.);
        let puffs = [
            Puff {
                count: (8. + strength * 16.) as usize,
                place,
                velocity: up(2.2 + 4.2 * power),
                spread: 0.7 + 1.1 * power,
                size: 0.05 + 0.03 * power,
                life: 0.9,
                gravity: 9.8,
                color: water,
                alpha: 0.85,
            },
            Puff {
                count: (6. + strength * 16.) as usize,
                place,
                velocity: up(1.3 + 1.8 * power),
                spread: 1.8 + 2.6 * power,
                size: 0.045,
                life: 0.7,
                gravity: 9.8,
                color: water,
                alpha: 0.8,
            },
            Puff {
                count: (3. + strength * 6.) as usize,
                place: place + up(0.1),
                velocity: up(0.7),
                spread: 0.7 + power,
                size: 0.3 + 0.3 * power,
                life: 0.7,
                gravity: 1.5,
                color: [0.8, 0.85, 0.88],
                alpha: 0.22,
            },
        ];
        puffs.iter().for_each(|puff| self.emit(puff, random));
        self.rings.push([place.x, -place.z, strength]);
    }

    /// floor: ниже этой высоты частицы гаснут.
    pub fn step(&mut self, dt: f64, floor: f64) {
        let mut at = 0;
        while at < self.count() {
            let particle = &mut self.particles[at];
            let life = f64::from(particle.life) - dt;
            particle.life = life as f32;
            if life <= 0. {
                self.particles.swap_remove(at);
                self.places.swap_remove(at);
                self.colors.swap_remove(at);
                continue;
            }
            let gravity = f64::from(particle.gravity);
            let is_dust = gravity < 4.;
            let damping = js::exp(-dt * if is_dust { 1.6 } else { 0.35 });
            let [x, y, z] = particle.velocity.map(f64::from);
            particle.velocity = [x * damping, y * damping - gravity * dt, z * damping].map(|v| v as f32);
            let place = &mut self.places[at];
            for (place, speed) in place.iter_mut().zip(particle.velocity) {
                *place = (f64::from(*place) + f64::from(speed) * dt) as f32;
            }
            if is_dust {
                place[3] = (f64::from(place[3]) + dt * 0.35) as f32;
            }
            self.colors[at][3] = (f64::from(particle.alpha) * js::min(1., f64::from(particle.life) * 3.5)) as f32;
            if f64::from(place[1]) < floor && particle.velocity[1] < 0. {
                particle.life = particle.life.min(0.03);
            }
            at += 1;
        }
    }
}

/// Точек кадра на метр в метре от глаза. height: высота кадра, fov: угол обзора в градусах.
pub fn point_scale(height: f64, fov: f64) -> f64 {
    height / (2. * js::tan((fov * PI) / 360.))
}

/// Частицы в сцене: брызги, искры, пыль. Рисуются точками.
#[derive(Debug)]
pub struct Particles {
    pub cloud: ParticleCloud,
    node: NodeKey,
    geometry: GeometryKey,
    places: Buffer,
    colors: Buffer,
    /// высота кадра в точках на метр в метре от глаза
    scale: Uniform,
}

impl Particles {
    pub fn new(scene: &mut Scene) -> Self {
        let places = Buffer::vertices(vec![0f32; LIMIT * 4], 4);
        let colors = Buffer::vertices(vec![0f32; LIMIT * 4], 4);
        let mut geometry = Geometry::new()
            .with("aX", Attribute::new(places.clone()))
            .with("aK", Attribute::new(colors.clone()))
            .with("position", Attribute::new(places.clone()));
        geometry.set_draw_range(0, 0);
        let geometry = scene.store.add_geometry(geometry);
        let scale = Uniform::new(900.);
        let options = MaterialOptions { is_transparent: true, depth_write: false, ..MaterialOptions::default() };
        let material = scene.create_material((PARTICLE_VERT, PARTICLE_FRAG), &Uniforms::new().with_shared("uPH", &scale), &options);
        let points = Node::points(geometry, material).with(|node| {
            node.is_culled = false;
            node.is_visible = false;
            node.render_order = 6.;
        });
        let node = scene.store.add_child(scene.extras, points);
        Self { cloud: ParticleCloud::default(), node, geometry, places, colors, scale }
    }

    /// height и fov: высота картинки и угол обзора.
    pub fn step(&mut self, scene: &mut Scene, dt: f64, height: f64, fov: f64, floor: f64) {
        self.scale.set(point_scale(height, fov));
        self.cloud.step(dt, floor);
        let count = self.cloud.count();
        scene.store[self.node].is_visible = count > 0;
        if count > 0 {
            scene.store[self.geometry].set_draw_range(0, count);
            self.places.write(0, self.cloud.places.as_flattened());
            self.colors.write(0, self.cloud.colors.as_flattened());
        }
    }
}
