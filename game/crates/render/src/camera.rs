use gpu::scene::View;
use shared::math::{Depth, Euler, EulerOrder, Mat4, Quat, Vec3};

/// Чем камера смотрит.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lens {
    /// fov: угол по высоте, в градусах; aspect: ширина к высоте
    Perspective { fov: f64, aspect: f64 },
    /// левый, правый, верхний и нижний край, м
    Flat { sides: [f64; 4] },
}

/// Камера прохода. После правки места или объектива зовут `update`.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub position: Vec3,
    pub lens: Lens,
    pub near: f64,
    pub far: f64,
    angles: Euler,
    turn: Quat,
    /// место в мире и обратно
    pub world: Mat4,
    pub world_inverse: Mat4,
    /// сглаживание сдвигает её на долю точки и возвращает назад
    pub projection: Mat4,
}

/// Место без масштаба. Он и так единица с точностью до округления, но старая игра убирала и это.
fn without_scale(world: &Mat4) -> Mat4 {
    let (position, turn, scale) = world.decompose();
    if scale == Vec3::ONE { *world } else { Mat4::compose(position, turn, Vec3::ONE) }
}

impl Camera {
    pub fn new(lens: Lens, near: f64, far: f64) -> Self {
        let mut camera = Self {
            position: Vec3::ZERO,
            lens,
            near,
            far,
            angles: Euler::new(0., 0., 0., EulerOrder::YXZ),
            turn: Quat::IDENTITY,
            world: Mat4::IDENTITY,
            world_inverse: Mat4::IDENTITY,
            projection: Mat4::IDENTITY,
        };
        camera.update();
        camera
    }

    /// Камера игрока.
    pub fn player() -> Self {
        Self::new(Lens::Perspective { fov: 68., aspect: 1. }, 0.2, 30000.)
    }

    /// Угол обзора; у плоской камеры ноль.
    pub fn fov(&self) -> f64 {
        match self.lens {
            Lens::Perspective { fov, .. } => fov,
            Lens::Flat { .. } => 0.,
        }
    }

    pub fn aspect(&self) -> f64 {
        match self.lens {
            Lens::Perspective { aspect, .. } => aspect,
            Lens::Flat { sides: [left, right, top, bottom] } => (right - left) / (top - bottom),
        }
    }

    pub fn set_fov(&mut self, value: f64) {
        if let Lens::Perspective { fov, .. } = &mut self.lens {
            *fov = value;
        }
    }

    pub fn set_aspect(&mut self, value: f64) {
        if let Lens::Perspective { aspect, .. } = &mut self.lens {
            *aspect = value;
        }
    }

    /// Наклон, поворот и крен, в радианах.
    pub fn angles(&self) -> [f64; 3] {
        [self.angles.x, self.angles.y, self.angles.z]
    }

    pub fn set_angles(&mut self, [pitch, yaw, roll]: [f64; 3]) {
        self.angles = Euler::new(pitch, yaw, roll, EulerOrder::YXZ);
        self.turn = Quat::from(self.angles);
    }

    pub fn turn(&self) -> Quat {
        self.turn
    }

    pub fn set_turn(&mut self, turn: Quat) {
        self.turn = turn;
        self.angles = Euler::from_quat(turn, EulerOrder::YXZ);
    }

    pub fn look_at(&mut self, target: Vec3, up: Vec3) {
        self.set_turn(Quat::from_matrix(&Mat4::look_at(self.position, target, up)));
    }

    /// Сдвигает и поворачивает в её собственных осях.
    pub fn move_by(&mut self, shift: Mat4) {
        let (position, turn, _) = (Mat4::compose(self.position, self.turn, Vec3::ONE) * shift).decompose();
        self.position = position;
        self.set_turn(turn);
    }

    pub fn update(&mut self) {
        self.update_place();
        self.update_projection();
    }

    pub fn update_place(&mut self) {
        self.world = Mat4::compose(self.position, self.turn, Vec3::ONE);
        self.world_inverse = match self.lens {
            Lens::Perspective { .. } => without_scale(&self.world).inverse(),
            Lens::Flat { .. } => self.world.inverse(),
        };
    }

    pub fn update_projection(&mut self) {
        self.projection = match self.lens {
            Lens::Perspective { fov, aspect } => View::perspective(fov, aspect, self.near, self.far, Mat4::IDENTITY).projection,
            Lens::Flat { sides } => Mat4::orthographic(sides, self.near, self.far, Depth::Symmetric),
        };
    }

    /// Из мира на экран.
    pub fn to_screen(&self) -> Mat4 {
        self.projection * self.world_inverse
    }

    pub fn view(&self) -> View {
        View { projection: self.projection, world: self.world, world_inverse: self.world_inverse, layers: 1 }
    }
}
