//! 私有极限状态与大量同点来源；公共输入路径另由集成测试覆盖。
use super::*;
use rcmg_core::{XY, revision::RevisionId};
#[test]
fn revision_exhaustion_cannot_wrap_or_mutate_author_data() {
    let mut owner = Delaunay2::from_points(&[(0, XY::new(-0., 0.))], Default::default()).unwrap();
    owner.revision = RevisionId::new(u64::MAX);
    let before = owner.snapshot(100).unwrap();
    assert_eq!(
        owner.move_point(0, XY::new(-0., 0.)).unwrap().mode,
        DelaunayEditMode::Unchanged
    );
    assert_eq!(
        owner.move_point(0, XY::new(0., 0.)).unwrap_err(),
        DelaunayError::RevisionExhausted
    );
    assert_eq!(
        owner.insert(1, XY::new(1., 1.)).unwrap_err(),
        DelaunayError::RevisionExhausted
    );
    assert_eq!(
        owner.remove(0).unwrap_err(),
        DelaunayError::RevisionExhausted
    );
    assert_eq!(owner.snapshot(100).unwrap(), before);
    assert_eq!(owner.authors[&0].x.to_bits(), (-0.0f64).to_bits());
}
#[test]
fn local_and_rebuild_work_exhaustion_leave_previous_snapshot() {
    for limit in [0, 2048] {
        let mut owner = Delaunay2::from_points(
            &[
                (0, XY::new(0., 0.)),
                (1, XY::new(1., 0.)),
                (2, XY::new(0., 1.)),
            ],
            Default::default(),
        )
        .unwrap();
        owner.options.max_local_star_degree = limit;
        owner.options.max_work = 3;
        let before = owner.snapshot(1000).unwrap();
        assert_eq!(
            owner.move_point(0, XY::new(5., 5.)).unwrap_err(),
            DelaunayError::Capacity
        );
        assert_eq!(owner.snapshot(1000).unwrap(), before);
    }
}
#[test]
fn ten_thousand_reversed_duplicate_sources_do_not_allocate_ten_thousand_sites() {
    let input: alloc::vec::Vec<_> = (0..10000).rev().map(|id| (id, XY::new(-0., 0.))).collect();
    let mut owner = Delaunay2::from_points(&input, Default::default()).unwrap();
    assert_eq!(owner.site_count(), 1);
    assert_eq!(owner.source_count(), 10000);
    assert!(owner.site(500).unwrap().source_ids().eq(0..10000));
    // 删除重复来源只改cohort，不遍历全图；一项公开工作预算足够。
    owner.options.max_work = 1;
    let r = owner.remove(500).unwrap();
    assert_eq!(r.mode, DelaunayEditMode::SourcesOnly);
    assert_eq!(r.work_units, 1);
    assert_eq!(owner.site_count(), 1);
    assert_eq!(owner.source_count(), 9999);
    assert!(
        owner
            .site(0)
            .unwrap()
            .source_ids()
            .eq((0..10000).filter(|id| *id != 500))
    );
}
