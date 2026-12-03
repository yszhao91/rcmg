use super::KdPoint;

/// KD-tree 距离度量。
///
/// `axis_lower_bound_squared` 必须返回跨越分割平面的距离下界，供安全剪枝使用。
pub trait KdMetric<P: KdPoint> {
    fn distance_squared(&self, left: &P, right: &P) -> f32;
    fn axis_lower_bound_squared(&self, delta: f32, axis: usize) -> f32;
}

/// 欧氏距离平方。
#[derive(Debug, Clone, Copy, Default)]
pub struct EuclideanMetric;

impl<P: KdPoint> KdMetric<P> for EuclideanMetric {
    fn distance_squared(&self, left: &P, right: &P) -> f32 {
        (0..P::DIMENSIONS)
            .map(|axis| {
                let delta = left.coordinate(axis) - right.coordinate(axis);
                delta * delta
            })
            .sum()
    }

    fn axis_lower_bound_squared(&self, delta: f32, _axis: usize) -> f32 {
        delta * delta
    }
}
