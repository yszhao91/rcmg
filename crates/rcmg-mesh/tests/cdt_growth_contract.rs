//! 密集八孔的增长与来源合同；外部work只记录可见检查，不能代表Spade内部翻边复杂度。
#[path = "support/cdt_growth.rs"]
mod support;

use rcmg_mesh::{
    PlanarConstraint, PlanarConstraintError, PlanarConstraintLimits, PlanarConstraintWorkError,
    PolygonTriangulationOptions, triangulate_planar_constraints_with_work,
    triangulate_planar_polygon_with_provenance_and_work,
};
use support::{Fixture, assert_constraint_sources, assert_geometry, assert_polygon_sources};

#[test]
fn dense_eight_hole_growth_keeps_analytic_area_euler_and_original_boundaries() {
    let mut previous = None;
    for samples in [32, 64, 128] {
        let f = Fixture::new(samples);
        let (mut work, mut checkpoints) = (0usize, 0usize);
        let triangles = triangulate_planar_polygon_with_provenance_and_work(
            &f.rings[0],
            &f.rings[1..],
            PolygonTriangulationOptions {
                distance_tolerance: 1.0e-8,
            },
            &mut |amount| {
                work = work.checked_add(amount).unwrap();
                checkpoints += 1;
                Ok::<(), ()>(())
            },
        )
        .unwrap();
        assert_geometry(&f, &triangles.iter().map(|t| t.corners).collect::<Vec<_>>());
        assert_polygon_sources(&f, &triangles);
        // 不对墙钟设脆弱阈值；work是外部合同，不能伪装为后端谓词/翻边计数。
        eprintln!(
            "cdt-growth samples={samples} points={} work={work} checkpoints={checkpoints} previous_work={previous:?}",
            f.points.len()
        );
        assert!(work > 0 && checkpoints > 0);
        previous = Some(work);
    }
}

#[test]
fn nonlocal_point_insertion_keeps_original_source_ids_and_material_domain() {
    let f = Fixture::new(32);
    let count = f.points.len();
    // 37与260互质；只置换存储/插点顺序，几何环连接不变。
    for stride in [1, 37] {
        let order = (0..count).map(|i| (i * stride) % count).collect::<Vec<_>>();
        let mut inverse = vec![usize::MAX; count];
        for (new, &old) in order.iter().enumerate() {
            inverse[old] = new;
        }
        assert!(inverse.iter().all(|&i| i != usize::MAX));
        let points = order.iter().map(|&old| f.points[old]).collect::<Vec<_>>();
        let constraints = f
            .constraints
            .iter()
            .map(|c| PlanarConstraint {
                vertices: c.vertices.map(|old| inverse[old]),
                regions: c.regions,
            })
            .collect::<Vec<_>>();
        let mut work = 0;
        let triangles = triangulate_planar_constraints_with_work(
            &points,
            &constraints,
            f.limits(),
            &mut |amount| {
                work += amount;
                Ok::<(), ()>(())
            },
        )
        .unwrap();
        assert_constraint_sources(&constraints, &triangles);
        let original = triangles
            .iter()
            .map(|t| t.vertices.map(|i| order[i]))
            .collect::<Vec<_>>();
        assert_geometry(&f, &original);
        eprintln!("cdt-order stride={stride} points={count} work={work}");
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Stop {
    checkpoint: usize,
    cause: &'static str,
}

#[test]
fn dense_input_preserves_original_stop_and_source_capacity_errors() {
    let f = Fixture::new(32);
    let mut total = 0;
    triangulate_planar_constraints_with_work(&f.points, &f.constraints, f.limits(), &mut |_| {
        total += 1;
        Ok::<(), Stop>(())
    })
    .unwrap();
    for stop_at in [
        1,
        f.points.len() / 2,
        f.points.len() + 1,
        total / 2,
        total - 1,
        total,
    ] {
        let mut calls = 0;
        let result = triangulate_planar_constraints_with_work(
            &f.points,
            &f.constraints,
            f.limits(),
            &mut |_| {
                calls += 1;
                assert!(calls <= stop_at, "停止后不能继续查询/重试");
                if calls == stop_at {
                    Err(Stop {
                        checkpoint: stop_at,
                        cause: "original-owner",
                    })
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(
            result,
            Err(PlanarConstraintWorkError::Stopped(Stop {
                checkpoint: stop_at,
                cause: "original-owner"
            }))
        );
        assert_eq!(calls, stop_at);
    }
    let small = PlanarConstraintLimits {
        max_triangles: f.limits().max_triangles - 1,
        ..f.limits()
    };
    assert_eq!(
        triangulate_planar_constraints_with_work(&f.points, &f.constraints, small, &mut |_| Ok::<
            (),
            Stop,
        >(
            ()
        )),
        Err(PlanarConstraintWorkError::Geometry(
            PlanarConstraintError::Capacity
        ))
    );
    let mut invalid = f.constraints.clone();
    invalid.last_mut().unwrap().vertices[1] = f.points.len();
    assert_eq!(
        triangulate_planar_constraints_with_work(&f.points, &invalid, f.limits(), &mut |_| Ok::<
            (),
            Stop,
        >(
            ()
        )),
        Err(PlanarConstraintWorkError::Geometry(
            PlanarConstraintError::InvalidConstraint
        ))
    );
}
