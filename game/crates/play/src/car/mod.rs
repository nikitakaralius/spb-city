//! Машина игрока и аварии: езда, камера, следы шин, разлёт от ударов.

mod boarding;
mod body_motion;
mod camera;
mod cockpit;
mod collision;
mod crash;
mod crash_effects;
mod dash;
mod delivery;
mod finder;
mod obstacles;
mod player;
mod run_over;
mod skid_marks;
mod street;
mod tire_traces;
mod wheel;
mod wrecks;

pub use boarding::{BattleFleet, Boarding, BoardingNews, Pedestrian, can_board, get_out};
pub use body_motion::{RoadGrip, rock, slide_on_road, sway};
pub use camera::{CameraMode, CarCamera};
pub use cockpit::{
    Cockpit, CockpitMesh, CockpitMotion, CockpitPose, CockpitWeather, MirrorCar, WallClock, cabin_to_screen, cockpit_mesh, dashboard_atlas,
    windshield_glass,
};
pub use collision::{CIRCLE_RADIUS, CIRCLES, Solid, collide, step_outside};
pub use crash::{Crash, CrashEvent, CrashMoment};
pub use dash::Dash;
pub use delivery::{CarDelivery, DeliveryStreet, PlayerPlace};
pub use finder::{Advice, CarFinder, FoundCar, Offer, draw_found, draw_shared};
pub use obstacles::{CarStreet, CarTiles, ForeignBlows, Obstacles, RoadGaps, SceneryPosts, cut_walls_at_roads};
pub use player::{Blocked, CarControls, CarSpot, DRIVER_EYE, DriveEvent, DriverLook, PlayerCar, Ride, RideNews, TurnSignal};
pub use run_over::{Ahead, Bumper, Moving, People, run_over};
pub use skid_marks::{SkidLayer, SkidMarks};
pub use street::{CrashStreet, ParkedPlace, TrafficCar};
pub use tire_traces::{Slips, TireTraces};
pub use wheel::{Car, CarStep, shove_car};
