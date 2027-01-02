//! Сверка разобранного города со старой игрой бит в бит. Отпечатки снимает `node game/tools/city-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde_json::Value;
use shared::city::{Arch, ArchSpot, Buildings, City, Road};
use shared::digest::{Dice, Digest};
use shared::driving::rules::CenterLine;
use shared::js;

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("city.json")).unwrap());

fn client_file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

type Prints = BTreeMap<String, String>;

fn record(prints: &mut Prints, name: impl Into<String>, run: impl FnOnce(&mut Digest)) {
    let mut digest = Digest::new();
    run(&mut digest);
    prints.insert(name.into(), digest.hex());
}

fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

fn optional(value: Option<impl Into<f64>>) -> Vec<f64> {
    value.into_iter().map(Into::into).collect()
}

fn describe_arch(arch: &Arch) -> [f64; 3] {
    [arch.edge as f64, arch.offset, flag(arch.is_narrow)]
}

fn describe_spot(spot: Option<ArchSpot>) -> Vec<f64> {
    spot.map_or(vec![], |spot| vec![spot.building as f64, spot.wall[0], spot.wall[1], spot.at[0], spot.at[1]])
}

fn record_buildings(prints: &mut Prints, buildings: &Buildings, suffix: &str) {
    let mut column = |name: &str, run: &dyn Fn(&mut Digest)| record(prints, format!("buildings.{name}{suffix}"), run);
    column("heightQuarters", &|digest| _ = digest.numbers(&buildings.height_quarters));
    column("baseHeightQuarters", &|digest| _ = digest.numbers(&buildings.base_height_quarters));
    column("style", &|digest| _ = digest.numbers(&buildings.style));
    column("wallColor", &|digest| _ = digest.numbers(&buildings.wall_color));
    column("roofColor", &|digest| _ = digest.numbers(&buildings.roof_color));
    column("roofShape", &|digest| _ = digest.numbers(&buildings.roof_shape));
    column("roofHeightQuarters", &|digest| _ = digest.numbers(&buildings.roof_height_quarters));
    column("flags", &|digest| _ = digest.numbers(&buildings.flags));
    column("pointX", &|digest| _ = digest.numbers(&buildings.point_x));
    column("pointY", &|digest| _ = digest.numbers(&buildings.point_y));
    column("firstRing", &|digest| _ = digest.numbers(&buildings.first_ring));
    column("ring", &|digest| _ = digest.numbers(&buildings.ring));
    column("noShops", &|digest| _ = digest.numbers(&buildings.no_shops.iter().map(|&no| flag(no)).collect::<Vec<_>>()));
    column("street", &|digest| _ = digest.numbers(&buildings.street));
    let house_numbers: Vec<f64> = buildings.house_number.iter().map(|number| number.map_or(-1.0, f64::from)).collect();
    column("houseNumber", &|digest| _ = digest.numbers(&house_numbers));
    column("seed", &|digest| _ = digest.numbers(&buildings.seed));
    if !suffix.is_empty() {
        return;
    }
    column("tiles", &|digest| buildings.tiles.iter().for_each(|tile| _ = digest.numbers(&[tile.start, tile.end])));
    column("arches", &|digest| {
        for (&building, arches) in &buildings.arches {
            digest.number(building as f64).numbers(&arches.iter().flat_map(describe_arch).collect::<Vec<_>>());
        }
    });
    column("name", &|digest| buildings.name.iter().for_each(|(&building, &name)| _ = digest.numbers(&[building as f64, name as f64])));
}

fn describe_road(digest: &mut Digest, road: &Road) {
    let flags = [road.is_bridge, road.is_one_way, road.is_over_water].map(flag);
    digest.numbers(&[
        road.index as f64,
        road.class.into(),
        flags[0],
        flags[1],
        flags[2],
        road.width,
        road.lane_count.into(),
        road.name_index as f64,
    ]);
    digest.numbers(&road.points).numbers(road.heights.as_deref().unwrap_or_default());
    digest.numbers(&[
        road.peak_height,
        road.track_lift,
        road.max_sidewalk_offset.unwrap_or(0.0),
        flag(road.is_dry),
        flag(road.has_own_deck),
        road.nevsky_half.into(),
        flag(road.is_extra_deck),
        flag(road.is_short_network),
    ]);
    digest.numbers(&road.curbs.iter().flat_map(|curb| [curb.side, curb.from, curb.to]).collect::<Vec<_>>());
    for join in road.joins {
        digest.numbers(join.as_ref().map_or(&[], |join| join.as_slice()));
    }
}

fn center_name(center: Option<CenterLine>) -> &'static str {
    match center {
        None => "",
        Some(CenterLine::Approach) => "approach",
        Some(CenterLine::Double) => "double",
        Some(CenterLine::Contraflow) => "contraflow",
        Some(CenterLine::NoPassing) => "noPassing",
    }
}

