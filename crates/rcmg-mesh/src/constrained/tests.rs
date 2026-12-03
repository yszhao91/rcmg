//! 独立整数/二进制面积oracle，不拿三角化自身给自己作预期。
use super::*;
use alloc::{vec, vec::Vec};

fn limits() -> PlanarConstraintLimits {
    PlanarConstraintLimits {
        max_vertices: 128,
        max_constraints: 128,
        max_triangles: 256,
    }
}
fn boundary(a: usize, b: usize, region: u32) -> PlanarConstraint<u32> {
    PlanarConstraint {
        vertices: [a, b],
        regions: Some([Some(region), None]),
    }
}
fn outer() -> (Vec<[f64; 2]>, Vec<PlanarConstraint<u32>>) {
    (
        vec![[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
        vec![
            boundary(0, 1, 7),
            boundary(1, 2, 7),
            boundary(2, 3, 7),
            boundary(3, 0, 7),
        ],
    )
}
fn area(points: &[[f64; 2]], triangles: &[PlanarConstrainedTriangle<u32>]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.vertices.map(|i| points[i]);
            let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            assert!(twice > 0.0, "输出必须CCW且非零面积");
            twice * 0.5
        })
        .sum()
}

#[test]
fn internal_line_and_hole_keep_author_constraints_without_filling_void_or_showing_diagonals() {
    let (mut points, mut constraints) = outer();
    // 孔为CW；材料永在有向边左侧。内部散线不声明材料切换。
    points.extend([
        [-0.5, -0.5],
        [-0.5, 0.5],
        [0.5, 0.5],
        [0.5, -0.5],
        [1., 0.],
        [1.5, 0.5],
    ]);
    constraints.extend([
        boundary(4, 5, 7),
        boundary(5, 6, 7),
        boundary(6, 7, 7),
        boundary(7, 4, 7),
        PlanarConstraint {
            vertices: [8, 9],
            regions: None,
        },
    ]);
    let result = triangulate_planar_constraints(&points, &constraints, limits()).unwrap();
    assert_eq!(area(&points, &result), 15.0, "4×4外域减1×1真孔");
    let mut uses = [0usize; 9];
    let mut unmarked = 0;
    for triangle in &result {
        assert_eq!(triangle.region, 7);
        let center = triangle.vertices.map(|i| points[i]);
        let x = center.iter().map(|p| p[0]).sum::<f64>() / 3.;
        let y = center.iter().map(|p| p[1]).sum::<f64>() / 3.;
        assert!(!(x.abs() < 0.5 && y.abs() < 0.5), "孔内不得出现材料三角");
        for (opposite, side) in triangle.sides.iter().enumerate() {
            unmarked += usize::from(side.is_empty());
            let actual = [
                triangle.vertices[(opposite + 1) % 3],
                triangle.vertices[(opposite + 2) % 3],
            ];
            for usage in side {
                uses[usage.constraint] += 1;
                let mut original = constraints[usage.constraint].vertices;
                if usage.reversed {
                    original.swap(0, 1);
                }
                assert_eq!(actual, original, "来源必须是真实输入行与方向");
            }
        }
    }
    assert_eq!(&uses[..8], &[1; 8]);
    assert_eq!(uses[8], 2, "内部作者Line的两个材料侧都须有来源");
    assert!(unmarked > 0, "三角内部对角不得冒充作者线");
}

#[test]
fn shared_divider_preserves_two_original_material_region_ids_in_one_cdt() {
    let points = [
        [-2., -1.],
        [0., -1.],
        [2., -1.],
        [2., 1.],
        [0., 1.],
        [-2., 1.],
    ];
    let constraints = [
        boundary(0, 1, 11),
        boundary(1, 2, 22),
        boundary(2, 3, 22),
        boundary(3, 4, 22),
        boundary(4, 5, 11),
        boundary(5, 0, 11),
        PlanarConstraint {
            vertices: [1, 4],
            regions: Some([Some(11), Some(22)]),
        },
    ];
    let result = triangulate_planar_constraints(&points, &constraints, limits()).unwrap();
    assert_eq!(area(&points, &result), 8.0);
    for region in [11, 22] {
        let subset = result
            .iter()
            .filter(|t| t.region == region)
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(area(&points, &subset), 4.0);
    }
    assert_eq!(
        result
            .iter()
            .flat_map(|t| t.sides.iter().flatten())
            .filter(|s| s.constraint == 6)
            .count(),
        2
    );
}

