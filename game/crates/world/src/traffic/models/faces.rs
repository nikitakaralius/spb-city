//! Что крепят к кузову: фары, решётки, фонари, двери, молдинги, бамперы.

use std::f64::consts::PI;

use shared::js::{cos, min, pow, sin};
use shared::math::lerp;

use super::cabin::Screen;
use super::car_body::{CarBody, End, SIDES, look};
use super::kit::{CHROME, CLADDING, Color, Curve, Finish, GLASS_SEAL, SEAM, Sheet, SuperEllipsoid, UNDERBODY, blend, steps};

const HEADLIGHT: f64 = 0.93;
const TAILLIGHT: f64 = 0.96;
pub const GRILLE: f64 = 0.58;
const REFLECTOR_RED: Color = [0.4, 0.016, 0.012, 0.5];
const STOP_LAMP: Color = [0.4, 0.012, 0.01, 0.5];

/// Перед машины: места по ширине торца в долях, высоты в метрах.
pub struct FrontFace {
    /// От и до по ширине, нижний край у внутреннего и внешнего угла.
    pub lamp_x: [f64; 2],
    pub lamp_y: [f64; 2],
    pub lens: f64,
    /// Насколько фара ниже капота.
    pub top_gap: f64,
    pub grille: Grille,
    /// Полуширина, низ, верх.
    pub air_intake: [f64; 3],
    pub fog_light_x: [f64; 2],
    pub fog_light_y: [f64; 2],
    pub plate_y: f64,
    pub cladding_top: f64,
}

pub struct Grille {
    pub half_width: f64,
    pub y: [f64; 2],
    pub shine: f64,
    pub frame: Color,
}

/// Зад машины.
pub struct RearFace {
    pub lamp_x: [f64; 2],
    /// Нижний и верхний край фонаря по доле ширины.
    pub lamp_y: [fn(f64) -> f64; 2],
    pub glow: f64,
    pub plate_y: f64,
    pub trunk_edge: f64,
    pub trunk_seam_x: f64,
    /// Полуширина, низ, верх.
    pub trunk_handle: [f64; 3],
    pub reflector_y: f64,
    pub cladding_top: f64,
}

impl CarBody {
    pub fn add_front(&mut self, face: &FrontFace) {
        const FRONT: End = End::Front;
        let is_low = self.is_low();
        let [lamp_x0, lamp_x1] = face.lamp_x;
        let lamp_bottom = |x: f64| blend(face.lamp_y[0], face.lamp_y[1], x.abs(), face.lamp_x);
        for side in SIDES {
            if !is_low {
                self.end_panel(
                    FRONT,
                    [side * (lamp_x0 - 0.018), side * min(1.0, lamp_x1 + 0.012)],
                    |shape, x| [lamp_bottom(x) - 0.012, shape.end_top(FRONT, x) - face.top_gap + 0.004],
                    look(GLASS_SEAL, 0.003, 2),
                );
            }
            self.end_panel(
                FRONT,
                [side * lamp_x0, side * lamp_x1],
                |shape, x| [lamp_bottom(x), shape.end_top(FRONT, x) - face.top_gap],
                look(Finish::picture(HEADLIGHT, face.lens), 0.007, 3),
            );
        }
        let Grille { half_width, y: [y0, y1], shine, frame } = face.grille;
        if !is_low {
            self.end_panel(FRONT, [-half_width - 0.02, half_width + 0.02], |_, _| [y0 - 0.016, y1 + 0.016], look(frame, 0.004, 2));
        }
        self.end_panel(FRONT, [-half_width, half_width], |_, _| [y0, y1], look(Finish::picture(GRILLE, shine), 0.012, 5));
        let [half_width, y0, y1] = face.air_intake;
        self.end_panel(FRONT, [-half_width, half_width], |_, _| [y0, y1], look(Finish::picture(GRILLE, 0.1), 0.01, 4));
        if !is_low {
            self.add_fog_lights(face);
            self.add_hood_seams(face);
        }
        self.plate(FRONT, face.plate_y);
    }

