//! 一次准备、多次查询的借用参数环；索引与边界、容差和周期不可错配。

use super::{ParameterFaceLocation, classifier::ParameterLoopClassifier, classify_parameter_loop};

/// 借用同一离散边界的参数环查询。
///
/// 不复制或重新采样边界；内部复用面域已有的空间索引与分类实现。
/// 构造不新增几何准入：短环、非法容差或不能使用索引的数值输入仍沿原扫描合同。
/// 借用有效期间不能修改边界，避免出现索引与点数组不一致的状态。
///
/// 对 N 条边，索引适用时需附加 O(N) 存储；构建与查询沿既有 PackedRTree。
/// 大量重叠边界可能使查询退化为扫描，不保证最坏 O(log N) 查询；
/// 索引不适用时保留原 O(N) 扫描。当前构造及查询不提供细粒度取消检查点。
#[derive(Debug)]
pub struct PreparedParameterLoop<'a> {
    boundary: &'a [[f32; 2]],
    u_period: f32,
    tolerance: f32,
    center_u: Option<f32>,
    classifier: Option<ParameterLoopClassifier>,
}

impl<'a> PreparedParameterLoop<'a> {
    /// 绑定边界和原始查询选项；容差仍为调用者给出的参数域单位。
    ///
    /// 周期中心保持原顺序的 f32 累加，不换用更高精度或修改周期归约。
    /// 仅借用边界，但索引构建可能分配 O(N) 额外内存；本入口没有取消回调。
    pub fn new(boundary: &'a [[f32; 2]], u_period: f32, tolerance: f32) -> Self {
        // 索引会使用容差平方和坐标差平方。极端范围保留原扫描行为，
        // 不把索引的不可表示状态当作 Outside，也不拒绝原入口能接收的数据。
        let usable = boundary.len() >= 3
            && tolerance.is_finite()
            && tolerance > 0.0
            && (tolerance * tolerance).is_normal()
            && index_coordinate(tolerance)
            && boundary
                .iter()
                .flatten()
                .all(|value| index_coordinate(*value));
        let center_u = usable
            .then(|| periodic_center(boundary, u_period))
            .flatten();
        let classifier = usable.then(|| ParameterLoopClassifier::build(boundary, tolerance));
        Self {
            boundary,
            u_period,
            tolerance,
            center_u,
            classifier,
        }
    }

    /// 按原容差和奇偶规则分类一点；Boundary 的优先级不变。
    pub fn classify(&self, point: [f32; 2]) -> ParameterFaceLocation {
        let Some(classifier) = &self.classifier else {
            return self.scan(point);
        };
        if !point.into_iter().all(index_coordinate) {
            return self.scan(point);
        }
        let normalized = align_periodic_point(point, self.u_period, self.center_u);
        if !normalized.into_iter().all(index_coordinate) {
            return self.scan(point);
        }
        classifier.classify(normalized, self.boundary, self.tolerance)
    }

    fn scan(&self, point: [f32; 2]) -> ParameterFaceLocation {
        classify_parameter_loop(point, self.boundary, self.u_period, self.tolerance)
    }
}

// 4倍坐标的平方仍有限，给两坐标差、容差扩张与二维平方和保留范围。
// 这是索引数值资格，不是对原始曲线/离散边界的几何有效性认证。
fn index_coordinate(value: f32) -> bool {
    let expanded = value * 4.0;
    value.is_finite() && (expanded * expanded).is_finite()
}

pub(super) fn periodic_center(boundary: &[[f32; 2]], u_period: f32) -> Option<f32> {
    (u_period.is_finite() && u_period > 0.0)
        .then(|| boundary.iter().map(|value| value[0]).sum::<f32>() / boundary.len() as f32)
}

pub(super) fn align_periodic_point(
    mut point: [f32; 2],
    u_period: f32,
    center_u: Option<f32>,
) -> [f32; 2] {
    if let Some(center) = center_u {
        point[0] += ((center - point[0]) / u_period).round() * u_period;
    }
    point
}
