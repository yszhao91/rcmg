use rcmg_core::XYZ;
use rcmg_mesh::measurement::*;

fn cube(s: f64, t: XYZ<f64>) -> (Vec<XYZ<f64>>, Vec<[usize; 3]>) {
    let p = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 1., 1.],
        [0., 1., 1.],
    ];
    (
        p.map(|a| t + XYZ::new(a[0], a[1], a[2]) * s).to_vec(),
        vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
        ],
    )
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= b.abs().max(1e-300) * 3e-14, "{a} != {b}");
}
#[test]
fn unit_cube_full_tensor_and_surface_oracle() {
    let (p, t) = cube(1., XYZ::ZERO);
    let m = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
    near(m.volume, 1.);
    near(m.surface_area, 6.);
    assert_eq!(m.centroid, XYZ::splat(0.5));
    for x in [
        m.inertia_about_centroid.x_axis.x,
        m.inertia_about_centroid.y_axis.y,
        m.inertia_about_centroid.z_axis.z,
    ] {
        near(x, 1. / 6.);
    }
    assert!(m.inertia_about_centroid.x_axis.y.abs() < 1e-15);
    near(m.inertia_about_origin.x_axis.x, 2. / 3.);
    near(m.inertia_about_origin.x_axis.y, -0.25);
}
#[test]
fn tetrahedron_independent_diagonal_and_product_moments() {
    let p = [
        XYZ::ZERO,
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
        XYZ::new(0., 0., 1.),
    ];
    let t = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let m = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
    near(m.volume, 1. / 6.);
    assert_eq!(m.centroid, XYZ::splat(0.25));
    near(m.inertia_about_centroid.x_axis.x, 1. / 80.);
    near(m.inertia_about_centroid.x_axis.y, 1. / 480.);
}
#[test]
fn translation_scale_and_reversed_orientation() {
    for s in [1e-60, 1e-6, 1., 1000., 1e60] {
        let (p, t) = cube(s, XYZ::ZERO);
        let a = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
        near(a.volume, s * s * s);
        near(a.surface_area, 6. * s * s);
        near(a.inertia_about_centroid.x_axis.x, s.powi(5) / 6.);
        let t: Vec<_> = t.iter().map(|a| [a[0], a[2], a[1]]).collect();
        let b = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
        near(b.boundary_signed_volume, -a.volume);
        assert_eq!(a.centroid, b.centroid);
        assert_eq!(a.inertia_about_centroid, b.inertia_about_centroid);
    }
    let (p, t) = cube(2., XYZ::new(1e10, -1e10, 1e10));
    let a = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
    near(a.volume, 8.);
    near(a.inertia_about_centroid.x_axis.x, 16. / 3.);
    assert_eq!(a.centroid, XYZ::new(1e10 + 1., -1e10 + 1., 1e10 + 1.));
}
#[test]
fn cavity_uses_signed_material_and_weighted_centroid() {
    let (mut p, mut t) = cube(4., XYZ::ZERO);
    let (q, u) = cube(1., XYZ::splat(1.));
    let n = p.len();
    p.extend(q);
    t.extend(u.into_iter().map(|a| [a[0] + n, a[2] + n, a[1] + n]));
    let m = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
    near(m.volume, 63.);
    near(m.surface_area, 102.);
    near(m.centroid.x, (128. - 1.5) / 63.);
}
#[test]
fn surface_centroid_is_area_weighted_and_f32_is_widened() {
    let p = [
        XYZ::new(0_f32, 0., 0.),
        XYZ::new(2., 0., 0.),
        XYZ::new(0., 1., 0.),
    ];
    let m = measure_triangle_surface(&p, &[[0, 1, 2]], MeshMeasureOptions::default()).unwrap();
    near(m.area, 1.);
    near(m.centroid.x, 2. / 3.);
    near(m.centroid.y, 1. / 3.);
    assert_eq!(
        integrate_triangle_boundary(&p, &[[0, 1, 2]], MeshMeasureOptions::default()),
        Err(MeshMeasureError::DegenerateVolume)
    );
}
#[test]
fn invalid_input_has_explicit_error_not_panic_or_origin() {
    let (p, t) = cube(1., XYZ::ZERO);
    let o = MeshMeasureOptions::default();
    assert_eq!(
        measure_triangle_surface::<f64>(&[], &[], o),
        Err(MeshMeasureError::Empty)
    );
    assert_eq!(
        measure_triangle_surface(&p, &[[0, 1, 99]], o),
        Err(MeshMeasureError::InvalidTriangle(0))
    );
    let mut q = p.clone();
    q[2].x = f64::NAN;
    assert_eq!(
        measure_triangle_surface(&q, &t, o),
        Err(MeshMeasureError::NonFiniteVertex(2))
    );
    assert_eq!(
        measure_triangle_surface(
            &p,
            &t,
            MeshMeasureOptions {
                maximum_vertices: 1,
                ..o
            }
        ),
        Err(MeshMeasureError::InputBudget)
    );
    assert_eq!(
        measure_triangle_surface(
            &p,
            &t,
            MeshMeasureOptions {
                volume_tolerance: -1.,
                ..o
            }
        ),
        Err(MeshMeasureError::InvalidOptions)
    );
    assert_eq!(
        measure_triangle_surface(&p, &[[0, 0, 0]], o),
        Err(MeshMeasureError::DegenerateSurface)
    );
}
#[test]
fn work_budget_and_original_cancellation_are_preserved() {
    let (p, t) = cube(1., XYZ::ZERO);
    let o = MeshMeasureOptions::default();
    let mut calls = 0;
    let a = measure_triangle_surface_with_work(
        &p,
        &t,
        MeshMeasureOptions {
            maximum_work: 2,
            ..o
        },
        || {
            calls += 1;
            Ok::<_, u32>(())
        },
    );
    assert_eq!(
        a,
        Err(MeshMeasureWorkError::Measure(MeshMeasureError::WorkBudget))
    );
    assert_eq!(calls, 2);
    let mut calls = 0;
    let a = integrate_triangle_boundary_with_work(&p, &t, o, || {
        calls += 1;
        if calls == 3 { Err(71) } else { Ok(()) }
    });
    assert_eq!(a, Err(MeshMeasureWorkError::Work(71)));
    assert_eq!(calls, 3);
}

#[test]
fn original_offset_cube_and_empty_mass_contract() {
    let (p, t) = cube(1., XYZ::new(10., 20., 30.));
    let m = integrate_triangle_boundary(&p, &t, MeshMeasureOptions::default()).unwrap();
    assert_eq!(m.centroid, XYZ::new(10.5, 20.5, 30.5));
    assert_eq!(
        integrate_triangle_boundary::<f32>(&[], &[], MeshMeasureOptions::default()),
        Err(MeshMeasureError::Empty)
    );
}
