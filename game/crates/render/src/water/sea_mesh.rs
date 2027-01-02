use gpu::scene::{Attribute, Geometry};
use shared::js;

/// Дальние кольца, м: до горизонта волн не видно.
const FAR_RINGS: [f64; 5] = [1500.0, 3000.0, 7000.0, 16000.0, 42000.0];

/// Кольца воды вокруг игрока: чем дальше, тем крупнее. Вместо высоты у вершин размер клетки.
pub fn sea_mesh(segments: usize) -> Geometry {
    let count = segments as f64;
    let mut radii = vec![0.5];
    while let Some(&last) = radii.last()
        && last < 900.0
    {
        radii.push(last + js::max(0.45, last * 6.2832 / count));
    }
    radii.extend(FAR_RINGS);

    let mut places = vec![0f32, 0.4, 0.0];
    for (ring, radius) in radii.iter().enumerate() {
        let spacing = js::max(0.45, radius * 6.2832 / count);
        for i in 0..segments {
            let angle = (i as f64 + (ring & 1) as f64 * 0.5) / count * 6.2832;
            places.extend([js::cos(angle) * radius, spacing, js::sin(angle) * radius].map(|value| value as f32));
        }
    }

    let mut indices: Vec<u32> = Vec::new();
    let segments = segments as u32;
    for i in 0..segments {
        indices.extend([0, 1 + (i + 1) % segments, 1 + i]);
    }
    for ring in 0..radii.len() as u32 - 1 {
        for i in 0..segments {
            let a = 1 + ring * segments + i;
            let b = 1 + ring * segments + (i + 1) % segments;
            let (c, d) = (a + segments, b + segments);
            indices.extend(if ring & 1 == 1 { [a, b, d, a, d, c] } else { [a, b, c, b, d, c] });
        }
    }
    Geometry::new().with("position", Attribute::vertices(places, 3)).with_index(indices)
}
