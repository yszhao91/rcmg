//! 原默认选项归一化及初始split出现；无认证/求交或构图算法。
use super::super::{
    intersections::SplitOccurrence,
    types::{PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput},
};
use alloc::{vec, vec::Vec};
pub(super) fn normalized(mut value: PlanarArrangementOptions) -> PlanarArrangementOptions {
    value.tolerance = value.tolerance.max(1.0e-7);
    value.minimum_parameter_span = value.minimum_parameter_span.max(1.0e-9);
    value.minimum_cycle_area = value.minimum_cycle_area.max(0.0);
    value
}

pub(super) fn initial_splits<'a, I, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
) -> Vec<Vec<SplitOccurrence<'a, I>>> {
    inputs
        .iter()
        .map(|input| {
            let (start, end) = input.curve.parameter_range();
            let mut values = vec![
                SplitOccurrence::DomainStart(start),
                SplitOccurrence::DomainEnd(end),
            ];
            if input.curve.is_closed() {
                values.extend((1..4).map(|index| {
                    SplitOccurrence::ClosedAuxiliary(start + (end - start) * index as f32 / 4.0)
                }));
            }
            values
        })
        .collect()
}
