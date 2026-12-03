use super::*;

fn x_probability() -> OccupancyNetwork {
    // 显式解析场 sigmoid(x)；不以待测 MC 结果构造期望值。
    OccupancyNetwork {
        layers: vec![MLPLayer {
            weights: vec![vec![1.0, 0.0, 0.0]],
            bias: vec![0.0],
        }],
    }
}

#[test]
fn occupancy_mesh_consumes_public_kernel_and_orients_toward_empty_side() {
    let mesh = x_probability()
        .extract_mesh(
            XYZ::new(-1.0, -2.0, -3.0),
            XYZ::new(1.0, 2.0, 3.0),
            4,
            0.5,
            IsosurfaceLimits::default(),
        )
        .unwrap();
    assert_eq!(mesh.vertices.len(), 16);
    assert_eq!(mesh.triangles.len(), 18);
    let mut area = 0.0;
    for ids in mesh.triangles {
        let [a, b, c] = ids.map(|i| mesh.vertices[i]);
        assert!([a, b, c].iter().all(|p| p[0].abs() < 1e-5));
        let normal_x = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
        assert!(normal_x < 0.0);
        area -= normal_x * 0.5;
    }
    assert!((area - 24.0).abs() < 1e-4);
}

#[test]
fn legacy_occupancy_sampling_is_not_silently_replaced_by_surface_mesh() {
    let points = x_probability().extract_surface(
        XYZ::new(-1.0, -1.0, -1.0),
        XYZ::new(1.0, 1.0, 1.0),
        4,
        0.5,
    );
    assert_eq!(points.len(), 32);
    assert!(points.iter().all(|p| p.x == 0.0 || p.x == 0.5));
}

#[test]
fn occupancy_mesh_rejects_invalid_bounds_and_budget_before_sampling() {
    let network = x_probability();
    let a = XYZ::new(-1.0, -1.0, -1.0);
    let b = XYZ::new(1.0, 1.0, 1.0);
    assert_eq!(
        network.extract_mesh(a, b, 0, 0.5, Default::default()),
        Err(Error::InvalidDimensions)
    );
    assert_eq!(
        network.extract_mesh(a, b, usize::MAX, 0.5, Default::default()),
        Err(Error::Capacity)
    );
    assert_eq!(
        network.extract_mesh(b, a, 3, 0.5, Default::default()),
        Err(Error::InvalidCoordinates)
    );
    assert_eq!(
        network.extract_mesh(a, b, 3, f32::NAN, Default::default()),
        Err(Error::NonFiniteValue)
    );
    assert_eq!(
        network.extract_mesh(
            a,
            b,
            3,
            0.5,
            IsosurfaceLimits {
                max_cells: 7,
                ..Default::default()
            }
        ),
        Err(Error::Capacity)
    );
}