    fn add_fog_lights(&mut self, face: &FrontFace) {
        let ([x0, x1], [y0, y1]) = (face.fog_light_x, face.fog_light_y);
        for side in SIDES {
            self.end_panel(
                End::Front,
                [side * x0, side * x1],
                |_, x| [y0, blend(y1 - 0.075, y1, x.abs(), [x0, x1])],
                look(GLASS_SEAL, 0.01, 4),
            );
            let center_x = self.shape.end(End::Front, lerp(x0, x1, 0.5), lerp(y0, y1, 0.4))[0];
            self.disc(End::Front, [side * center_x, lerp(y0, y1, 0.38)], 0.034, Finish::picture(HEADLIGHT, 0.9), 0.016);
        }
    }

    fn add_hood_seams(&mut self, face: &FrontFace) {
        self.end_panel(
            End::Front,
            [-0.92, 0.92],
            |shape, x| [shape.end_top(End::Front, x) - 0.012, shape.end_top(End::Front, x) - 0.003],
            look(SEAM, 0.004, 1),
        );
        let seam_y = face.lamp_y[1];
        for side in SIDES {
            let across = [side * min(0.985, face.lamp_x[1]), side];
            self.end_panel(End::Front, across, |_, _| [seam_y - 0.005, seam_y + 0.003], look(SEAM, 0.004, 1));
        }
        let floor = self.shape.spec.floor;
        self.end_panel(End::Front, [-0.985, 0.985], |_, _| [floor, face.cladding_top], look(CLADDING, 0.006, 4));
        let Self { model, shape, .. } = self;
        let half_width = 0.88 * shape.half_width_at(shape.z_front) * shape.top_width;
        let start = shape.spec.cab.hood_base[0] - 0.16;
        let along = steps(start, shape.z_front + 0.02, shape.detail.pick(8, 4, 1));
        for side in SIDES {
            let sheet = Sheet { us: &[-0.005, 0.005], vs: &along, finish: SEAM.into(), center: [0.0, 0.2, 1.0], inflate: 0.003 };
            model.sheet(sheet, |u, z| shape.top(z, side * (half_width * blend(1.03, 1.0, z, [start, shape.z_front]) + u)));
        }
    }

    pub fn add_rear(&mut self, face: &RearFace) {
        const REAR: End = End::Rear;
        let is_low = self.is_low();
        let ([x0, x1], [bottom, top]) = (face.lamp_x, face.lamp_y);
        for side in SIDES {
            if !is_low {
                self.end_panel(
                    REAR,
                    [side * (x0 - 0.015), side * min(1.0, x1 + 0.01)],
                    |_, x| [bottom(x.abs()) - 0.01, top(x.abs()) + 0.01],
                    look(GLASS_SEAL, 0.003, 2),
                );
            }
            let finish = Finish::picture(TAILLIGHT, face.glow);
            self.end_panel(REAR, [side * x0, side * x1], |_, x| [bottom(x.abs()), top(x.abs())], look(finish, 0.007, 3));
        }
        self.plate(REAR, face.plate_y);
        let floor = self.shape.spec.floor;
        if is_low {
            self.end_panel(REAR, [-0.98, 0.98], |_, _| [floor, face.cladding_top], look(CLADDING, 0.004, 2));
            return;
        }
        self.end_panel(REAR, [-0.985, 0.985], |_, _| [floor, face.cladding_top], look(CLADDING, 0.01, 5));
        let edge = face.trunk_edge;
        self.end_panel(REAR, [-1.0, 1.0], |_, _| [edge, edge + 0.008], look(SEAM, 0.004, 1));
        let heights = steps(edge, bottom(face.trunk_seam_x) - 0.01, 3);
        for side in SIDES {
            let sheet = Sheet { us: &[-0.004, 0.004], vs: &heights, finish: SEAM.into(), center: [0.0, 0.6, 0.0], inflate: 0.007 };
            self.model.sheet(sheet, |u, y| self.shape.end(REAR, side * face.trunk_seam_x + u * 0.8, y));
        }
        let [half_width, y0, y1] = face.trunk_handle;
        self.end_panel(REAR, [-half_width, half_width], |_, _| [y0, y1], look(GLASS_SEAL, 0.003, 2));
        for side in SIDES {
            let y = face.reflector_y;
            self.end_panel(REAR, [side * 0.6, side * 0.86], |_, _| [y, y + 0.035], look(REFLECTOR_RED, 0.009, 2));
        }
        for side in SIDES {
            let base = [side * 0.5, floor - 0.02, self.shape.z_rear - 0.28];
            self.model.cylinder(base, &[[0.03, 0.0], [0.03, 0.02]], UNDERBODY, 6);
        }
    }

