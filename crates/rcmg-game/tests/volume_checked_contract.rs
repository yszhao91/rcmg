use rcmg_game::{
    volume::{
        volume_sampling::{try_ray_march, RayMarchError as RayError},
        VoxelGrid, VoxelGridError as GridError,
    },
    Vec3,
};
use std::cell::Cell;

#[test]
fn voxel_creation_rejects_overflow_and_budget_without_allocating() {
    assert!(matches!(
        VoxelGrid::try_new(usize::MAX, 2, 2, usize::MAX),
        Err(GridError::DimensionOverflow)
    ));
    assert!(matches!(
        VoxelGrid::try_new(3, 3, 3, 26),
        Err(GridError::Capacity)
    ));
    let empty = VoxelGrid::try_new(usize::MAX, usize::MAX, 0, 0).unwrap();
    assert!(empty.data.is_empty());
    assert_eq!(empty.try_sample(1.0, 2.0, 3.0), Ok(0.0));
}

#[test]
fn voxel_sampling_detects_invalid_storage_and_used_nonfinite_values() {
    let mut grid = VoxelGrid::new(2, 2, 2);
    grid.data.pop();
    assert_eq!(
        grid.try_sample(0.0, 0.0, 0.0),
        Err(GridError::InvalidStorage)
    );
    grid.data.push(0.0);
    grid.data[0] = f32::NAN;
    assert_eq!(
        grid.try_sample(0.5, 0.0, 0.0),
        Err(GridError::NonFiniteValue)
    );
    assert_eq!(grid.try_sample(1.0, 1.0, 1.0), Ok(0.0));
    assert_eq!(
        grid.try_sample(f32::INFINITY, 0.0, 0.0),
        Err(GridError::NonFiniteCoordinate)
    );
}

#[test]
fn trilinear_sampling_preserves_affine_fields_and_finite_extreme_values() {
    let mut grid = VoxelGrid::new(3, 3, 3);
    for z in 0..3 {
        for y in 0..3 {
            for x in 0..3 {
                grid.set(x, y, z, 2.0 * x as f32 + 3.0 * y as f32 - z as f32);
            }
        }
    }
    assert_eq!(grid.try_sample(0.25, 0.5, 1.75), Ok(0.25));
    grid.data.fill(f32::MAX);
    assert_eq!(grid.try_sample(0.5, 0.5, 0.5), Ok(f32::MAX));
    grid.set(0, 0, 0, -f32::MAX);
    assert_eq!(grid.try_sample(0.5, 0.0, 0.0), Ok(0.0));
}

#[test]
fn ray_validation_and_budget_precede_callbacks() {
    let calls = Cell::new(0usize);
    let sample = |_: Vec3| {
        calls.set(calls.get() + 1);
        0.0
    };
    let direction = Vec3::new(1.0, 0.0, 0.0);
    for step in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(
            try_ray_march(Vec3::ZERO, direction, 1.0, step, 10, sample),
            Err(RayError::InvalidStep)
        );
    }
    assert_eq!(
        try_ray_march(Vec3::ZERO, direction, -1.0, 0.1, 10, sample),
        Err(RayError::InvalidRay)
    );
    assert_eq!(
        try_ray_march(Vec3::ZERO, Vec3::ZERO, 1.0, 0.1, 10, sample),
        Err(RayError::InvalidRay)
    );
    assert_eq!(
        try_ray_march(Vec3::ZERO, direction, 100.0, 0.01, 2, sample),
        Err(RayError::StepBudget)
    );
    assert_eq!(calls.get(), 0);
    assert_eq!(
        try_ray_march(Vec3::ZERO, direction, 0.0, 0.1, 0, sample),
        Ok(0.0)
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn ray_reports_invalid_density_and_unrepresentable_positions() {
    for density in [-0.1, f32::NAN, f32::INFINITY] {
        assert_eq!(
            try_ray_march(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 1.0, 0.5, 4, |_| {
                density
            }),
            Err(RayError::InvalidDensity)
        );
    }
    assert_eq!(
        try_ray_march(
            Vec3::new(f32::MAX, 0.0, 0.0),
            Vec3::new(f32::MAX, 0.0, 0.0),
            3.0,
            1.0,
            3,
            |_| 0.0
        ),
        Err(RayError::PositionOverflow)
    );
}

#[test]
fn ray_preserves_parameter_units_and_caps_density_once() {
    let positions = std::cell::RefCell::new(Vec::new());
    let result = try_ray_march(Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0), 1.0, 0.25, 4, |p| {
        positions.borrow_mut().push(p.x);
        0.5
    });
    assert_eq!(result, Ok(0.5));
    assert_eq!(*positions.borrow(), [0.0, 0.5, 1.0, 1.5]);
    let calls = Cell::new(0usize);
    assert_eq!(
        try_ray_march(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 1.0, 0.5, 2, |_| {
            calls.set(calls.get() + 1);
            2.0
        }),
        Ok(1.0)
    );
    assert_eq!(calls.get(), 1);
}
