use std::sync::Arc;

use shared::js;
use shared::math::{Vec3, length3};

/// Каким звуком отзывается удар.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knock {
    Metal,
    Plastic,
    Glass,
    Cardboard,
    Ball,
    Snow,
}

/// Коробка внутри тела: середина и половины сторон.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyBox {
    pub center: Vec3,
    pub half: Vec3,
}

/// Точка, которой тело касается других.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPoint {
    pub at: Vec3,
    pub radius: f64,
}

/// Кольцо цилиндра: высота и радиус.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub height: f64,
    pub radius: f64,
}

/// Описание тела: по нему [`BodyType::new`] считает инерцию и размах.
#[derive(Clone, Debug)]
pub struct BodySpec {
    pub mass: f64,
    pub size: [f64; 3],
    pub is_ball: bool,
    pub boxes: Vec<BodyBox>,
    pub points: Vec<TouchPoint>,
    pub rings: Vec<Ring>,
    pub restitution: f64,
    pub friction: f64,
    pub buoyancy: f64,
    pub angular_damping: f64,
    pub knock: Option<Knock>,
    pub is_windblown: bool,
}

impl BodySpec {
    pub fn new(mass: f64, size: [f64; 3]) -> Self {
        Self {
            mass,
            size,
            is_ball: false,
            boxes: Vec::new(),
            points: Vec::new(),
            rings: Vec::new(),
            restitution: 0.2,
            friction: 0.6,
            buoyancy: 1.8,
            angular_damping: 0.6,
            knock: None,
            is_windblown: false,
        }
    }

    pub fn ball(mass: f64, diameter: f64) -> Self {
        Self { is_ball: true, ..Self::new(mass, [diameter; 3]) }
    }

    /// Коробка с чуть скруглёнными углами.
    pub fn cuboid(mass: f64, [width, height, depth]: [f64; 3]) -> Self {
        let corner = width.min(height).min(depth) * 0.12;
        let half = [width, height, depth].map(|side| side / 2.0 - corner);
        let points = (0..8)
            .map(|index| {
                let side = |bit: usize, half: f64| if index & bit == 0 { -half } else { half };
                TouchPoint { at: Vec3::new(side(4, half[0]), side(2, half[1]), side(1, half[2])), radius: corner }
            })
            .collect();
        let boxes = vec![BodyBox { center: Vec3::ZERO, half: Vec3::new(width / 2.0, height / 2.0, depth / 2.0) }];
        Self { boxes, points, ..Self::new(mass, [width, height, depth]) }
    }

    /// Цилиндр или усечённый конус.
    pub fn cylinder(mass: f64, bottom: f64, top: f64, height: f64) -> Self {
        const RIM: f64 = 0.012;
        let points = (0..4)
            .flat_map(|side| {
                #[allow(clippy::approx_constant, reason = "от точного числа сдвинутся точки касания")]
                let angle = f64::from(side) / 4.0 * 6.2832;
                let (cos, sin) = (js::cos(angle), js::sin(angle));
                [(bottom, -height / 2.0 + RIM), (top, height / 2.0 - RIM)]
                    .map(|(radius, y)| TouchPoint { at: Vec3::new(cos * (radius - RIM), y, sin * (radius - RIM)), radius: RIM })
            })
            .collect();
        let half = (bottom + top) * 0.44;
        let width = (bottom + top) * 0.95;
        Self {
            boxes: vec![BodyBox { center: Vec3::ZERO, half: Vec3::new(half, height / 2.0, half) }],
            rings: vec![Ring { height: -height / 2.0, radius: bottom }, Ring { height: height / 2.0, radius: top }],
            points,
            ..Self::new(mass, [width, height, width])
        }
    }
}

/// Готовый тип тела.
#[derive(Clone, Debug)]
pub struct BodyType {
    pub spec: BodySpec,
    pub inverse_inertia: [f64; 3],
    pub bounding_radius: f64,
}

