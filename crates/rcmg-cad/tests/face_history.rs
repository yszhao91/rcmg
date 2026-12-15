//! 两轮真实贯穿切割。按作者键逐一验证拆分、重排、合并、移除、预算与事务。
use rcmg_cad::api::kernel::boolean::*;
use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

fn block(x: f32, y: f32, z: f32, size: [f32; 3]) -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(XYZ::new(x, y, z), XYZ::X, XYZ::Y).unwrap();
    ExactPrimitiveFactory::cuboid(frame, size, ExactPrimitiveOptions::default()).unwrap()
}
fn seed(t: &BRepTopology, k: u8) -> ExactFaceHistory<(u8, usize)> {
    ExactFaceHistory::bind(t, (0..t.faces.len()).map(|i| ((k, i), FaceId(i))), 100).unwrap()
}
#[test]
fn two_perpendicular_cuts_preserve_all_roots() {
    let blank = block(0., 0., 0., [4., 4., 1.]);
    let x = block(1.5, -1., -1., [1., 6., 3.]);
    let y = block(-1., 1.5, -1., [6., 1., 3.]);
    let first = execute_brep_boolean(
        &blank,
        &x,
        ExactBooleanOperation::Difference,
        Default::default(),
    )
    .unwrap();
    let history = first
        .trace_faces(&seed(&blank, 0), &seed(&x, 1), 128)
        .unwrap();
    let second = execute_brep_boolean(
        &first.topology,
        &y,
        ExactBooleanOperation::Difference,
        Default::default(),
    )
    .unwrap();
    let result = second.trace_faces(&history, &seed(&y, 2), 128).unwrap();
    assert_eq!(second.topology.solids.len(), 4);
    for (k, expected) in [
        (0, [2, 2, 2, 2, 4, 4]),
        (1, [0, 0, 0, 0, 2, 2]),
        (2, [0, 0, 0, 0, 2, 2]),
    ] {
        let mut counts = [0; 6];
        for (i, n) in counts.iter_mut().enumerate() {
            let ids = result.resolve(&(k, i)).unwrap();
            assert!(ids.windows(2).all(|w| w[0] < w[1]));
            *n = ids.len();
        }
        counts.sort();
        assert_eq!(counts, expected);
    }
    assert_eq!(result.resolve(&(3, 0)), None);
    assert_eq!(
        second.trace_faces(&history, &seed(&y, 2), 1).unwrap_err(),
        FaceHistoryError::Capacity
    );
    assert_eq!(
        first
            .trace_faces(&seed(&blank, 0), &seed(&x, 0), 128)
            .unwrap_err(),
        FaceHistoryError::DuplicateKey
    );
    assert_eq!(history.resolve(&(2, 0)), None);
}

#[test]
fn replacement_needs_explicit_map_and_deduplicates_merged_descendants() {
    let body = block(0., 0., 0., [1.; 3]);
    let names = seed(&body, 0);
    let mut map = vec![vec![]; 6];
    map[0] = vec![FaceId(3), FaceId(1)];
    map[1] = vec![FaceId(4)];
    map[3] = vec![FaceId(4)];
    let next = names.remap(&body, &map, 32).unwrap();
    assert_eq!(
        next.resolve(&(0, 0)),
        Some([FaceId(1), FaceId(3)].as_slice())
    );
    assert_eq!(
        next.remap(&body, &map, 32).unwrap().resolve(&(0, 0)),
        Some([FaceId(4)].as_slice())
    );
    assert!(next.resolve(&(0, 2)).unwrap().is_empty());
    assert_eq!(
        names.remap(&body, &map[..5], 32).unwrap_err(),
        FaceHistoryError::MissingHistory
    );
    map[0].push(FaceId(6));
    assert_eq!(
        names.remap(&body, &map, 32).unwrap_err(),
        FaceHistoryError::InvalidFace(FaceId(6))
    );
}
