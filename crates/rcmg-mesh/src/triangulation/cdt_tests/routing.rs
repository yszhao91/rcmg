//! 合法旧输入的明确回路与严格约束API拒绝合同。
use super::*;
use crate::{
    PlanarConstraint, PlanarConstraintError, PlanarConstraintLimits, PlanarConstraintWorkError,
    PolygonTriangulationError, triangulate_planar_constraints,
};

fn excluded(fixture: &Fixture) -> CdtExclusion {
    match try_triangulate(&fixture.outer, &fixture.holes, &mut |_| Ok::<(), ()>(())).unwrap() {
        CdtRoute::Accepted(_) => panic!("未获CDT资格不得偷偷改材料或来源"),
        CdtRoute::NotApplicable(reason) => reason,
    }
}

#[test]
fn repeated_occurrences_and_backend_coordinate_range_keep_old_route() {
    let mut no_holes = one_hole();
    no_holes.holes.clear();
    let route = try_triangulate(&no_holes.outer, &no_holes.holes, &mut |_| -> Result<
        (),
        (),
    > {
        panic!("无孔应保旧路由，不新增工作收费");
    })
    .unwrap();
    assert!(matches!(
        route,
        CdtRoute::NotApplicable(CdtExclusion::NoHoles)
    ));
    let mut duplicate = one_hole();
    // 非邻接、同坐标但不同payload的原occurrence。
    let repeated = duplicate.outer[0].point;
    duplicate.outer.insert(
        2,
        Vertex {
            point: repeated,
            payload: 1000,
        },
    );
    assert_eq!(excluded(&duplicate), CdtExclusion::RepeatedPoint);
    let mut range = one_hole();
    range.outer[0].point[0] = f64::from(f32::from_bits(1));
    assert_eq!(excluded(&range), CdtExclusion::CoordinateRange);
}

#[test]
fn exact_t_contact_is_not_implicitly_welded_or_split() {
    let fixture = Fixture::new(
        vec![[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]],
        vec![vec![[0.0, 4.0], [2.0, 5.0], [2.0, 3.0]]],
    );
    assert!(matches!(
        excluded(&fixture),
        CdtExclusion::BoundaryContact | CdtExclusion::NonAtomicConstraint
    ));
}

#[test]
fn nested_and_outside_holes_have_explicit_exclusions() {
    let mut nested = one_hole();
    nested
        .holes
        .push(Fixture::new(hole_rectangle([4.0, 4.0], 0.25), vec![]).outer);
    // 排除只消费原几何；不同环的payload不承担唯一性，不能用payload去重。
    assert_eq!(excluded(&nested), CdtExclusion::NestedHoles);
    let outside = Fixture::new(
        vec![[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]],
        vec![hole_rectangle([10.0, 4.0], 0.5)],
    );
    assert_eq!(excluded(&outside), CdtExclusion::HoleOutside);
}

#[test]
fn crossing_hole_constraints_do_not_gain_material_qualification() {
    let fixture = Fixture::new(
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        vec![
            vec![[2.0, 2.0], [2.0, 6.0], [6.0, 6.0], [6.0, 2.0]],
            vec![[4.0, 1.0], [4.0, 7.0], [5.0, 7.0], [5.0, 1.0]],
        ],
    );
    assert_eq!(excluded(&fixture), CdtExclusion::CrossingConstraint);
}

fn limits() -> PlanarConstraintLimits {
    PlanarConstraintLimits {
        max_vertices: 64,
        max_constraints: 64,
        max_triangles: 128,
    }
}

fn boundary(a: usize, b: usize, region: usize) -> PlanarConstraint<usize> {
    PlanarConstraint {
        vertices: [a, b],
        regions: Some([Some(region), None]),
    }
}

#[test]
fn existing_public_constraint_api_keeps_crossing_conflict_and_capacity_errors() {
    let points = [[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
    let constraints = vec![
        boundary(0, 1, 1),
        boundary(1, 2, 1),
        boundary(2, 3, 1),
        boundary(3, 0, 1),
    ];
    let mut crossing = constraints.clone();
    crossing.extend([
        PlanarConstraint {
            vertices: [0, 2],
            regions: None,
        },
        PlanarConstraint {
            vertices: [1, 3],
            regions: None,
        },
    ]);
    assert_eq!(
        triangulate_planar_constraints(&points, &crossing, limits()),
        Err(PlanarConstraintError::CrossingConstraint)
    );
    let mut conflict = constraints.clone();
    conflict.push(boundary(0, 1, 2));
    assert_eq!(
        triangulate_planar_constraints(&points, &conflict, limits()),
        Err(PlanarConstraintError::ConflictingRegions)
    );
    let small = PlanarConstraintLimits {
        max_triangles: 1,
        ..limits()
    };
    assert_eq!(
        triangulate_planar_constraints(&points, &constraints, small),
        Err(PlanarConstraintError::Capacity)
    );
}

#[test]
fn accepted_backend_failures_are_hard_errors_not_fallback_reasons() {
    // 直接核唯一错误投影；不伪造分配失败、不扩大资源制造Capacity。
    // 本项不代替真实公共Capacity/Conflict及全检查点Stopped的上方回归。
    for reason in [
        PlanarConstraintError::Allocation,
        PlanarConstraintError::Capacity,
        PlanarConstraintError::ConflictingRegions,
        PlanarConstraintError::InvalidVertex,
        PlanarConstraintError::CrossingConstraint,
        PlanarConstraintError::NonAtomicConstraint,
        PlanarConstraintError::EmptyMaterial,
    ] {
        let error = map_constraint_error::<()>(PlanarConstraintWorkError::Geometry(reason));
        assert_eq!(
            error,
            PolygonWorkError::Geometry(PolygonTriangulationError::Constrained(reason))
        );
    }
    assert_eq!(
        map_constraint_error(PlanarConstraintWorkError::Stopped("original stop")),
        PolygonWorkError::Stopped("original stop"),
    );
}
