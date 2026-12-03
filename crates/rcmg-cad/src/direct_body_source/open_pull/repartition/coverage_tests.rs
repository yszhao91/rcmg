//! 业务有向覆盖真值表；不冒充真实38边界构图或完整Source发布验收。
use super::*;

#[test]
fn opposite_material_cancels_only_its_cell_and_void_stays_void() {
    let old = BTreeMap::from([(FaceId(7), Sense::Positive)]);
    let new = BTreeMap::from([(FaceId(102), Sense::Negative)]);
    let p = combine(
        &[Some(FaceId(7)), Some(FaceId(7)), None, None],
        &[Some(FaceId(102)), None, Some(FaceId(102)), None],
        &old,
        &new,
    )
    .unwrap();
    assert_eq!(p.cancelled, [0]);
    assert_eq!(
        p.retained,
        [
            RetainedCell {
                region: 1,
                source: FaceId(7),
                origin: Origin::Existing,
                sense: Sense::Positive
            },
            RetainedCell {
                region: 2,
                source: FaceId(102),
                origin: Origin::Swept,
                sense: Sense::Negative
            },
        ]
    );
}

#[test]
fn face_order_and_simultaneous_world_sense_reversal_do_not_change_cells() {
    for (a, b) in [(3, 90), (90, 3)] {
        for (x, y) in [
            (Sense::Positive, Sense::Negative),
            (Sense::Negative, Sense::Positive),
        ] {
            let p = combine(
                &[Some(FaceId(a)), Some(FaceId(a))],
                &[Some(FaceId(b)), None],
                &BTreeMap::from([(FaceId(a), x)]),
                &BTreeMap::from([(FaceId(b), y)]),
            )
            .unwrap();
            assert_eq!(p.cancelled, [0]);
            assert_eq!(p.retained.len(), 1);
            assert_eq!(p.retained[0].region, 1);
            assert_eq!(p.retained[0].source, FaceId(a));
        }
    }
}

#[test]
fn same_sense_or_unproven_sense_never_turns_into_disjoint() {
    let a = [Some(FaceId(1))];
    let b = [Some(FaceId(2))];
    let old = BTreeMap::from([(FaceId(1), Sense::Positive)]);
    let new = BTreeMap::from([(FaceId(2), Sense::Positive)]);
    assert!(matches!(
        combine(&a, &b, &old, &new),
        Err(Error::SameSenseOverlap)
    ));
    assert!(matches!(
        combine(&a, &b, &old, &BTreeMap::new()),
        Err(Error::MissingSense)
    ));
    assert!(matches!(
        combine(&a, &[], &old, &new),
        Err(Error::BoundaryCount)
    ));
}