#[test]
fn exact_duplicate_source_rows_keep_both_and_conflicting_domain_rows_reject_atomically() {
    let (points, mut constraints) = outer();
    constraints.push(PlanarConstraint {
        vertices: [1, 0],
        regions: Some([None, Some(7)]),
    });
    let result = triangulate_planar_constraints(&points, &constraints, limits()).unwrap();
    let uses = result
        .iter()
        .flat_map(|t| t.sides.iter().flatten())
        .filter(|s| s.constraint == 0 || s.constraint == 4)
        .collect::<Vec<_>>();
    assert_eq!(uses.len(), 2);
    assert_ne!(uses[0].reversed, uses[1].reversed);
    constraints[4].regions = Some([None, Some(8)]);
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, limits()),
        Err(PlanarConstraintError::ConflictingRegions)
    );
    constraints.pop();
    constraints.pop(); // 故意打开材料边界，不能由后端补假域。
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, limits()),
        Err(PlanarConstraintError::ConflictingRegions)
    );
}

#[test]
fn crossing_and_non_atomic_input_are_explicit_errors_without_backend_split_or_nearweld() {
    let (mut points, mut constraints) = outer();
    points.extend([[-1., -1.], [1., 1.], [-1., 1.], [1., -1.]]);
    constraints.extend([
        PlanarConstraint {
            vertices: [4, 5],
            regions: None,
        },
        PlanarConstraint {
            vertices: [6, 7],
            regions: None,
        },
    ]);
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, limits()),
        Err(PlanarConstraintError::CrossingConstraint)
    );
    let (mut points, constraints) = outer();
    points.push([0., -2.]);
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, limits()),
        Err(PlanarConstraintError::NonAtomicConstraint)
    );
}

#[test]
fn one_ulp_distinct_vertices_remain_distinct_and_exact_duplicate_identity_is_not_arbitrated() {
    let (mut points, constraints) = outer();
    points.extend([[0.5, 0.5], [0.5f64.next_up(), 0.5]]);
    let result = triangulate_planar_constraints(&points, &constraints, limits()).unwrap();
    for vertex in [4, 5] {
        assert!(result.iter().any(|t| t.vertices.contains(&vertex)));
    }
    assert_eq!(area(&points, &result), 16.0);
    points[5] = points[4];
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, limits()),
        Err(PlanarConstraintError::DuplicateVertex)
    );
    points[5] = [f64::NAN, 0.];
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, limits()),
        Err(PlanarConstraintError::InvalidVertex)
    );
}

#[test]
fn original_cancel_and_count_limits_reject_without_partial_output() {
    let (points, constraints) = outer();
    let mut spent = 0;
    let result =
        triangulate_planar_constraints_with_work(&points, &constraints, limits(), &mut |n| {
            spent += n;
            if spent > 3 { Err("cancel") } else { Ok(()) }
        });
    assert_eq!(result, Err(PlanarConstraintWorkError::Stopped("cancel")));
    for budget in [
        PlanarConstraintLimits {
            max_vertices: 3,
            ..limits()
        },
        PlanarConstraintLimits {
            max_constraints: 3,
            ..limits()
        },
        PlanarConstraintLimits {
            max_triangles: 1,
            ..limits()
        },
    ] {
        assert_eq!(
            triangulate_planar_constraints(&points, &constraints, budget),
            Err(PlanarConstraintError::Capacity)
        );
    }
    let mut invalid = constraints.clone();
    invalid[0].vertices = [0, usize::MAX];
    assert_eq!(
        triangulate_planar_constraints(&points, &invalid, limits()),
        Err(PlanarConstraintError::InvalidConstraint)
    );
    let mut no_material = constraints;
    for c in &mut no_material {
        c.regions = None;
    }
    assert_eq!(
        triangulate_planar_constraints(&points, &no_material, limits()),
        Err(PlanarConstraintError::EmptyMaterial)
    );
}
