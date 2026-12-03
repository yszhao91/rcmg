//! 精确缝合原typed错误与有界诊断。
use super::{BRepNonManifoldEdgeUse, BRepOpenBoundaryEdge, BRepOrientationConflictStep};
use alloc::vec::Vec;
use core::fmt;

/// 精确缝合失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactBRepSewingError {
    #[doc = "操作配置无效。"]
    InvalidOptions,
    #[doc = "未提供可处理的输入。"]
    EmptyInput,
    #[doc = "指定来源不存在。"]
    MissingSource,
    #[doc = "拓扑引用无效。"]
    InvalidReference,
    #[doc = "有向边缺少参数曲线。"]
    MissingPCurve,
    #[doc = "共享边改用规范参数方向后，参数曲线无法精确迁移。"]
    InvalidPCurveParameterization,
    /// 结果包含被三张或更多面使用的非流形边。
    NonManifoldEdge {
        /// 非流形结果边。
        edge: usize,
        /// 该边上的全部有向面使用。
        uses: Vec<BRepNonManifoldEdgeUse>,
    },
    /// 结果壳在指定共享边处无法建立一致方向。
    NonOrientableShell {
        /// 产生奇偶冲突的结果边。
        edge: usize,
        /// 已赋方向的第一张面。
        first_face: usize,
        /// 与第一张面产生冲突的相邻面。
        second_face: usize,
        /// 从第一张面回到自身的最小冲突闭环。
        cycle: Vec<BRepOrientationConflictStep>,
    },
    #[doc = "结果壳未闭合。"]
    OpenShell {
        /// 首条开放边，便于定位交线物化或焊接缺口。
        first_edge: usize,
        /// 当前连通分量的开放边总数。
        boundary_edge_count: usize,
        /// 最多前十六条开放边的稳定拓扑与几何证据。
        boundary_edges: Vec<BRepOpenBoundaryEdge>,
    },
    /// 显式缝合对应不存在、非单射、非单跳或与原有向几何不一致。
    InvalidCorrespondence,
    /// 严格边界输入不是有限非零Line/Plane离散拓扑。
    InvalidBoundaryGeometry,
    #[doc = "生成的结果拓扑未通过校验。"]
    InvalidResult,
}

impl fmt::Display for ExactBRepSewingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "B-Rep 缝合选项无效",
            Self::EmptyInput => "B-Rep 缝合没有输入面",
            Self::MissingSource => "B-Rep 缝合来源名称为空",
            Self::InvalidReference => "B-Rep 缝合面、环、边或顶点引用无效",
            Self::MissingPCurve => "B-Rep 缝合面边缺少 p-curve",
            Self::InvalidPCurveParameterization => "B-Rep 缝合无法精确迁移共享边 p-curve 参数域",
            Self::NonManifoldEdge { edge, uses } => {
                return write!(
                    formatter,
                    "B-Rep 缝合产生超过两张邻接面的非流形边 EdgeId({edge}): {uses:?}"
                );
            }
            Self::NonOrientableShell {
                edge,
                first_face,
                second_face,
                cycle,
            } => {
                return write!(
                    formatter,
                    "B-Rep 缝合面集合无法一致定向: EdgeId({edge}) 连接 FaceId({first_face}) 与 FaceId({second_face})，冲突闭环包含 {} 条邻接约束: {cycle:?}",
                    cycle.len(),
                );
            }
            Self::OpenShell {
                first_edge,
                boundary_edge_count,
                boundary_edges,
            } => {
                let decoded = boundary_edges
                    .iter()
                    .map(|edge| {
                        (
                            edge.edge,
                            edge.face,
                            edge.start_bits.map(f32::from_bits),
                            edge.end_bits.map(f32::from_bits),
                        )
                    })
                    .collect::<Vec<_>>();
                return write!(
                    formatter,
                    "B-Rep 缝合结果仍存在开放边界: 首条 EdgeId({first_edge})，共 {boundary_edge_count} 条，样本=(边, 面, 起点, 终点){decoded:?}"
                );
            }
            Self::InvalidCorrespondence => "B-Rep 显式缝合来源对应无效",
            Self::InvalidBoundaryGeometry => "B-Rep 严格缝合边界不是有限非零Line/Plane",
            Self::InvalidResult => "B-Rep 缝合结果拓扑验证失败",
        })
    }
}
