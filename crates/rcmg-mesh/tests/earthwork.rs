//! 与按零线裁剪多边形的独立参考对照，不复用积分内核的三顶点分支。
use rcmg_mesh::measurement::{
    EarthworkGrid, HeightfieldEarthwork, MeshMeasureError as Error, MeshMeasureOptions as Limits,
    MeshMeasureWorkError as Failure,
};

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 2e-12 * b.abs().max(1.0), "{a} vs {b}");
}

#[test]
fn benched_cut_and_embankment_survive_partition_and_translation() {
    let mut x = [-22., -16., -14., -8., -7., -6., 0., 6., 24.];
    let mut a = x.map(|u| -0.5 * u).repeat(3);
    let mut b = [11., 5., 5., -1., -1., 0., 0., 0., -12.].repeat(3);
    for offset in [0., 1_737_400.] {
        x.iter_mut().for_each(|v| *v += offset);
        a.iter_mut().chain(&mut b).for_each(|v| *v += offset);
        let grid = EarthworkGrid::Rectilinear {
            x_m: &x,
            z_m: &[0., 31., 100.],
        };
        let run = |bounds| grid.measure(&a, &b, 1., bounds, Limits::default()).unwrap();
        let full = run([0, 0, 8, 2]);
        near(full.cut_m3, 5250.);
        near(full.fill_m3, 3600.);
        let left = run([0, 0, 3, 2]);
        let right = run([3, 0, 8, 2]);
        near(left.cut_m3 + right.cut_m3, full.cut_m3);
        near(left.fill_m3 + right.fill_m3, full.fill_m3);
        let reverse = grid
            .measure(&b, &a, 1., [0, 0, 8, 2], Limits::default())
            .unwrap();
        near(reverse.cut_m3, full.fill_m3);
        near(reverse.fill_m3, full.cut_m3);
    }
}

fn clipped(h: [f64; 3]) -> f64 {
    let v = [[0., 0., h[0]], [1., 0., h[1]], [0., 1., h[2]]];
    let mut p = Vec::new();
    for i in 0..3 {
        let a = v[i];
        let b = v[(i + 1) % 3];
        if a[2] >= 0. {
            p.push(a)
        }
        if (a[2] > 0. && b[2] < 0.) || (a[2] < 0. && b[2] > 0.) {
            let t = a[2] / (a[2] - b[2]);
            p.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), 0.]);
        }
    }
    (2..p.len())
        .map(|i| {
            let (a, b, c) = (p[0], p[i - 1], p[i]);
            let area = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() * 0.5;
            area * (a[2] + b[2] + c[2]) / 3.
        })
        .sum()
}

const UNIT: EarthworkGrid<'static> = EarthworkGrid::Uniform {
    samples: [2, 2],
    span_m: [1., 1.],
};
#[test]
fn independent_clipping_all_corner_signs() {
    for mut case in 0..7usize.pow(4) {
        let h = [(); 4].map(|_| {
            let n = case % 7;
            case /= 7;
            n as f64 - 3.
        });
        let q = UNIT
            .measure(&[0.; 4], &h, 1., [0, 0, 1, 1], Limits::default())
            .unwrap();
        let [a, b, c, d] = h;
        near(q.fill_m3, clipped([a, b, c]) + clipped([d, c, b]));
        near(q.cut_m3, clipped([-a, -b, -c]) + clipped([-d, -c, -b]));
    }
}

#[test]
fn rejects_invalid_data_and_preserves_cancellation() {
    let grid = EarthworkGrid::Rectilinear {
        x_m: &[0., 1., 3.],
        z_m: &[0., 1.],
    };
    let a = [0.; 6];
    let mut b = a;
    b[5] = f64::NAN;
    let run = |grid: EarthworkGrid, src: &[f64], bounds, limits| {
        grid.measure(&a, src, 1., bounds, limits)
    };
    let all = [0, 0, 2, 1];
    assert_eq!(
        run(grid, &b, [0, 0, 1, 1], Limits::default()),
        Ok(HeightfieldEarthwork::default())
    );
    assert_eq!(
        run(grid, &b, all, Limits::default()),
        Err(Error::NonFiniteVertex(5))
    );
    assert_eq!(
        run(grid, &a[..5], all, Limits::default()),
        Err(Error::InvalidOptions)
    );
    assert_eq!(
        run(grid, &a, [0, 0, 3, 1], Limits::default()),
        Err(Error::InvalidOptions)
    );
    for xs in [[0., 1., 1.], [1., 0., 3.], [0., 1., f64::NAN]] {
        let bad = EarthworkGrid::Rectilinear {
            x_m: &xs,
            z_m: &[0., 1.],
        };
        assert_eq!(
            run(bad, &a, all, Limits::default()),
            Err(Error::InvalidOptions)
        );
    }
    assert_eq!(
        run(
            grid,
            &a,
            all,
            Limits {
                maximum_triangles: 3,
                ..Default::default()
            }
        ),
        Err(Error::InputBudget)
    );
    assert_eq!(
        run(
            grid,
            &a,
            all,
            Limits {
                maximum_work: 1,
                ..Default::default()
            }
        ),
        Err(Error::WorkBudget)
    );
    let mut calls = 0;
    let stop = grid.measure_with_work(&a, &a, 1., all, Limits::default(), || {
        calls += 1;
        if calls == 2 { Err("cancel") } else { Ok(()) }
    });
    assert_eq!(stop, Err(Failure::Work("cancel")));
    assert_eq!(calls, 2);
}

#[test]
fn retains_small_wedge_and_refuses_unrepresentable_volume() {
    let run =
        |h: [f64; 4], scale| UNIT.measure(&[0.; 4], &h, scale, [0, 0, 1, 1], Limits::default());
    let q = run([-1., 1e10, 1e10, 1e10], 1.).unwrap();
    assert!((q.cut_m3 * (1e10_f64 + 1.).powi(2) * 6. - 1.).abs() < 1e-12);
    assert_eq!(run([f64::MAX; 4], 2.), Err(Error::NumericalRange));
    assert_eq!(run([f64::from_bits(1); 4], 1.), Err(Error::NumericalRange));
}

/// 沿 100 km 直线每米一行，设计面和原地面同时增加纵坡。
/// 对照解析断面，验证超长区域的大数平移、条带计量与拼接。
#[test]
fn hundred_km_strip_preserves_quantities() {
    let x = [-22., -16., -14., -8., -7., -6., 0., 6., 24.];
    let z: Vec<_> = (0..=100_000).map(f64::from).collect();
    let existing: Vec<_> = z
        .iter()
        .flat_map(|s| x.map(|u| s / 128. - u / 2.))
        .collect();
    let design: Vec<_> = z
        .iter()
        .flat_map(|s| [11., 5., 5., -1., -1., 0., 0., 0., -12.].map(|h| s / 128. + h))
        .collect();
    let grid = EarthworkGrid::Rectilinear { x_m: &x, z_m: &z };
    let run = |from, to| {
        grid.measure(&existing, &design, 1., [0, from, 8, to], Limits::default())
            .unwrap()
    };
    let full = run(0, 100_000);
    near(full.cut_m3, 5_250_000.);
    near(full.fill_m3, 3_600_000.);
    let mut sum = HeightfieldEarthwork::default();
    for start in (0..100_000).step_by(997) {
        let part = run(start, (start + 997).min(100_000));
        sum.cut_m3 += part.cut_m3;
        sum.fill_m3 += part.fill_m3;
    }
    near(full.cut_m3, sum.cut_m3);
    near(full.fill_m3, sum.fill_m3);
}
