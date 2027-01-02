use crate::part::{Part, Setup};
use crate::world::World;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::stage::Stage;
use std::rc::Rc;
use std::sync::Arc;
use world::sights::distances::ScreenLook;
use world::sights::nearness::Viewer;
use world::sights::{Sights as Landmarks, SightsMoment};

/// Памятники, мосты и мелочи вокруг них.
pub struct Sights {
    pub landmarks: Landmarks,
    /// угол обзора прошлого кадра
    fov: f64,
}

impl Sights {
    pub fn new(setup: &mut Setup) -> Self {
        let (threads, office) = (Rc::clone(&setup.platform.threads), Arc::clone(setup.office));
        let plan = Arc::clone(office.sights());
        let send = Rc::new(move |errand, answers| threads.run(&office, errand, answers));
        let landmarks = Landmarks::new(&mut setup.stage.scene, plan, send);
        Self { landmarks, fov: 60. }
    }

    /// Готовит место, куда игрок перенесётся. true: памятники там уже стоят.
    pub fn prepare_place(world: &mut World, stage: &mut Stage, at: [f64; 2]) -> bool {
        let moment = moment(world, stage);
        world.sights.landmarks.prepare_place(&mut stage.scene, &moment, at)
    }
}

fn viewer(world: &World) -> Viewer {
    let player = &world.player;
    Viewer { x: player.x, y: player.y, eye_height: player.eye_height, yaw: player.yaw }
}

fn moment(world: &World, stage: &Stage) -> SightsMoment {
    let look = ScreenLook { render_height: stage.scene.size.1.into(), window_height: world.window.height, fov: world.sights.fov };
    SightsMoment { viewer: viewer(world), look, now: world.moment.now }
}

impl Part for Sights {
    fn stream(world: &mut World, stage: &mut Stage, _: f64) {
        let at = [world.player.x, world.player.y];
        world.sights.landmarks.receive(&mut stage.scene, &mut world.ground, at);
    }

    fn live(world: &mut World, _: &mut Stage, dt: f64) {
        world.sights.landmarks.step_bridge(&mut world.ground, dt);
    }

    fn show(world: &mut World, stage: &mut Stage, _: &FrameView, camera: &Camera, _: f64) {
        world.sights.fov = camera.fov();
        let moment = moment(world, stage);
        world.sights.landmarks.show(&mut stage.scene, &moment);
    }

    fn left(world: &World, _: &Stage) -> usize {
        world.sights.landmarks.left(&viewer(world))
    }

    fn left_to_enter(world: &World, _: &Stage) -> usize {
        usize::from(!world.sights.landmarks.is_shown_nearby())
    }
}
