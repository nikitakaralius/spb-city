use shared::math::Vec3;

use super::Triangle;
use super::pieces::BLACK;
use crate::weapon::catalog::v;

/// Оставляет то, что по одну сторону плоскости поперёк ствола. `closed`: срез закрыть плоской заглушкой.
fn keep_side(triangles: &[Triangle], plane: f64, side: f64, closed: bool) -> Vec<Triangle> {
    let inside = |point: Vec3| (point.z - plane) * side >= 0.0;
    let mut edge = Vec::new();
    let mut left = Vec::new();
    for triangle in triangles {
        let mut polygon = Vec::with_capacity(4);
        for (i, &point) in triangle.points.iter().enumerate() {
            let next = triangle.points[(i + 1) % 3];
            if inside(point) {
                polygon.push(point);
            }
            if inside(point) != inside(next) {
                let share = (plane - point.z) / (next.z - point.z);
                let middle = v(point.x + (next.x - point.x) * share, point.y + (next.y - point.y) * share, plane);
                edge.push(middle);
                polygon.push(middle);
            }
        }
        left.extend(polygon.windows(2).skip(1).map(|pair| Triangle { points: [polygon[0], pair[0], pair[1]], ..*triangle }));
    }
    if let (true, Some(first)) = (closed, triangles.first()) {
        let hull = hull_of(edge);
        left.extend(hull.windows(2).skip(1).map(|pair| {
            let points = if side < 0.0 { [hull[0], pair[0], pair[1]] } else { [hull[0], pair[1], pair[0]] };
            Triangle { color: BLACK, points, ..*first }
        }));
    }
    left
}

/// Отрезает всё вне промежутка вдоль ствола. Закрытый срез нужен, чтобы коробка не была дырявой.
pub fn sliced(triangles: &[Triangle], [from, to]: [f64; 2], closed: bool) -> Vec<Triangle> {
    keep_side(&keep_side(triangles, from, 1.0, closed), to, -1.0, closed)
}

fn half_hull(points: impl Iterator<Item = Vec3>) -> Vec<Vec3> {
    let mut chain: Vec<Vec3> = Vec::new();
    for point in points {
        while let [.., a, b] = chain[..] {
            if (b.x - a.x) * (point.y - a.y) - (b.y - a.y) * (point.x - a.x) > 1e-9 {
                break;
            }
            chain.pop();
        }
        chain.push(point);
    }
    chain.pop();
    chain
}

/// Выпуклая оболочка точек среза, против часовой стрелки.
fn hull_of(mut points: Vec<Vec3>) -> Vec<Vec3> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut hull = half_hull(points.iter().copied());
    hull.extend(half_hull(points.iter().rev().copied()));
    hull
}
