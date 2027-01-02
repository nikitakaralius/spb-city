//! Какая краска остаётся на придуманных улицах, как в `client/tests/city/road-strips.test.ts` и `bridge-paint.test.ts`.

use shared::city::Road;
use shared::driving::rules::{CenterLine, LaneCounts, LaneLines, RoadRules};
use shared::driving::{BridgeDeck, Mark, MarkKind, RoadPainter, StreetLayer};

fn street(index: usize, y: f32, direction: i8, lines: LaneLines) -> Road {
    let count: u32 = if direction != 0 { 2 } else { 4 };
    let lanes = match direction {
        1 => LaneCounts { forward: 2, backward: 0 },
        -1 => LaneCounts { forward: 0, backward: 2 },
        _ => LaneCounts { forward: 2, backward: 2 },
    };
    let rules = RoadRules {
        id: index as u64,
        direction: Some(direction),
        lanes: Some(lanes),
        turn_forward: None,
        turn_backward: None,
        bus_forward: 0,
        bus_backward: 0,
        lines: Some(lines),
        allows_forward: true,
        allows_backward: true,
        nodes: vec![],
    };
    Road { index, points: vec![0.0, y, 48.0, y], width: f64::from(count) * 3.5, lane_count: count, rules: Some(rules), ..Road::default() }
}

fn double(index: usize, y: f32) -> Road {
    street(index, y, 0, LaneLines { center: Some(CenterLine::Double), ..LaneLines::default() })
}

fn one_way(index: usize, y: f32, direction: i8) -> Road {
    street(index, y, direction, LaneLines { is_approach: true, has_inner_edge: true, ..LaneLines::default() })
}

/// Полоска краски: чья, от и до, середина поперёк и высота начала.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Painted {
    road: usize,
    from: f64,
    to: f64,
    y: f64,
    height: f64,
    is_dashed: bool,
}

fn render_with(painter: &RoadPainter, roads: &[&Road], tracks: &[Vec<[f64; 3]>]) -> Vec<Painted> {
    let layer = StreetLayer { roads, crossings: &[], tracks, is_junction: &|_, _| false, is_blocked: &|_, _, _| true, curb: None };
    let mut painted = vec![];
    painter.paint_tile(&layer, &mut |mark: Mark| {
        let p = mark.points;
        painted.push(Painted {
            road: mark.road.index,
            from: p[0][0],
            to: p[1][0],
            y: (p[1][1] + p[2][1]) / 2.0,
            height: p[0][2],
            is_dashed: matches!(mark.kind, MarkKind::Dash(_)),
        });
    });
    painted
}

fn render(roads: &[&Road], tracks: &[Vec<[f64; 3]>]) -> Vec<Painted> {
    render_with(&RoadPainter::default(), roads, tracks).into_iter().filter(|part| !part.is_dashed).collect()
}

fn span<'a>(parts: impl IntoIterator<Item = &'a Painted>) -> f64 {
    parts.into_iter().map(|part| (part.to - part.from).abs()).sum()
}

fn rail(from: [f64; 2], to: [f64; 2], height: f64) -> Vec<[f64; 3]> {
    vec![[from[0], from[1], height], [to[0], to[1], height]]
}

#[test]
fn paint_coincident_ways_keeps_one_double() {
    // Arrange
    let first = double(2, 0.0);
    let second = Road { points: vec![60.0, 0.3, 12.0, 0.3], ..double(4, 0.3) };

    // Act
    let painted = render(&[&first, &second], &[]);
    let reversed = render(&[&second, &first], &[]);

    // Assert
    assert_eq!(painted, reversed);
    assert_eq!(span(&painted), 120.0);
    assert_eq!(span(painted.iter().filter(|part| part.road == 2)), 96.0);
    assert!(painted.iter().filter(|part| part.road == 4).all(|part| part.to >= 48.0));
}

