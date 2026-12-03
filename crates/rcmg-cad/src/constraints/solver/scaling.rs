//! CAD 参数无量纲化使用的区域特征尺度。

use alloc::vec::Vec;

use crate::constraints::types::GeometricEntity;

pub(super) fn extend_scale(target: &mut Vec<f64>, scale: f64, count: usize) {
    target.extend(core::iter::repeat_n(scale, count));
}

pub(super) fn characteristic_length(entities: &[GeometricEntity]) -> f64 {
    let mut minimum = [f64::INFINITY; 3];
    let mut maximum = [f64::NEG_INFINITY; 3];
    let mut include = |point: rcmg_core::XYZ<f32>| {
        for (index, value) in [point.x, point.y, point.z].into_iter().enumerate() {
            minimum[index] = minimum[index].min(f64::from(value));
            maximum[index] = maximum[index].max(f64::from(value));
        }
    };
    for entity in entities {
        match entity {
            GeometricEntity::Point(point) => include(*point),
            GeometricEntity::Line { start, end } => {
                include(*start);
                include(*end);
            }
            GeometricEntity::Circle { center, radius, .. }
            | GeometricEntity::Arc { center, radius, .. } => {
                let extent = rcmg_core::XYZ::new(*radius, *radius, *radius);
                include(*center - extent);
                include(*center + extent);
            }
            GeometricEntity::Curve(curve) => {
                let (start, end) = curve.domain();
                for index in 0..=8 {
                    let parameter = start + (end - start) * index as f32 / 8.0;
                    include(curve.point_at(parameter));
                }
            }
            GeometricEntity::Parameter(_) => {}
        }
    }
    let extent = minimum
        .iter()
        .zip(maximum)
        .filter_map(|(minimum, maximum)| minimum.is_finite().then_some(maximum - minimum))
        .fold(0.0_f64, f64::max);
    if extent.is_finite() && extent > 100.0 {
        extent.min(1.0e12)
    } else {
        1.0
    }
}