impl BodyType {
    pub fn new(mut spec: BodySpec) -> Arc<Self> {
        let [width, height, depth] = spec.size;
        let mass = spec.mass;
        let inverse_inertia = if spec.is_ball {
            [1.0 / (0.4 * mass * width * width / 4.0); 3]
        } else {
            [
                12.0 / (mass * (height * height + depth * depth)),
                12.0 / (mass * (width * width + depth * depth)),
                12.0 / (mass * (width * width + height * height)),
            ]
        };
        let mut bounding_radius: f64 = if spec.is_ball { width / 2.0 } else { 0.0 };
        for TouchPoint { at, radius } in &spec.points {
            bounding_radius = bounding_radius.max(length3(at.x, at.y, at.z) + radius);
        }
        for ring in &spec.rings {
            bounding_radius = bounding_radius.max(length3(ring.height, ring.radius, 0.0));
        }
        if spec.is_ball {
            spec.points = vec![TouchPoint { at: Vec3::ZERO, radius: width / 2.0 }];
        }
        Arc::new(Self { spec, inverse_inertia, bounding_radius })
    }
}

impl std::ops::Deref for BodyType {
    type Target = BodySpec;

    fn deref(&self) -> &BodySpec {
        &self.spec
    }
}

/// Стена рядом с телом, отрезок в плане: x и z двух концов.
pub type Wall = [f64; 4];

/// Парапет рядом с телом: отрезок, толщина и высота верха.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parapet {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub thickness: f64,
    pub top: f64,
}

/// Край тротуара: за линией `normal · место = offset` опора уже на высоте `height`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sidewalk {
    pub normal: [f64; 2],
    pub offset: f64,
    pub height: f64,
}

/// Что окружает тело. Собирается заново, когда тело сдвинулось.
#[derive(Clone, Debug)]
pub struct Surroundings {
    pub walls: Vec<Wall>,
    pub parapets: Vec<Parapet>,
    pub ground: f64,
    pub sidewalk: Option<Sidewalk>,
    pub is_over_water: bool,
}

impl Default for Surroundings {
    fn default() -> Self {
        Self { walls: Vec::new(), parapets: Vec::new(), ground: 0.15, sidewalk: None, is_over_water: false }
    }
}

/// Поворот и место, между двумя такими кадр рисует тело плавно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyPose {
    pub place: Vec3,
    /// кватернион x, y, z, w
    pub turn: [f64; 4],
}

/// Твёрдое тело. Оси сцены: x на восток, y вверх, z на юг.
#[derive(Clone, Debug)]
pub struct RigidBody {
    pub kind: Arc<BodyType>,
    pub place: Vec3,
    pub turn: [f64; 4],
    pub velocity: Vec3,
    pub spin: Vec3,
    /// живёт один подшаг: раздвигает тела и в движение не переходит
    pub(super) push_velocity: Vec3,
    pub(super) push_spin: Vec3,
    pub previous: BodyPose,
    /// поворот матрицей по строкам
    pub rotation: [f64; 9],
    pub(super) world_inertia: [f64; 6],
    pub(super) inverse_mass: f64,
    pub is_present: bool,
    pub is_awake: bool,
    pub still_time: f64,
    pub is_shattered: bool,
    pub(super) is_wet: bool,
    /// секунд с тех пор, как поставили, без сна
    pub age: f64,
    /// тела одной группы друг друга не касаются, 0 это без группы
    pub collision_group: u32,
    pub around: Surroundings,
    /// где собрано окружение; None: собрать заново
    pub(super) surveyed: Option<[f64; 2]>,
}

/// Девять чисел поворота по строкам.
pub fn rotation_of([qx, qy, qz, qw]: [f64; 4]) -> [f64; 9] {
    [
        1.0 - 2.0 * (qy * qy + qz * qz),
        2.0 * (qx * qy - qz * qw),
        2.0 * (qx * qz + qy * qw),
        2.0 * (qx * qy + qz * qw),
        1.0 - 2.0 * (qx * qx + qz * qz),
        2.0 * (qy * qz - qx * qw),
        2.0 * (qx * qz - qy * qw),
        2.0 * (qy * qz + qx * qw),
        1.0 - 2.0 * (qx * qx + qy * qy),
    ]
}

impl RigidBody {
    pub fn new(kind: Arc<BodyType>) -> Self {
        let turn = [0.0, 0.0, 0.0, 1.0];
        let mut body = Self {
            inverse_mass: 1.0 / kind.mass,
            kind,
            place: Vec3::ZERO,
            turn,
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
            push_velocity: Vec3::ZERO,
            push_spin: Vec3::ZERO,
            previous: BodyPose { place: Vec3::ZERO, turn },
            rotation: [0.0; 9],
            world_inertia: [0.0; 6],
            is_present: false,
            is_awake: false,
            still_time: 0.0,
            is_shattered: false,
            is_wet: false,
            age: 0.0,
            collision_group: 0,
            around: Surroundings::default(),
            surveyed: None,
        };
        body.update_rotation();
        body
    }

