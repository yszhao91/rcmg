//! 正式薄绑定独立解析面积与来源/布局/预算；原内核回归仍由Topo负责。
use super::{
    offset::{run_offset, run_stroke},
    *,
};
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}")
}
#[test]
fn signed_material_offset_and_zero_keep_normalized_sources() {
    let xy = [0., 0., 10., 0., 10., 6., 0., 6.];
    for (distance, expected) in [(1., 96.), (-1., 32.), (0., 60.), (-4., 0.)] {
        let mut r = run_offset(&xy, &[4], distance, &PlanarOffsetOptions::new(1e-9)).unwrap();
        let m = r.take_material().unwrap();
        let n = r.take_normalized_input().unwrap();
        close(m.area_m2(), expected);
        close(n.area_m2(), 60.);
        assert_eq!(
            r.generated_source_kinds().len(),
            r.generated_coordinates().len() / 2
        );
        assert_eq!(
            r.generated_source_indices().len(),
            r.generated_coordinates().len() / 2
        );
        assert_eq!(r.generated_ends().len(), r.generated_paths().len());
        let bytes = m.output_bytes() as usize
            + n.output_bytes() as usize
            + r.generated_coordinates().len() * 8
            + r.generated_ends().len() * 4
            + r.generated_paths().len() * 4
            + r.generated_source_kinds().len()
            + r.generated_source_indices().len() * 4;
        assert_eq!(r.output_bytes() as usize, bytes);
        assert!(
            n.source_edges()
                .as_chunks::<3>()
                .0
                .iter()
                .all(|e| e[0] == 0 && e[1] == 0 && e[2] < 4)
        );
    }
}
#[test]
fn hole_vanishes_and_neck_splits_through_same_owner() {
    let mut r = run_offset(
        &[
            0., 0., 10., 0., 10., 10., 0., 10., 3., 3., 7., 3., 7., 7., 3., 7.,
        ],
        &[4, 8],
        2.,
        &PlanarOffsetOptions::new(1e-9),
    )
    .unwrap();
    let m = r.take_material().unwrap();
    close(m.area_m2(), 196.);
    assert_eq!(m.ring_ends().len(), 1);
    let xy = [
        0., 0., 4., 0., 4., 1.5, 6., 1.5, 6., 0., 10., 0., 10., 4., 6., 4., 6., 2.5, 4., 2.5, 4.,
        4., 0., 4.,
    ];
    let mut r = run_offset(&xy, &[12], -0.6, &PlanarOffsetOptions::new(1e-9)).unwrap();
    let m = r.take_material().unwrap();
    assert_eq!(m.region_ends().len(), 2);
    close(m.area_m2(), 15.68);
}
#[test]
fn stroke_caps_and_closed_band_are_distinct_from_filled_material() {
    let mut o = PlanarOffsetOptions::new(1e-9);
    for (cap, expected) in [(PlanarCap::Butt, 20.), (PlanarCap::Square, 24.)] {
        o.cap = cap;
        let mut r = run_stroke(&[0., 0., 10., 0.], &[2], false, 1., &o).unwrap();
        close(r.take_material().unwrap().area_m2(), expected);
        assert!(r.take_normalized_input().unwrap().coordinates().is_empty());
    }
    let mut r = run_stroke(&[0., 0., 10., 0., 10., 6., 0., 6.], &[4], true, 1., &o).unwrap();
    let m = r.take_material().unwrap();
    close(m.area_m2(), 64.);
    assert_eq!(m.ring_ends().len(), 2);
}
#[test]
fn empty_single_and_duplicate_paths_keep_original_path_indices() {
    let mut r = run_stroke(
        &[0., 0., 1., 1., 1., 1., 3., 1.],
        &[0, 1, 4],
        false,
        0.5,
        &PlanarOffsetOptions::new(1e-9),
    )
    .unwrap();
    let m = r.take_material().unwrap();
    close(m.area_m2(), 2.);
    assert!(r.generated_paths().iter().all(|&n| n == 2));
    assert!(r.generated_source_indices().iter().all(|&n| n < 3));
    let mut r = run_stroke(&[], &[0, 0], false, 0.5, &PlanarOffsetOptions::new(1e-9)).unwrap();
    assert!(r.take_material().unwrap().coordinates().is_empty());
}
#[test]
fn raw_js_counts_layouts_and_all_result_bytes_are_checked() {
    let xy = [0., 0., 2., 0., 2., 2., 0., 2.];
    for n in [-1., 0.5, f64::NAN, 4294967296.] {
        let mut o = PlanarOffsetOptions::new(1e-9);
        o.max_generated_vertices = n;
        assert!(run_offset(&xy, &[4], 1., &o).is_err());
    }
    assert!(run_offset(&xy, &[3], 1., &PlanarOffsetOptions::new(1e-9)).is_err());
    assert!(run_stroke(&xy, &[3, 2, 4], false, 1., &PlanarOffsetOptions::new(1e-9)).is_err());
    let mut o = PlanarOffsetOptions::new(1e-9);
    let bytes = run_offset(&xy, &[4], 1., &o).unwrap().output_bytes();
    o.max_output_bytes = bytes as f64;
    assert!(run_offset(&xy, &[4], 1., &o).is_ok());
    o.max_output_bytes -= 1.;
    assert!(run_offset(&xy, &[4], 1., &o).is_err());
}
