//! 重建与显式清理共用的输入、焊接和认证错误。
use core::fmt;
use rcmg_geometry::certified_predicates::PredicateError;

/// 无法保真重建或清理三角边界；失败不发布部分结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopologyRebuildError {
    /// 模型空间焊接长度必须有限、为正，且平方可由原 f32 焊接核表示。
    InvalidTolerance,
    /// 指定面的角点含非有限坐标。
    NonFiniteVertex {
        /// 输入面或网格面的顺序索引。
        face: usize,
    },
    /// 输入面严格共线或重合，不构成有向材料面。
    DegenerateInput {
        /// 输入三角形索引。
        face: usize,
    },
    /// 焊接合并同一面的角点，不能一对一保留源面。
    WeldCollapsed {
        /// 原始面数。
        input_faces: usize,
        /// 焊接后的面数。
        output_faces: usize,
    },
    /// 焊接后角点索引不同，但几何已共线。
    WeldDegenerate {
        /// 与输入顺序一致的面索引。
        face: usize,
    },
    /// 显式清理的网格含无效顶点引用。
    InvalidVertexIndex {
        /// 引用该顶点的面索引。
        face: usize,
        /// 不存在的顶点索引。
        vertex: usize,
    },
    /// 公共几何谓词无法认证当前数值，禁止将未知判为退化。
    PredicateFailed {
        /// 输入面或网格面索引。
        face: usize,
        /// 原几何谓词错误。
        cause: PredicateError,
    },
}

impl fmt::Display for TopologyRebuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => f.write_str("拓扑焊接容差或其平方不可用"),
            Self::NonFiniteVertex { face } => write!(f, "拓扑面{face}含非有限坐标"),
            Self::DegenerateInput { face } => write!(f, "输入拓扑面{face}严格退化"),
            Self::WeldCollapsed {
                input_faces,
                output_faces,
            } => write!(f, "焊接折叠了源面：输入{input_faces}，输出{output_faces}"),
            Self::WeldDegenerate { face } => write!(f, "焊接后拓扑面{face}严格退化"),
            Self::InvalidVertexIndex { face, vertex } => {
                write!(f, "拓扑面{face}引用不存在的顶点{vertex}")
            }
            Self::PredicateFailed { face, cause } => {
                write!(f, "拓扑面{face}的几何认证失败：{cause:?}")
            }
        }
    }
}
