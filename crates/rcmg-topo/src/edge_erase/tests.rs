//! 原Topo边界/空图/默认根政策；不以显示线假装作者边。
use crate::*;
use alloc::vec;
use rcmg_core::XYZ;

#[test]
fn native_curve_and_loose_line_are_erasable_without_faces_or_fake_surface() {
    let mut t = BRepTopology::new();
    let a = t.add_vertex(XYZ::new(1., 0., 0.));
    let b = t.add_vertex(XYZ::new(0., 1., 0.));
    let edge = t.add_edge(
        a,
        b,
        CurveGeometry::CircularArc {
            center: XYZ::new(0., 0., 0.),
            normal: XYZ::new(0., 0., 1.),
            reference_direction: XYZ::new(1., 0., 0.),
            radius: 1.,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        },
        (0., core::f32::consts::FRAC_PI_2),
    );
    let p = plan_brep_edge_erase(&t, &[edge], 100).unwrap();
    assert_eq!(p.erased_edges, vec![edge]);
    assert!(p.invalid_faces.is_empty() && p.merged_domains.is_empty() && p.shells.is_empty());
    assert!(matches!(
        plan_brep_edge_erase(&t, &[edge], 1),
        Err(BRepEdgeEraseError::Budget)
    ));
}

#[test]
fn twin_branch_kernel_does_not_cancel_real_closed_leaf_with_twin_in_other_walk() {
    let twins = [Some(1), Some(0), Some(3), Some(2), Some(5), Some(4)];
    let mut marks = [usize::MAX; 6];
    assert_eq!(
        net_twin_walk(&[0, 2, 3], &mut marks, 0, |i| twins[i]).unwrap(),
        vec![0]
    );
    assert_eq!(
        net_twin_walk(&[1, 4], &mut marks, 1, |i| twins[i]).unwrap(),
        vec![1, 4]
    );
    assert!(net_twin_walk(&[0, 0], &mut marks, 2, |i| twins[i]).is_err());
}

#[test]
fn explicit_closed_shell_policy_preserves_default_solid_owner_guard_and_root_maximality() {
    use crate::exact_validation::*;
    let mut t = BRepTopology::new();
    let s = t.add_shell(true);
    assert!(matches!(
        infer_exact_brep_roots(&t),
        Err(ExactBRepRootError::ClosedShellWithoutSolid(_))
    ));
    let policy = ExactBRepRootPolicy::AllowClosedShellRoots;
    assert_eq!(
        infer_exact_brep_roots_with_policy(&t, policy)
            .unwrap()
            .roots(),
        &[ExactTopologyEntity::Shell(s)]
    );
    assert!(validate_exact_brep_roots_with_policy(&t, &[], policy).is_err());
    assert!(
        validate_exact_brep_roots_with_policy(
            &t,
            &[ExactTopologyEntity::Shell(s), ExactTopologyEntity::Shell(s)],
            policy
        )
        .is_err()
    );
    // 根政策不代表这个空closed壳通过完整几何/拓扑审核。
    assert!(!validate_exact_brep(&t, Default::default()).is_valid());
}
