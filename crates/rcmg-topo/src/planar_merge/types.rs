use crate::{
    BRepEdgeEraseError, BRepTopology, CurveGeometry, EdgeId, ExactCompactionError,
    ExactCompactionMap, ExactTopologyEntity, FaceId, PCurveDomainError, ParametricCurve2D,
    PlanarBRepRegionError, exact_validation::ExactBRepRootPolicy,
};
use alloc::vec::Vec;
use core::fmt;
use rcmg_surface::PlaneSurface;

/// 最小原生几何适配；参数投影实现归原Geometry/CAD Owner，拓扑核不复制曲线算法。
pub trait PlanarBRepProjection {
    /// 保留投影Owner的具体错误，不把不支持伪装为未命中。
    type Error;
    /// 认证完整trim并投影到指定原生Plane；范围/曲线身份不能变更。
    fn project(
        &mut self,
        curve: &CurveGeometry,
        range: (f32, f32),
        plane: PlaneSurface<f32>,
    ) -> Result<ParametricCurve2D, Self::Error>;
    /// 从世界长度容差换算目标原生UV容差；禁止把m直接当任意参数轴单位。
    fn parameter_tolerance(&mut self, plane: PlaneSurface<f32>) -> Result<f32, Self::Error>;
    /// 保留原pcurve及t的合同，只在已共面Frame之间变换UV；不能重投影3D支撑代替它。
    fn reframe(
        &mut self,
        curve: &ParametricCurve2D,
        source: PlaneSurface<f32>,
        target: PlaneSurface<f32>,
    ) -> Result<ParametricCurve2D, Self::Error>;
}

/// 聚面事务的显式空间/所有权预算，不决定输入的完整几何有效性。
#[derive(Debug, Clone, Copy)]
pub struct PlanarBRepMergeOptions {
    /// 原表、关联、候选追加及输出的最大表项数。
    pub max_entries: usize,
    /// 保留既有显式根政策，不自动收留孤儿。
    pub root_policy: ExactBRepRootPolicy,
}

/// 原子聚面后的拓扑与不同语义的谱系证据。
#[derive(Debug, Clone)]
pub struct PlanarBRepMergeResult {
    /// 已按原显式根压实的结果，不含退役分隔边/面/PCurve。
    pub topology: BRepTopology,
    /// 原元素的未变复制映射；被聚合的旧面为None，不冒充一对一保留。
    pub unchanged: ExactCompactionMap,
    /// 每个结果面的全部原面来源；与未变复制证据分开表达多对一关系。
    pub face_origins: Vec<Vec<FaceId>>,
    /// 与输入所有权对应的结果根；多个Face根聚为一个时去重。
    pub roots: Vec<ExactTopologyEntity>,
}

/// 聚面失败阶段；任何失败都不修改输入。
#[derive(Debug)]
pub enum PlanarBRepMergeError<E> {
    /// 原表/候选预算不足。
    Budget,
    /// 根、选择、同向共面资格或聚面范围不合法。
    InvalidSelection,
    /// 公共边界计划失败。
    Plan(BRepEdgeEraseError),
    /// 原生曲线投影失败。
    Projection(E),
    /// 真外环/内孔不能获得一致证书。
    Domain(PCurveDomainError),
    /// 公共区域装配失败。
    Assembly(PlanarBRepRegionError),
    /// 公共显式根压实失败。
    Compaction(ExactCompactionError),
    /// 未选择边会被丢弃；拒绝将任意作者线当作分片噪声。
    UnselectedEdge(EdgeId),
}
impl<E: fmt::Display> fmt::Display for PlanarBRepMergeError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Budget => f.write_str("共面聚面超过显式表项预算"),
            Self::InvalidSelection => f.write_str("共面聚面的根/分隔边资格无效"),
            Self::Plan(e) => write!(f, "共面聚面边界计划失败: {e}"),
            Self::Projection(e) => write!(f, "共面聚面原生投影失败: {e}"),
            Self::Domain(e) => write!(f, "共面聚面参数域失败: {e}"),
            Self::Assembly(e) => write!(f, "共面聚面装配失败: {e}"),
            Self::Compaction(e) => write!(f, "共面聚面压实失败: {e}"),
            Self::UnselectedEdge(e) => write!(f, "共面聚面不能退役未选边: {e:?}"),
        }
    }
}
