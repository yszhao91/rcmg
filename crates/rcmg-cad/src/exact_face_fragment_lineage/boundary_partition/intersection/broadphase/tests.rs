use super::candidate_pairs;
use crate::exact_face_fragment_lineage::boundary_partition::intersection::Sample;

fn samples(count: usize, offset_u: f32, offset_v: f32) -> Vec<Sample> {
    (0..count)
        .map(|index| Sample {
            parameter: index as f32,
            point: [offset_u + index as f32 * 0.01, offset_v],
        })
        .collect()
}

#[test]
fn high_segment_sparse_curves_produce_no_candidates() {
    let first = samples(4097, 0.0, 0.0);
    let second = samples(4097, 0.0, 10.0);

    assert!(
        candidate_pairs(&first, &second, 0.0, 1.0e-6, usize::MAX)
            .expect("稀疏 broadphase 不应耗尽预算")
            .is_empty()
    );
}

#[test]
fn seam_shifted_segments_remain_candidates() {
    let period = core::f32::consts::TAU;
    let first = [
        Sample {
            parameter: 0.0,
            point: [period - 0.08, 0.0],
        },
        Sample {
            parameter: 1.0,
            point: [period, 1.0],
        },
    ];
    let second = [
        Sample {
            parameter: 0.0,
            point: [-0.08, 0.0],
        },
        Sample {
            parameter: 1.0,
            point: [0.0, 1.0],
        },
    ];

    let candidates = candidate_pairs(&first, &second, period, 1.0e-6, usize::MAX)
        .expect("周期候选不应耗尽预算");
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].first, 0);
    assert_eq!(candidates[0].second, 0);
}

#[test]
fn dense_overlap_stops_before_materializing_unbounded_pairs() {
    let repeated = (0..34)
        .map(|index| Sample {
            parameter: index as f32,
            point: [(index % 2) as f32, 0.0],
        })
        .collect::<Vec<_>>();

    assert_eq!(
        candidate_pairs(&repeated, &repeated, 0.0, 1.0e-6, 64),
        Err(65)
    );
}
