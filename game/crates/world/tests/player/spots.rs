use world::player::{find_boat_spot, find_clear_spot};

use crate::passes::{numbers, pair, reference};
use crate::street::{Built, Town, open_ground};

#[test]
fn find_boat_spot_near_streets_matches_old_game() {
    // Arrange
    let reference = reference();
    let mut town = Town::new(open_ground(), Built::default());

    for spot in reference["boatSpots"].as_array().unwrap() {
        town.water_level = if spot["isFlooded"] == true { 2.01 } else { -2.2 };
        let [x, y] = pair(&spot["at"]);

        // Act
        let found = find_boat_spot(&town.around(), [x, y, 0.15], [x, y], spot["yaw"].as_f64().unwrap());

        // Assert
        let found = found.map(|found| vec![found.at[0], found.at[1], found.heading]);
        assert_eq!(found, spot["found"].is_array().then(|| numbers(&spot["found"])), "{spot}");
    }
}

#[test]
fn find_clear_spot_near_streets_matches_old_game() {
    // Arrange
    let reference = reference();
    let town = Town::new(open_ground(), Built::default());

    for spot in reference["clearSpots"].as_array().unwrap() {
        // Act
        let found = find_clear_spot(&town.around(), pair(&spot["at"]), spot["radius"].as_f64().unwrap(), |_, _| false);

        // Assert
        assert_eq!(found, spot["found"].is_array().then(|| pair(&spot["found"])), "{spot}");
    }
}
