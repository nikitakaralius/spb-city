//! Поручения и ответы переживают пересылку между страницей и воркером без потерь.

use std::fmt::Debug;
use std::sync::Arc;

use canvas::Studio;
use render::tiles::TileLayer;
use shared::city::City;
use shared::parcel::{Wrapping, pack, unpack};
use wincode::{SchemaReadOwned, SchemaWrite};
use world::office::{Done, Errand, Office};
use world::sights::workshop::{Order, Reply, SightsOrder, UnpackOrder};
use world::town::{BuiltTile, TileJob};

fn office() -> Office {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let city = City::open(&read("city.bin"), &read("roads/routes.json")).unwrap();
    Office::new(Arc::new(city), Studio::with_builtin_fonts(), false)
}

fn resend<T: SchemaWrite<Wrapping, Src = T> + SchemaReadOwned<Wrapping, Dst = T>>(value: &T) -> T {
    unpack(&pack(value).unwrap()).unwrap()
}

fn is_same(one: &impl Debug, other: &impl Debug) -> bool {
    format!("{one:?}") == format!("{other:?}")
}

fn carry_out(office: &Office, errand: Errand) -> Vec<Done> {
    let mut all = vec![];
    office
        .carry_out(errand, &mut |done| {
            all.push(done);
            Ok(())
        })
        .unwrap();
    all
}

#[test]
fn resend_built_tiles_keeps_everything() {
    // Arrange
    let mut generator = office().generator();
    let jobs = [TileLayer::City, TileLayer::Detail].into_iter().flat_map(|layer| [2235, 2428].map(|tile| TileJob { layer, tile }));
    let tiles: Vec<BuiltTile> = jobs.map(|job| BuiltTile::build(&mut generator, job)).collect();

    // Act
    let received: Vec<BuiltTile> = tiles.iter().map(resend).collect();

    // Assert
    assert!(tiles.iter().zip(&received).all(|(sent, received)| is_same(sent, received)));
}

#[test]
fn resend_sights_order_builds_same_sights() {
    // Arrange
    let office = office();
    let order = Order::Core { tags: vec![], preview: true };
    let errand = Errand::Sights(SightsOrder { order, at: [52., -60.], ranges: [150., 400.] });

    // Act
    let sent = carry_out(&office, resend(&errand));
    let received: Vec<Done> = sent.iter().map(resend).collect();

    // Assert
    assert!(matches!(sent[..], [Done::Sights(Reply::Preview(_)), Done::Sights(Reply::Core(_)), .., Done::Sights(Reply::NearReady)]));
    assert!(sent.iter().zip(&received).all(|(sent, received)| is_same(sent, received)));
}

#[test]
fn resend_unpack_order_returns_same_mesh() {
    // Arrange
    let office = office();
    let errand = Errand::Sights(SightsOrder { order: Order::Boxes, at: [0., 0.], ranges: [0., 0.] });
    let boxes = carry_out(&office, errand);
    let mesh = shared::geometry::PackedMesh {
        positions: vec![1, 2, 3, 4],
        normals: vec![-1, 0, 1, 0],
        colors: vec![9, 8, 7, 6],
        uvs: vec![-5, 5],
        indices: vec![shared::geometry::PackedIndices::Short(vec![0, 0, 0])],
    };
    let level = city::landmarks::cells::CellLevel::Middle;
    let order = UnpackOrder { entry: 7, level, mesh: Arc::new(shared::geometry::CompressedMesh::new(&mesh)) };

    // Act
    let done = resend(&carry_out(&office, resend(&Errand::Unpack(order)))[0]);

    // Assert
    assert!(matches!(boxes[..], [Done::Sights(Reply::Boxes(_))]));
    let Done::Unpacked(unpacked) = done else { panic!("пришло другое") };
    assert_eq!((unpacked.entry, unpacked.level, unpacked.mesh), (7, level, Some(mesh)));
}
