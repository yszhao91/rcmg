//! 独立审查：单格点帽函数和精确二进制积分，不复刻网格八角索引实现。
use rcmg_game::{
    volume::{volume_sampling::try_ray_march, VoxelGrid},
    Vec3,
};
use std::cell::RefCell;

#[test]
fn singleton_grid_matches_separable_tent_on_every_boundary() {
    let mut grid = VoxelGrid::new(1, 1, 1);
    grid.set(0, 0, 0, 8.0);
    let positions = [-1.25_f32, -1.0, -0.75, -0.25, 0.0, 0.25, 0.75, 1.0, 1.25];
    for x in positions {
        for y in positions {
            for z in positions {
                let tent = |p: f32| (1.0 - p.abs()).max(0.0);
                let expected = 8.0 * tent(x) * tent(y) * tent(z);
                assert_eq!(grid.try_sample(x, y, z), Ok(expected), "({x}, {y}, {z})");
            }
        }
    }
}

#[test]
fn extreme_finite_coordinates_are_outside_not_index_overflow() {
    let mut grid = VoxelGrid::new(1, 1, 1);
    grid.set(0, 0, 0, 1.0);
    for value in [f32::MIN, f32::MAX] {
        for position in [[value, 0.0, 0.0], [0.0, value, 0.0], [0.0, 0.0, value]] {
            assert_eq!(
                grid.try_sample(position[0], position[1], position[2]),
                Ok(0.0)
            );
        }
    }
}

#[test]
fn last_interval_and_reverse_ray_use_exact_parameter_lengths() {
    let positions = RefCell::new(Vec::new());
    let integral = try_ray_march(
        Vec3::new(3.0, -1.0, 0.0),
        Vec3::new(-2.0, 0.0, 0.0),
        1.0,
        0.375,
        3,
        |p| {
            positions.borrow_mut().push(p.x);
            // t=0、3/8、3/4 处分别为1/8、1/4、1/2。
            if p.x == 3.0 {
                0.125
            } else if p.x == 2.25 {
                0.25
            } else {
                0.5
            }
        },
    )
    .unwrap();
    assert_eq!(*positions.borrow(), [3.0, 2.25, 1.5]);
    assert_eq!(integral, 0.125 * 0.375 + 0.25 * 0.375 + 0.5 * 0.25);
}