fn describe_rules(digest: &mut Digest, road: &Road) {
    digest.number(flag(road.rules.is_some()));
    if let Some(rules) = &road.rules {
        digest.number(rules.id as f64).numbers(&optional(rules.direction));
        digest.numbers(&rules.lanes.map_or(vec![], |lanes| vec![lanes.forward, lanes.backward]));
        digest.text(rules.turn_forward.as_deref().unwrap_or_default()).text(rules.turn_backward.as_deref().unwrap_or_default());
        digest.numbers(&[rules.bus_forward.into(), rules.bus_backward.into(), flag(rules.allows_forward), flag(rules.allows_backward)]);
        for node in &rules.nodes {
            digest.numbers(&[node.x, node.y, node.id as f64, node.one_way.into(), node.no_entry.into()]).numbers(&optional(node.setback));
            for rule in &node.restrictions {
                digest.number(rule.direction).text(&rule.restriction).numbers(&optional(rule.to.map(|to| to as f64)));
            }
        }
        digest.number(flag(rules.lines.is_some()));
        if let Some(lines) = &rules.lines {
            let masks = |list: &Option<Vec<u8>>| list.as_ref().map_or(vec![-1.0], |list| list.iter().map(|&mask| mask.into()).collect());
            digest.numbers(&masks(&lines.forward)).numbers(&masks(&lines.backward)).text(center_name(lines.center));
            digest.numbers(&[lines.is_unmarked, lines.is_approach, lines.has_inner_edge, lines.is_partial_pair].map(flag));
            digest.numbers(&optional(lines.inset));
            digest.numbers(&lines.gaps.iter().flat_map(|(&node, &gap)| [node as f64, gap]).collect::<Vec<_>>());
            let seams = lines.seams.iter().flat_map(|seam| {
                let at = [seam.from, seam.to, seam.peer_from, seam.peer_to, seam.low, seam.high, flag(seam.is_double)];
                std::iter::once(seam.peer as f64).chain(at)
            });
            digest.numbers(&seams.collect::<Vec<_>>());
        }
    }
    let crossings = road.controls.crossings.iter();
    let crossings = crossings.flat_map(|c| [c.id as f64, c.x, c.y, c.z, c.angle, c.span, c.kind.into(), c.yellow.into(), c.slope]);
    digest.numbers(&crossings.collect::<Vec<_>>());
    digest.numbers(&road.controls.signals.iter().flat_map(|signal| [signal.x, signal.y, signal.direction.into()]).collect::<Vec<_>>());
    for sign in &road.controls.signs {
        digest.numbers(&[sign.id as f64, sign.x, sign.y, sign.z, sign.angle, sign.space]).text(&sign.key);
    }
}

fn record_city(prints: &mut Prints, city: &City) {
    record(prints, "palette", |digest| city.palette.iter().for_each(|color| _ = digest.numbers(color)));
    record_buildings(prints, &city.buildings, "");
    record(prints, "passages", |digest| {
        for passage in &city.passages {
            digest.number(passage.width).numbers(&passage.path);
            passage.arches.iter().for_each(|&arch| _ = digest.numbers(&describe_spot(arch)));
        }
    });
    record(prints, "archAt", |digest| {
        let mut dice = Dice::new(7);
        for _ in 0..20000 {
            let end = &city.passages[dice.below(city.passages.len() as u32) as usize].path;
            let angle = dice.between(0.0, 6.3);
            let (x, y) = (end[0] + dice.between(-6.0, 6.0), end[1] + dice.between(-6.0, 6.0));
            digest.numbers(&describe_spot(city.arch_index.at(x, y, [js::cos(angle), js::sin(angle)])));
        }
    });
    for (part, roads) in city.roads.chunks(4000).enumerate() {
        record(prints, format!("roads.{}", part * 4000), |digest| roads.iter().for_each(|road| describe_road(digest, road)));
    }
    record(prints, "rules", |digest| city.roads.iter().for_each(|road| describe_rules(digest, road)));
    record(prints, "tram", |digest| city.tram.iter().for_each(|line| _ = digest.numbers(line)));
    record(prints, "rail", |digest| city.rail.iter().for_each(|line| _ = digest.numbers(line)));
    record(prints, "water", |digest| {
        for (&tile, polygons) in &city.water {
            digest.numbers(&[tile as f64, polygons.len() as f64]);
            for polygon in polygons {
                digest.number(flag(polygon.is_hole)).numbers(&polygon.outline).numbers(&polygon.bank_kinds);
            }
        }
    });
    record(prints, "waterLines", |digest| {
        city.water_lines.iter().for_each(|line| _ = digest.number(line.name_index as f64).numbers(&line.points));
    });
    record(prints, "streetNodes", |digest| {
        city.street_nodes.iter().for_each(|node| _ = digest.numbers(&[node.kind.into(), node.x, node.y, node.value.into()]));
    });
    record(prints, "pointsOfInterest", |digest| {
        city.points_of_interest.iter().for_each(|point| _ = digest.numbers(&[point.x, point.y]).text(&point.name));
    });
    record(prints, "greens", |digest| {
        for (&tile, polygons) in &city.greens {
            digest.numbers(&[tile as f64, polygons.len() as f64]);
            for polygon in polygons {
                digest.numbers(&[polygon.kind.into(), flag(polygon.is_hole)]).numbers(&polygon.outline);
            }
        }
    });
    record(prints, "paths", |digest| city.paths.iter().for_each(|path| _ = digest.number(path.kind).numbers(&path.points)));
    record(prints, "names", |digest| city.names.iter().for_each(|name| _ = digest.text(name)));
    record(prints, "houseNumbers", |digest| city.house_numbers.iter().for_each(|name| _ = digest.text(name)));
}

#[test]
fn decode_whole_map_matches_old_game() {
    // Arrange
    let (map, routes) = (client_file("city.bin"), client_file("roads/routes.json"));
    let mut prints = Prints::new();

    // Act
    let started = std::time::Instant::now();
    let decoded = City::decode(&map, &routes).unwrap();
    println!("разбор города: {:?}", started.elapsed());
    record_city(&mut prints, &decoded);
    record_buildings(&mut prints, &City::open(&map, &routes).unwrap().buildings, ".opened");

    // Assert
    let expected: Prints = serde_json::from_value(REFERENCE["prints"].clone()).unwrap();
    let different: Vec<_> = expected.iter().filter(|(name, print)| prints.get(*name) != Some(print)).map(|(name, _)| name).collect();
    assert_eq!(different, Vec::<&String>::new());
    assert_eq!(prints.len(), expected.len());
}
