/// Сколько раз луч из точки пересекает контур: нечётное число значит внутри.
fn crossings(outline: &[[f64; 2]], [x, y]: [f64; 2]) -> usize {
    let previous = outline.last().into_iter().chain(outline);
    let crosses = |(a, b): &(&[f64; 2], &[f64; 2])| (a[1] > y) != (b[1] > y) && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0];
    outline.iter().zip(previous).filter(crosses).count()
}

/// Внутри ли точка контура с дырами. Одиночный контур: срез из одного кольца.
pub fn is_inside_rings<Ring: AsRef<[[f64; 2]]>>(rings: &[Ring], at: [f64; 2]) -> bool {
    rings.iter().map(|ring| crossings(ring.as_ref(), at)).sum::<usize>() % 2 == 1
}