    /// Швы дверей и ручки: передние швы прямые, задний может идти за аркой колеса.
    pub fn add_doors(&mut self, seams: &[f64], rear_seam: Option<&Curve>, handles: &[f64], belt: f64) {
        if self.is_low() {
            return;
        }
        let color = if self.shape.spec.has_chrome_handles { CHROME } else { self.paint() };
        for side in SIDES {
            for &seam in seams {
                self.plain_seam(side, seam);
            }
            if let Some(curve) = rear_seam {
                self.seam(side, |t| curve.at(t), SEAM);
            }
            for &z in handles {
                self.strip(side, [z - 0.005, z + 0.155], [belt - 0.028, belt + 0.034], CLADDING, 0.003, 1);
                if self.detail().pick(false, true, false) {
                    self.strip(side, [z, z + 0.165], [belt, belt + 0.026], color, 0.022, 1);
                } else {
                    let point = self.shape.side(z + 0.08, belt + 0.012);
                    self.model.super_ellipsoid(SuperEllipsoid {
                        center: [side * (point[0] + 0.022), point[1], z + 0.08],
                        radii: [0.012, 0.013, 0.098],
                        color,
                        segments: [8, 4],
                        exponent: 0.6,
                        shear: 0.0,
                    });
                }
            }
        }
    }

    pub fn add_antenna(&mut self, z: f64) {
        if !self.is_low() {
            self.model.super_ellipsoid(SuperEllipsoid {
                center: [0.0, self.cabin.roof_y(z) + 0.02, z],
                radii: [0.022, 0.035, 0.085],
                color: self.paint(),
                segments: [8, 4],
                exponent: 0.8,
                shear: -0.05,
            });
        }
    }

    pub fn add_roof_rails(&mut self, [from, to]: [f64; 2], x: f64, color: Color) {
        if self.is_low() {
            return;
        }
        let cabin = self.cabin;
        let roof = |z: f64| cabin.roof_y(z) - 0.004;
        for side in SIDES {
            let sheet = Sheet {
                us: &steps(from, to, 6),
                vs: &[0.0, PI / 2.0, PI],
                finish: color.into(),
                center: [side * x, 1.0, (from + to) / 2.0],
                inflate: 0.0,
            };
            self.model.sheet(sheet, |z, angle| {
                let rise = 0.012 * sin(((z - from) / (to - from)) * PI);
                [side * (x + cos(angle) * 0.018), roof(z) + 0.012 + sin(angle) * 0.026 + rise, z]
            });
            for z in [from + 0.05, (from + to) / 2.0, to - 0.05] {
                self.model.block([side * x, roof(z) - 0.02, z], [0.03, 0.05, 0.1], color);
            }
        }
    }

    /// Чёрный пластик по порогам и вокруг арок.
    pub fn add_cladding(&mut self, height: f64) {
        let axles = self.shape.spec.axles;
        for side in SIDES {
            let along = [axles[0] + self.shape.arch_radius, axles[1] - self.shape.arch_radius];
            self.strip(side, along, [0.0, height], CLADDING, 0.008, self.detail().pick(6, 3, 1));
            for &axle in axles {
                self.arch_trim(side, axle, [-0.002, 0.06], CLADDING, 0.009);
            }
        }
    }