#[test]
fn paint_opposing_edges_survive_and_copies_do_not() {
    // Arrange
    let road = one_way(1, 0.0, 1);
    let (opposing, copy) = (one_way(2, 7.0, -1), one_way(3, 0.0, 1));
    let (coincident, far) = (one_way(4, 6.6, -1), one_way(5, 11.0, -1));

    // Act
    let spans =
        [&[&road, &opposing][..], &[&road, &opposing, &copy], &[&road, &coincident], &[&road, &far]].map(|roads| span(&render(roads, &[])));

    // Assert
    assert_eq!(spans, [96.0, 96.0, 48.0, 96.0]);
}

#[test]
fn paint_explicit_ban_wins_over_guessed_double() {
    // Arrange
    let marked = street(5, 0.0, 1, LaneLines { forward: Some(vec![3]), ..LaneLines::default() });
    let guessed = double(1, 0.15);
    let above = Road { heights: Some(vec![5.0, 5.0]), ..double(3, 0.0) };

    // Act
    let painted = render(&[&marked, &guessed, &above], &[]);

    // Assert
    let of = |road| span(painted.iter().filter(|part| part.road == road));
    assert_eq!([of(5), of(3), of(1)], [48.0, 96.0, 0.0]);
}

#[test]
fn paint_across_rails_cuts_only_crossing_on_same_level() {
    // Arrange
    let road = double(1, 0.0);
    let ramp = Road { heights: Some(vec![0.0, 4.0]), ..double(2, 0.0) };

    // Act
    let crossed = render(&[&road], &[rail([24.0, -30.0], [24.0, 30.0], 0.0)]);
    let under = render(&[&road], &[rail([24.0, -30.0], [24.0, 30.0], 5.0)]);
    let rising = render(&[&ramp], &[rail([0.0, 0.0], [48.0, 0.0], 0.0)]);

    // Assert
    assert!(crossed.iter().all(|part| part.to <= 21.71 || part.from >= 26.29));
    assert!((span(&crossed) - 86.8).abs() < 0.001);
    assert_eq!(span(&under), 96.0);
    assert!(rising.iter().all(|part| part.height >= 0.7999) && (span(&rising) - 76.8).abs() < 0.01);
}

#[test]
fn paint_between_two_tracks_is_removed_in_any_order() {
    // Arrange
    let road = double(1, 0.0);
    let below = rail([0.0, -2.6], [48.0, -2.6], 0.0);
    let above = rail([48.0, 2.6], [0.0, 2.6], 0.0);

    // Act
    let both = render(&[&road], &[below.clone(), above.clone()]);
    let swapped = render(&[&road], &[above, below.clone()]);
    let single = render(&[&road], &[below]);

    // Assert
    assert!(both.is_empty() && swapped.is_empty());
    assert_eq!(span(&single), 96.0);
}

#[test]
fn paint_over_modelled_bridge_stops_at_its_runout() {
    // Arrange
    let source = Road { index: 1, points: vec![100.0, 0.0, 50.0, 0.0, 0.0, 0.0], heights: Some(vec![1.0, 6.0, 0.0]), ..Road::default() };
    let mut painter = RoadPainter::default();
    painter.prepare_deck(BridgeDeck { start: [0.0, 0.0], end: [100.0, 0.0], half_width: 11.0, runout: 7.0 }, &source);
    let over = Road { points: vec![-18.0, 3.0, 0.0, 3.0, 50.0, 3.0], heights: Some(vec![0.0, 0.0, 6.0]), ..double(2, 3.0) };
    let below = Road { points: vec![40.0, 3.0, 60.0, 3.0], ..double(3, 3.0) };

    // Act
    let approach = render_with(&painter, &[&source, &over], &[]);
    let separate = render_with(&painter, &[&source, &below], &[]);
    let alone = render_with(&painter, &[&below], &[]);

    // Assert
    assert!(approach.iter().all(|part| part.from >= -18.0 && part.to <= -7.0) && (span(&approach) - 2.0 * 10.7).abs() < 1e-6);
    assert_eq!(separate, alone);
}
