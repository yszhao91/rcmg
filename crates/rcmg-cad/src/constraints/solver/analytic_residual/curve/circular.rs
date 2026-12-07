//! 原可微曲线计算/投影叶；保原输入、分支及单位策略，数学迁移未签收。
use super::*;
pub(super) fn circular_axes<S: DifferentiableScalar>(
    center: XYZ<S>,
    rim: XYZ<S>,
    normal: XYZ<S>,
) -> (XYZ<S>, XYZ<S>) {
    let radial = rim.sub(center);
    let perpendicular = normalize(normal).clone().cross((radial).clone());
    let second = normalize(perpendicular).mul(radial.clone().length_squared().sqrt());
    (radial, second)
}

pub(super) fn circular_point<S: DifferentiableScalar>(
    center: XYZ<S>,
    rim: XYZ<S>,
    normal: XYZ<S>,
    angle: S,
) -> XYZ<S> {
    let (u, v) = circular_axes(center.clone(), rim, normal);
    center
        .add(u.mul(angle.clone().cos()))
        .add(v.mul(angle.sin()))
}

pub(super) fn circular_span<S: DifferentiableScalar>(
    center: XYZ<S>,
    start: XYZ<S>,
    end: XYZ<S>,
    normal: XYZ<S>,
    clockwise: bool,
) -> S {
    let (u, v) = circular_axes(center.clone(), start, normal);
    let relative = end.sub(center);
    let radius = u.clone().dot((u).clone());
    let angle = (relative.clone().dot((v).clone()) / radius.clone())
        .atan2(relative.clone().dot((u).clone()) / radius);
    adjust_span(angle, clockwise)
}

pub(super) fn directed_span<S: DifferentiableScalar>(start: S, end: S, clockwise: bool) -> S {
    adjust_span(end - start, clockwise)
}

pub(super) fn adjust_span<S: DifferentiableScalar>(angle: S, clockwise: bool) -> S {
    let original = angle.value();
    let numeric = if clockwise {
        -(-original).rem_euclid(TAU)
    } else {
        original.rem_euclid(TAU)
    };
    angle + S::constant(numeric - original)
}
