use shared::geometry::MeshBuilder;
use shared::js;

pub fn add_stilt_houses(mesh: &mut MeshBuilder) {
    let concrete_color = [178.0, 172.0, 160.0];
    let dark_concrete = [118.0, 116.0, 110.0];
    mesh.at(-4764.2, 1109.0, -16.8);
    for [from_x, to_x, back_z, front_z] in [
        [-140.4, -1.4, -14.0, 0.4],
        [-326.2, -187.2, -12.4, 2.2],
        [-512.0, -373.1, -10.6, 4.0],
        [-5.2, 48.7, -26.0, -13.1],
        [-193.6, -179.1, -40.0, -11.3],
        [-187.2, -165.6, -32.0, -14.2],
        [-159.9, -139.6, -32.4, -14.3],
        [-147.8, -132.5, -40.4, -11.8],
        [-379.4, -364.9, -38.1, -9.4],
        [-372.7, -351.5, -30.2, -12.3],
        [-345.7, -325.4, -30.6, -12.5],
        [-333.5, -318.3, -38.6, -9.9],
        [-565.3, -550.7, -36.5, -7.8],
        [-558.8, -537.3, -28.4, -10.6],
        [-531.5, -511.3, -28.8, -10.8],
        [-519.4, -504.1, -36.8, -8.2],
    ] {
        let block_length = to_x - from_x;
        let mid_x = (from_x + to_x) / 2.0;
        let is_long = block_length > 100.0;
        let setback = if is_long { 3.6 } else { 2.4 };
        let core_z = (back_z + front_z - (if is_long { 1.2 } else { 0.0 })) / 2.0;
        let core_depth = front_z - back_z - setback * 2.0 + (if is_long { 1.2 } else { 0.0 });
        mesh.block(mid_x, 0.0, core_z, block_length - 3.0, 6.5, core_depth, 2.0, dark_concrete)
            .block(mid_x, 6.1, (back_z + front_z) / 2.0, block_length - 0.8, 0.5, front_z - back_z - 0.8, 15.0, concrete_color)
            .solid(mid_x, core_z, block_length - 3.0, core_depth);
        if is_long {
            for i in 0..34 {
                mesh.block_with_alpha(
                    from_x + 4.0 + i as f64 * 4.0,
                    0.9,
                    front_z - setback - 0.1,
                    2.7,
                    3.6,
                    0.12,
                    18.0,
                    [40.0, 46.0, 50.0],
                    if i % 3 != 0 { 191.0 } else { 240.0 },
                );
            }
        }
        let bays = js::max(2.0, js::round(block_length / 6.0));
        let leg_rows = if is_long { &[front_z - 1.3][..] } else { &[front_z - 1.0, back_z + 1.0] };
        for i in 0..=bays as usize {
            for &leg_z in leg_rows {
                let leg_x = from_x + 1.4 + (block_length - 2.8) * i as f64 / bays;
                mesh.beam([leg_x, 0.0, leg_z], [leg_x, 6.2, leg_z], [0.45, 0.55], [0.65, 0.95], 15.0, concrete_color)
                    .solid(leg_x, leg_z, 1.0, 1.2);
            }
        }
    }
}
