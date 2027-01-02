//! Другие игроки на экране: фигуры, тросы, огни, имена, список и точки на миникарте.

use super::{Net, Session};
use crate::part::TrackWalker;
use crate::screen::hud::people::Online;
use crate::world::World;
use canvas::Canvas;
use play::net::protocol::Mode;
use play::net::screen::{MAP_DOT, labels, map_marks};
use play::police::chase::Ear;
use play::police::screen::BarOwner;
use play::police::squad;
use play::shots::ropes::Line;
use render::stage::Stage;
use shared::art::{draw_triangle, fill_mark};
use shared::math::Vec4;
use std::f64::consts::TAU;
use world::people::stage::screen::{Picture, StageScreen};

/// Размер площадок для отсечения по кадру.
const PLAYERS_SIZE: f64 = 1000.;
const OFFICERS_SIZE: f64 = 300.;
const LOUD: &str = "#e0503a";
const QUIET: &str = "#25a55f";

/// Чужие полицейские, над которыми бывают полоски.
pub fn officers(session: &Session) -> Vec<BarOwner> {
    let bar = |(owner, place, health): (play::net::rams::CarOwner, play::net::Movement, u8)| BarOwner {
        id: u32::from(owner.target) << 8 | u32::from(owner.officer),
        health: health.into(),
        is_driving: place.mode == Mode::Car,
        x: place.x,
        y: place.y,
        height: place.height,
    };
    session.officers.all().map(bar).collect()
}

pub fn show(world: &mut World, stage: &mut Stage) {
    let World { net, police, studio, moment, .. } = world;
    let Net { session, ropes, players, officers, lights, .. } = net;
    let Some(session) = session else {
        ropes.show(&mut stage.scene, &[]);
        return;
    };
    let lines: Vec<Line> = session.ropes(moment.now).into_iter().map(|[from, to]| Line { from, to }).collect();
    ropes.show(&mut stage.scene, &lines);
    let figures = &session.figures.troupe.stage;
    players.get_or_insert_with(|| StageScreen::new(&mut stage.scene, figures, Picture::default(), PLAYERS_SIZE));
    let squad = &session.officers.troupe.stage;
    officers.get_or_insert_with(|| StageScreen::new(&mut stage.scene, squad, squad::draw_label(studio), OFFICERS_SIZE));
    if let Some(lights) = lights.filter(|_| !police.has_lights()) {
        stage.scene.shared.sirens.set(lights);
    }
}

pub fn show_figures(world: &mut World, stage: &mut Stage, track: TrackWalker<'_>) {
    let World { net, player, .. } = world;
    let Net { session: Some(session), players, officers, .. } = net else { return };
    let at = [player.x, player.y];
    if let Some(screen) = players {
        screen.show(&mut stage.scene, &mut session.figures.troupe.stage, at, player.eye_height, &mut *track);
    }
    if let Some(screen) = officers {
        screen.show(&mut stage.scene, &mut session.officers.troupe.stage, at, player.eye_height, track);
    }
}

/// Кладёт на экран всё, что видно о других.
pub fn report(world: &mut World) {
    let World { net, screen, player, platform, moment, launch, .. } = world;
    let Net { session, offline, lights, .. } = net;
    let cabin = session.as_ref().map_or(&offline.cabin, |session| &session.cabin);
    screen.shown.seats = cabin.panel(!platform.is_mobile).filter(|_| !launch.is_bench);
    let Some(session) = session else {
        *lights = None;
        return;
    };
    let (at, yaw, is_battle) = ([player.x, player.y], player.yaw, launch.is_battle);
    let time = session.time(moment.now);
    let connection = session.connection();
    let names = if session.secrecy.is_open() { labels(session.shown(), at, screen.camera()) } else { vec![] };
    let shown = &mut screen.shown;
    shown.names = names;
    shown.hit = Some(session.fight.screen.mark()).filter(|(opacity, _)| *opacity > 0.);
    shown.kills = session.fight.screen.lines().cloned().collect();
    shown.online = session.status.text(&connection, moment.now).map(|text| Online::new(text, &connection));
    shown.roster = connection.is_ready.then(|| session.roster.table());
    let marks = session.secrecy.marks(&session.peers, at, time);
    shown.mini_marks.push(Box::new(move |canvas: &mut Canvas, scale, edge| {
        for mark in map_marks(&marks, at, yaw, scale, edge, is_battle) {
            canvas.begin_path();
            match mark.turn {
                Some(turn) => draw_triangle(canvas, mark.at, turn),
                None => canvas.arc(mark.at[0], mark.at[1], MAP_DOT, 0., TAU),
            }
            fill_mark(canvas, if mark.is_loud { LOUD } else { QUIET });
        }
    }));
    let ear = Ear { x: at[0], y: at[1], yaw };
    *lights = session.officers.lights(ear).map(|[[x, z], [tail_x, tail_z]]| Vec4::new(x, z, tail_x, tail_z));
}
