    use super::*;
    use crate::exact_primitives::{
        ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
    };

    #[test]
    fn strict_majority_tolerates_one_spurious_ray() {
        assert_eq!(
            resolve_ray_votes(6, 1),
            Ok(ExactShellPointLocation::Inside)
        );
        assert_eq!(
            resolve_ray_votes(1, 6),
            Ok(ExactShellPointLocation::Outside)
        );
    }

    #[test]
    fn insufficient_or_tied_ray_evidence_is_ambiguous() {
        assert_eq!(
            resolve_ray_votes(1, 1),
            Err(ExactShellClassifierError::AmbiguousPoint)
        );
        assert_eq!(
            resolve_ray_votes(2, 2),
            Err(ExactShellClassifierError::AmbiguousPoint)
        );
    }

    #[test]
    fn adaptive_consensus_stops_only_on_three_unanimous_rays() {
        assert_eq!(unanimous_ray_consensus(2, 0), None);
        assert_eq!(
            unanimous_ray_consensus(3, 0),
            Some(ExactShellPointLocation::Inside)
        );
        assert_eq!(unanimous_ray_consensus(3, 1), None);
    }

    #[test]
    fn certified_shell_bounds_reject_far_points_without_changing_inside_classification() {
        let frame = ExactPrimitiveFrame::from_xy(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )
        .expect("测试标架应有效");
        let topology = ExactPrimitiveFactory::cuboid(
            frame,
            [2.0, 3.0, 4.0],
            ExactPrimitiveOptions::default(),
        )
        .expect("测试立方体应有效");
        let shell_id = topology.solids[0].outer_shell;
        let shell = PreparedAnalyticShell::from_topology(
            &topology,
            shell_id,
            ExactShellClassifierOptions::default(),
        )
        .expect("测试壳应可预处理");

        assert!(shell.certified_bounds.is_some());
        assert_eq!(
            shell.classify_point(XYZ::new(20.0, 20.0, 20.0)),
            Ok(ExactShellPointLocation::Outside)
        );
        assert_eq!(
            shell.classify_point(XYZ::new(1.0, 1.5, 2.0)),
            Ok(ExactShellPointLocation::Inside)
        );
    }