    /// Козырёк над задним стеклом со стоп-сигналом.
    pub fn add_spoiler(&mut self, extent: f64) {
        let [roof_z, roof_y] = self.shape.spec.cab.roof_rear;
        let columns = steps(-0.93, 0.93, self.detail().pick(8, 4, 8));
        let cabin = self.cabin;
        let edge = |x: f64| cabin.screen(Screen::Rear, x, 1.0);
        let sheet = |vs, center| Sheet { us: &columns, vs, finish: self.shape.spec.paint.into(), center, inflate: 0.0 };
        let upper = sheet(&[0.0, 0.5, 1.0], [0.0, 1.0, 0.0]);
        let lower = sheet(&[0.0, 1.0], [0.0, 2.0, 0.0]);
        self.model.sheet(upper, |x, t| {
            let point = edge(x);
            [point[0], point[1] + 0.006 - 0.03 * t * t, point[2] + 0.05 - 0.13 * t - extent * t * (1.0 - x * x)]
        });
        self.model.sheet(lower, |x, t| {
            let point = edge(x);
            let reach = extent * (1.0 - x * x);
            [point[0], point[1] - 0.026 - 0.03 * t, point[2] - 0.08 - reach + (0.09 + reach) * t]
        });
        self.model.block([0.0, roof_y - 0.035, roof_z - 0.075 - extent], [0.3, 0.014, 0.012], STOP_LAMP);
    }

    pub fn add_rear_wiper(&mut self) {
        let cabin = self.cabin;
        let screen = |x: f64, t: f64| cabin.screen(Screen::Rear, x, t);
        let sheet = Sheet { us: &[0.0, 1.0], vs: &[0.0, 1.0], finish: UNDERBODY.into(), center: [0.0, 1.0, 0.0], inflate: 0.018 };
        self.model.sheet(sheet, |u, t| screen(lerp(0.0, 0.55, u), 0.1 + 0.03 * u + 0.022 * t));
        let base = screen(0.0, 0.09);
        self.model.block([0.0, base[1] - 0.02, base[2] - 0.02], [0.07, 0.05, 0.05], UNDERBODY);
    }

    /// Шов на боку кабины, продолжение шва двери.
    pub fn cabin_seam(&mut self, side: f64, [low, high]: [f64; 2], top: f64, color: Color, center: [f64; 3], inflate: f64) {
        let cabin = self.cabin;
        let sheet = Sheet { us: &[low, high], vs: &steps(0.0, top, 4), finish: color.into(), center, inflate };
        self.model.sheet(sheet, |z, t| {
            let point = cabin.side(cabin.along_for(z, t), t);
            [side * point[0], point[1], z]
        });
    }

    /// Двери фургона: швы, молдинги, петли.
    pub fn add_van_doors(&mut self) {
        const REAR: End = End::Rear;
        self.plate_of(REAR, 0.425, 0.26, 0.05);
        let floor = self.shape.spec.floor;
        self.end_panel(REAR, [-0.98, 0.98], |_, _| [floor, 0.58], look(CLADDING, 0.03, 2));
        if self.is_low() {
            return;
        }
        let spec = self.shape.spec;
        let arch = self.shape.arch_radius;
        for side in SIDES {
            for z in [1.3, 0.52, -0.92] {
                self.plain_seam(side, z);
                self.cabin_seam(side, [z - 0.004, z + 0.004], 0.92, SEAM, [0.0, 1.4, 0.0], 0.008);
            }
            self.strip(side, [0.6, 0.78], [0.8, 0.86], UNDERBODY, 0.02, 1);
            self.strip(side, [-0.82, -0.64], [0.8, 0.86], UNDERBODY, 0.02, 1);
            self.strip(side, [spec.axles[0] + arch + 0.02, spec.axles[1] - arch - 0.02], [0.3, 0.4], CLADDING, 0.012, 8);
            self.strip(side, [-2.6, 0.4], [0.965, 0.99], UNDERBODY, 0.006, 8);
            self.strip(side, [self.shape.z_rear, spec.axles[0] - arch - 0.02], [0.3, 0.4], CLADDING, 0.012, 2);
        }
        let middle = self.shape.end_share(0.005);
        self.end_panel(REAR, [-middle, middle], |_, _| [0.6, spec.rear_top - 0.005], look(SEAM, 0.007, 4));
        let cabin = self.cabin;
        let sheet = Sheet { us: &[-0.006, 0.006], vs: &[0.0, 0.5, 0.97], finish: SEAM.into(), center: [0.0, 1.4, 0.0], inflate: 0.007 };
        self.model.sheet(sheet, |x, t| cabin.screen(Screen::Rear, x, t));
        for side in SIDES {
            if spec.cab.is_blind {
                let sheet = Sheet {
                    us: &[side * 0.1, side * 0.74],
                    vs: &[0.32, 0.86],
                    finish: GLASS_SEAL.into(),
                    center: [0.0, 1.4, 0.0],
                    inflate: 0.008,
                };
                self.model.sheet(sheet, |x, t| cabin.screen(Screen::Rear, x / cabin.side(1.0, t)[0], t));
            }
            for (x, y, offset) in [(0.97, 0.9, 0.02), (0.955, 1.7, 0.06)] {
                self.model.cylinder([side * x, y, spec.rear_z + offset], &[[0.018, 0.0], [0.018, 0.09]], UNDERBODY, 5);
            }
        }
        self.model.block([0.1, 1.0, spec.rear_z + 0.01], [0.05, 0.2, 0.05], UNDERBODY);
        self.model.block([0.0, 2.13, spec.rear_z + 0.02], [0.34, 0.03, 0.04], STOP_LAMP);
    }