    pub(super) fn update_rotation(&mut self) {
        self.rotation = rotation_of(self.turn);
        let r = &self.rotation;
        let [ix, iy, iz] = self.kind.inverse_inertia;
        let entry = |a: usize, b: usize| r[a] * r[b] * ix + r[a + 1] * r[b + 1] * iy + r[a + 2] * r[b + 2] * iz;
        self.world_inertia = [entry(0, 0), entry(0, 3), entry(0, 6), entry(3, 3), entry(3, 6), entry(6, 6)];
    }

    /// Поворачивает тело: курс, наклон вперёд и набок.
    pub fn face(&mut self, heading: f64, pitch: f64, roll: f64) -> &mut Self {
        let [(sh, ch), (sp, cp), (sr, cr)] = [heading, pitch, roll].map(|angle| (js::sin(angle / 2.0), js::cos(angle / 2.0)));
        self.turn = [ch * sp * cr + sh * cp * sr, sh * cp * cr - ch * sp * sr, ch * cp * sr - sh * sp * cr, ch * cp * cr + sh * sp * sr];
        self.update_rotation();
        self
    }

    /// Ставит тело на место, скорость пропадает.
    pub fn put(&mut self, x: f64, y: f64, z: f64) -> &mut Self {
        self.place = Vec3::new(x, y, z);
        self.remember_pose();
        self.velocity = Vec3::ZERO;
        self.spin = Vec3::ZERO;
        self.survey_again();
        self.is_wet = false;
        self.age = 0.0;
        self
    }

    /// Окружение соберётся на следующем шаге.
    pub fn survey_again(&mut self) {
        self.surveyed = None;
    }

    pub(super) fn remember_pose(&mut self) {
        self.previous = BodyPose { place: self.place, turn: self.turn };
    }

    pub fn wake(&mut self) {
        if self.is_awake {
            self.still_time = self.still_time.min(0.3);
        } else {
            self.is_awake = true;
            self.still_time = 0.0;
            self.survey_again();
        }
    }

    /// Двигается ли тело сейчас: оно есть и не спит.
    pub fn is_active(&self) -> bool {
        self.is_present && self.is_awake
    }

    /// Толчок в точке `at` от середины тела.
    pub fn apply_impulse(&mut self, impulse: Vec3, at: Vec3) {
        self.wake();
        self.velocity += impulse * self.inverse_mass;
        self.spin += self.resist(at.cross(impulse));
    }

    /// Вращение, которое даёт момент.
    pub(super) fn resist(&self, torque: Vec3) -> Vec3 {
        let i = &self.world_inertia;
        Vec3::new(
            i[0] * torque.x + i[1] * torque.y + i[2] * torque.z,
            i[1] * torque.x + i[3] * torque.y + i[4] * torque.z,
            i[2] * torque.x + i[4] * torque.y + i[5] * torque.z,
        )
    }

    /// Из осей тела в оси сцены, без места.
    pub fn turned(&self, local: Vec3) -> Vec3 {
        let r = &self.rotation;
        Vec3::new(
            r[0] * local.x + r[1] * local.y + r[2] * local.z,
            r[3] * local.x + r[4] * local.y + r[5] * local.z,
            r[6] * local.x + r[7] * local.y + r[8] * local.z,
        )
    }

    /// Из осей сцены в оси тела, без места.
    pub fn unturned(&self, world: Vec3) -> Vec3 {
        let r = &self.rotation;
        Vec3::new(
            r[0] * world.x + r[3] * world.y + r[6] * world.z,
            r[1] * world.x + r[4] * world.y + r[7] * world.z,
            r[2] * world.x + r[5] * world.y + r[8] * world.z,
        )
    }

    /// Точка тела в сцене.
    pub fn to_world(&self, local: Vec3) -> Vec3 {
        let r = &self.rotation;
        Vec3::new(
            self.place.x + r[0] * local.x + r[1] * local.y + r[2] * local.z,
            self.place.y + r[3] * local.x + r[4] * local.y + r[5] * local.z,
            self.place.z + r[6] * local.x + r[7] * local.y + r[8] * local.z,
        )
    }

    /// Куда смотрит верх тела.
    pub fn up(&self) -> Vec3 {
        Vec3::new(self.rotation[1], self.rotation[4], self.rotation[7])
    }
}
