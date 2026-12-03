//! 稳定最近对应，等距始终取目标输入的首个；本片不迁空间查询 Owner。
extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

#[derive(Debug, Clone, Copy)]
pub(super) struct Correspondence {
    pub source: XYZ<f64>,
    pub target: XYZ<f64>,
}

pub(super) fn find_correspondences(
    source: &[XYZ<f64>],
    target: &[XYZ<f64>],
) -> Vec<Correspondence> {
    source
        .iter()
        .map(|&source| {
            let mut distance = f64::INFINITY;
            let mut closest = target[0];
            for &candidate in target {
                let next = (source - candidate).length_squared();
                if next < distance {
                    distance = next;
                    closest = candidate;
                }
            }
            Correspondence {
                source,
                target: closest,
            }
        })
        .collect()
}

pub(super) fn compute_error(pairs: &[Correspondence]) -> f64 {
    rcmg_core::FloatScalar::sqrt(
        pairs
            .iter()
            .map(|pair| (pair.source - pair.target).length_squared())
            .sum::<f64>()
            / pairs.len() as f64,
    )
}
