//! Раскладка общих данных кадра: её знают и переводчик шейдеров, и рендер.

/// Общие для кадра значения: имя, тип GLSL. Порядок задаёт раскладку буфера.
pub const FRAME: &[(&str, &str)] = &[
    ("uVP", "mat4"),
    ("uM0", "mat4"),
    ("uM1", "mat4"),
    ("uM2", "mat4"),
    ("uMat", "mat4"),
    ("uCab", "vec4"),
    ("uCar", "vec4"),
    ("uSir", "vec4"),
    ("uCtO", "vec4"),
    ("uClP", "vec4"),
    ("uSun", "vec3"),
    ("uPad2", "float"),
    ("uSunC", "vec3"),
    ("uNight", "float"),
    ("uAmbT", "vec3"),
    ("uWinter", "float"),
    ("uAmbB", "vec3"),
    ("uAut", "float"),
    ("uZen", "vec3"),
    ("uTime", "float"),
    ("uHor", "vec3"),
    ("uClip", "float"),
    ("uGlow", "vec3"),
    ("uLit", "float"),
    ("uCam", "vec3"),
    ("uWet", "float"),
    ("uTx", "vec3"),
    ("uWl", "float"),
    ("uFwC", "vec3"),
    ("uFast", "float"),
    ("uFwP", "vec3"),
    ("uFr", "float"),
    ("uLampO", "vec3"),
    ("uMq", "float"),
    ("uLampG", "vec3"),
    ("uShm", "float"),
    ("uHr2", "vec3"),
    ("uGi", "float"),
    ("uCa", "vec3"),
    ("uSsr", "float"),
    ("uCb", "vec3"),
    ("uRon", "float"),
    ("uCx", "vec2"),
    ("uRes", "vec2"),
    ("uPud", "float"),
    ("uPad", "float"),
    ("uLs[10]", "vec4"),
    ("uIVP", "mat4"),
    ("uWx", "vec4"),
    ("uBolt", "vec4"),
    ("uWind", "vec3"),
    ("uPour", "float"),
    ("uWsh", "vec2"),
    ("uSnow", "float"),
    ("uGy", "float"),
    ("uNr", "float"),
];

/// Текстуры кадра: имя, вид GLSL. Номер привязки текстуры: 1 + место в списке.
pub const TEXTURES: &[(&str, &str)] = &[
    ("uS0", "sampler2DShadow"),
    ("uS1", "sampler2DShadow"),
    ("uS2", "sampler2DShadow"),
    ("uMt", "sampler2DArray"),
    ("uLamp", "sampler2D"),
    ("uLampF", "sampler2D"),
    ("uCt", "sampler2D"),
    ("uClS", "sampler2D"),
    ("uClA", "sampler2D"),
    ("uClB", "sampler2D"),
    ("uFa", "sampler2D"),
    ("uRefl", "sampler2D"),
];

/// Сторона карты света от фонарей, точек.
pub const LIGHT_MAP: u32 = 2048;

pub const SAMPLER_REPEAT: u32 = 20;
pub const SAMPLER_CLAMP: u32 = 21;
pub const SAMPLER_SHADOW: u32 = 22;

/// Место значения в буфере кадра по правилам std140, в числах f32.
pub fn offset(wanted: &str) -> Option<usize> {
    fields().find(|(name, _)| *name == wanted).map(|(_, at)| at)
}

/// Размер буфера кадра в числах f32.
pub fn size() -> usize {
    fields().map(|(name, at)| at + shape(name).1).max().unwrap_or(0).next_multiple_of(4)
}

fn fields() -> impl Iterator<Item = (&'static str, usize)> {
    FRAME.iter().scan(0usize, |next, (name, _)| {
        let name = name.split('[').next().unwrap();
        let (align, length) = shape(name);
        let at = next.next_multiple_of(align);
        *next = at + length;
        Some((name, at))
    })
}

fn shape(wanted: &str) -> (usize, usize) {
    let (name, kind) = FRAME.iter().find(|(name, _)| name.split('[').next() == Some(wanted)).unwrap();
    let count = name.split_once('[').map_or(1, |(_, count)| count.trim_end_matches(']').parse().unwrap());
    let (align, length) = match *kind {
        "mat4" => (4, 16),
        "vec4" => (4, 4),
        "vec3" => (4, 3),
        "vec2" => (2, 2),
        _ => (1, 1),
    };
    (align, length * count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_number_after_vec3_takes_its_tail() {
        let (sun, next) = (offset("uSun").unwrap(), offset("uPad2").unwrap());

        assert_eq!(next, sun + 3);
    }

    #[test]
    fn offset_vectors_and_matrices_start_on_sixteen_bytes() {
        let wide = FRAME.iter().filter(|(_, kind)| ["mat4", "vec4", "vec3"].contains(kind));

        let places: Vec<usize> = wide.map(|(name, _)| offset(name.split('[').next().unwrap()).unwrap() % 4).collect();

        assert!(places.iter().all(|rest| *rest == 0));
    }
}
