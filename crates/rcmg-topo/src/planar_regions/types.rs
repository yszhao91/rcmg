//! 区域装配的最小公共数据；只有真实BRep出现位置，不携带作者序列化身份。
use crate::{FaceId, FaceOrientation, FaceSplitOccurrence, LoopId};
use alloc::vec::Vec;
use core::fmt;
use rcmg_surface::PlaneSurface;
/// 原排列的一个有界区域；外环及全部孔洞必须来自同一次认证图和批切分映射。
#[derive(Debug, Clone)]
pub struct PlanarBRepRegion {
    /// 真实外边界；保持原有向出现次序。
    pub outer: Vec<FaceSplitOccurrence>,
    /// 全部内边界，包含材料孔及已有证书的退化点闭行走；后者不贡献平面孔面积。
    /// 每条边/pcurve仍须保留并验证；内嵌有界Face仍作为另一Region独立装配。
    pub inner: Vec<Vec<FaceSplitOccurrence>>,
}
/// 每个区域实际采用的原生参数框和Face sense；不是临时改写既有Face。
#[derive(Debug, Clone, Copy)]
pub struct PlanarBRepRegionFrame {
    /// 原生平面系数；请求pcurve必须在该框中通过整trim认证。
    pub plane: PlaneSurface<f32>,
    /// 保留原材料面的sense，参数框镜像不隐式翻转作者Face。
    pub orientation: FaceOrientation,
}
/// 与输入Region顺序一一对应的真实Face和Loop映射。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanarBRepRegionAssembly {
    /// 每个区域的输出Face；完全未变者复用原Face。
    pub faces: Vec<FaceId>,
    /// 每个区域外环在前、内环随后的Loop身份。
    pub loops: Vec<Vec<LoopId>>,
    /// 仅本次真正新增Face，不包含复用原面。
    pub created_faces: Vec<FaceId>,
    /// 仅本次真正新增Loop，不包含复用原环。
    pub created_loops: Vec<LoopId>,
}
/// 输入图映射、旧pcurve或预算不能被认证时，装配前明确拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarBRepRegionError {
    /// 表/引用/闭合出现位置或平面种类不满足合同。
    InvalidTopology,
    /// native pcurve、范围或旧出现位置不一致。
    InvalidPCurve,
    /// 多个旧环/面具有同一候选身份，不能猜复用哪个。
    AmbiguousIdentity,
    /// 完整输入表、关联和新区域工作量超过显式预算。
    Budget,
}
impl fmt::Display for PlanarBRepRegionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidTopology => "平面区域装配的拓扑/闭环/平面合同无效",
            Self::InvalidPCurve => "平面区域装配的原生pcurve或出现位置无效",
            Self::AmbiguousIdentity => "平面区域装配存在歧义旧身份",
            Self::Budget => "平面区域装配超过表项/关联预算",
        })
    }
}
