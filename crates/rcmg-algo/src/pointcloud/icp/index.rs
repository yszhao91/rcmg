//! 准备一次的目标索引；最近邻与等距稳定ID均由原Spatial VP-tree负责。
use super::super::{PointCloudError, numerics};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ, reduction::norm};
use rcmg_spatial::vp_tree::{VpMetric, VpTree};

/// 不改变距离单位的原三维欧氏度量投影。
#[derive(Debug)]
pub(super) struct Euclidean;
impl VpMetric<XYZ<f64>> for Euclidean {
    fn distance(&self, a: &XYZ<f64>, b: &XYZ<f64>) -> f64 {
        norm((*a - *b).into_iter())
    }
}

/// 自有、不可变的ICP目标工作索引，可跨多次配准复用；原作者数据不被修改。
/// 来源序号作为本次目标集的稳定ID，不是全局作者身份。更新目标须重新准备。
#[derive(Debug)]
pub struct IcpTarget {
    pub(super) index: VpTree<XYZ<f64>, Euclidean>,
    pub(super) center: XYZ<f64>,
}
impl IcpTarget {
    /// 先检查容量/有限性，复制为f64工作坐标并构建原VP-tree；f32精确提升。
    /// 三个以上点且不能全部重合；共线性由实际拟合的秩检查拒绝。
    pub fn new<T: FloatScalar + Into<f64>>(
        points: &[XYZ<T>],
        maximum_points: usize,
    ) -> Result<Self, PointCloudError> {
        if points.len() > maximum_points {
            return Err(PointCloudError::CapacityExceeded);
        }
        if points.len() < 3 {
            return Err(PointCloudError::InsufficientPoints);
        }
        if points
            .iter()
            .copied()
            .map(numerics::promote)
            .any(|p| !numerics::finite(p))
        {
            return Err(PointCloudError::NonFiniteInput);
        }
        let points: Vec<_> = points.iter().copied().map(numerics::promote).collect();
        let (center, _) = numerics::frame(&points)?;
        let index = VpTree::build(
            points.into_iter().enumerate().map(|(i, p)| (i as u64, p)),
            Euclidean,
        )
        .map_err(|_| PointCloudError::NumericalFailure)?;
        Ok(Self { index, center })
    }
    /// 索引实际持有的目标点数。
    pub fn point_count(&self) -> usize {
        self.index.len()
    }
}
