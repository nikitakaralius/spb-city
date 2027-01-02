use shared::js::min;
use shared::math::{clamp, length2, lerp};

use super::person::Person;
use crate::people::clips::Clip;
use crate::people::poses::TAU;

/// Шаги под пройденный путь: фаза ног и насколько человек идёт, а не стоит.
pub fn update_gait(person: &mut Person, now: f64) {
    let steps = &mut person.steps;
    let dt = now - steps.counted_at.unwrap_or(now);
    if dt == 0.0 && steps.phase.is_some() {
        return;
    }
    steps.counted_at = Some(now);
    let Some(phase) = steps.phase.filter(|_| (0.0..=0.5).contains(&dt)) else {
        steps.phase = Some(steps.phase.unwrap_or(person.seed * TAU));
        steps.previous = [person.x, person.y];
        return;
    };
    let distance = length2(person.x - steps.previous[0], person.y - steps.previous[1]);
    steps.previous = [person.x, person.y];
    if person.is_sitting || distance > 2.0 {
        steps.amount = 0.0;
        return;
    }
    let speed = distance / dt / person.height_scale;
    let speed = lerp(steps.speed.unwrap_or(speed), speed, min(1.0, dt * 6.0));
    steps.speed = Some(speed);
    let amount = if speed < 0.12 { 0.0 } else { clamp(0.42 + speed * 0.55, 0.0, 1.0) };
    let is_scared = person.act.is_some_and(|act| act.clip == Clip::Fear);
    steps.amount = lerp(steps.amount, amount, min(1.0, dt * if is_scared { 16.0 } else { 5.0 }));
    if steps.amount > 0.03 {
        let stride = steps.walk_clip.unwrap_or(Clip::Walk).track().stride_length;
        let height = person.look.as_ref().map_or(1.0, |look| look.height_scale);
        steps.phase = Some((phase + (distance / (height * stride * steps.amount.max(0.45))) * TAU) % TAU);
    }
}

/// Кадр движения на месте в этот момент.
pub fn stand_frame_at(clip: Clip, time: f64, shift: f64) -> f64 {
    let track = clip.track();
    track.first_frame as f64 + ((time / track.period + shift) % 1.0) * track.frame_count as f64
}