    /// Передний и задний металлические бамперы.
    pub fn add_metal_bumpers(&mut self, color: Color) {
        let is_low = self.is_low();
        let spec = self.shape.spec;
        let half_width = spec.half_width - 0.01;
        for (direction, z) in [(1.0, spec.front_z + 0.05), (-1.0, spec.rear_z - 0.05)] {
            let sheet = Sheet {
                us: if is_low { &[-1.0, 1.0] } else { &[-1.0, -0.97, -0.9, 0.0, 0.9, 0.97, 1.0] },
                vs: if is_low { &[0.0, 1.0] } else { &[0.0, 0.25, 0.75, 1.0] },
                finish: color.into(),
                center: [0.0, 0.42, z - direction],
                inflate: 0.0,
            };
            self.model.sheet(sheet, |u, t| {
                let corner = if u.abs() > 0.96 { (0.16 * (u.abs() - 0.96)) / 0.04 } else { 0.0 };
                [u * half_width, lerp(0.37, 0.48, t), z - direction * corner - direction * 0.025 * pow(2.0 * t - 1.0, 2.0)]
            });
            if !is_low {
                for side in SIDES {
                    self.model.block([side * 0.4, 0.35, z + direction * 0.015], [0.05, 0.17, 0.05], UNDERBODY);
                    self.model.block([side * (half_width - 0.01), 0.375, z - direction * 0.2], [0.03, 0.1, 0.3], color);
                }
            }
        }
    }

    /// Швы капота и багажника у старых машин.
    pub fn add_old_seams(&mut self) {
        let Self { model, shape, .. } = self;
        let half_width = 0.9 * shape.half_width_at(shape.z_front) * shape.top_width;
        let cab = shape.spec.cab;
        for [from, to] in [[cab.hood_base[0] - 0.05, shape.z_front + 0.02], [shape.z_rear - 0.02, cab.trunk_base[0] - 0.02]] {
            let middle = (from + to) / 2.0;
            for side in SIDES {
                let sheet = Sheet {
                    us: &[-0.004, 0.004],
                    vs: &[from, middle, to],
                    finish: SEAM.into(),
                    center: [0.0, 0.2, middle],
                    inflate: 0.003,
                };
                model.sheet(sheet, |u, z| shape.top(z, side * half_width + u));
            }
        }
        self.end_panel(End::Front, [-0.97, 0.97], |_, _| [0.845, 0.852], look(SEAM, 0.004, 1));
        self.end_panel(End::Rear, [-0.8, 0.8], |_, _| [0.875, 0.882], look(SEAM, 0.004, 1));
    }
}

/// Задний шов двери: снизу обходит арку колеса.
pub fn door_seam(bottom: f64, top: f64) -> Curve {
    Curve::new(&[[0.0, bottom], [0.3, bottom - 0.005], [0.55, lerp(bottom, top, 0.55)], [0.8, lerp(bottom, top, 0.93)], [1.0, top]])
}
