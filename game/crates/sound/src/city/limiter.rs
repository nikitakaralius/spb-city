use shared::js;

use crate::graph::{Context, Gain};

const LOUDEST_INPUT: f64 = 4.0;
const CLEAN: f64 = 0.7;
const ROOM: f64 = 0.29;
const POINTS: usize = 4097;

/// Громкость на выходе: до порога не меняется, выше плавно упирается в предел, поэтому залп не хрипит.
pub fn limit(value: f64) -> f64 {
    let loudness = value.abs();
    if loudness <= CLEAN { value } else { js::sign(value) * (CLEAN + ROOM * js::tanh((loudness - CLEAN) / ROOM)) }
}

/// Ограничитель перед колонками; звук не задерживает.
pub(super) fn create_limiter(context: &Context) -> Gain {
    let input = context.gain(1.0 / LOUDEST_INPUT);
    let curve = (0..POINTS).map(|i| limit(((2 * i) as f64 / (POINTS - 1) as f64 - 1.0) * LOUDEST_INPUT) as f32).collect();
    let shaper = context.shaper(curve);
    input.connect(&shaper);
    shaper.connect(context.destination());
    input
}
