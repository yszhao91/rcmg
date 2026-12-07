//! 布尔运算模块
//!
//! 提供完整的布尔运算系统：
//! - 面-面求交算法
//! - BSP 树加速结构
//! - 拓扑重建
//! - 点/面分类
//!
//! 参考实现：
//! - OCCT: BRepAlgoAPI_BooleanOperation
//! - CGAL: Polygon_mesh_processing::corefine_and_compute_*

pub mod bsp;
mod cleanup;
mod clip;
pub mod engine;
pub mod intersection;
pub mod surface_intersection;
pub mod topology;
pub mod topology_rebuild;

pub use bsp::{BSPNode as BspNode, BSPTree as BspTree, Face, FaceLocation};
pub use engine::{BooleanEngine, BooleanResult};
pub use intersection::{FaceIntersection, IntersectionCurve, intersect_faces};
pub use surface_intersection::{SurfaceSurfaceIntersection, intersect_surfaces};
pub use topology::{FaceClassification, TopologyBuilder};

// 从 rcmg-spatial 重新导出 BSP 树相关类型
pub use rcmg_spatial::bsp_tree::{BspPlane, PointClassification, Triangle, TriangleClassification};
pub use rcmg_spatial::triangle_split::{SplitResult, split_triangle};

// 从 rcmg-topo 重新导出
pub use rcmg_topo::{PointLocation, TopologyMesh, TopologyValidation, classify_point};

/// 布尔运算错误
#[derive(Debug, Clone)]
pub enum BooleanError {
    /// 无效的输入几何体
    InvalidGeometry,
    /// 求交失败
    IntersectionFailed,
    /// 拓扑重建失败
    TopologyFailed,
    /// 数值错误
    NumericalError,
}

impl core::fmt::Display for BooleanError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidGeometry => write!(f, "无效的输入几何体"),
            Self::IntersectionFailed => write!(f, "求交失败"),
            Self::TopologyFailed => write!(f, "拓扑重建失败"),
            Self::NumericalError => write!(f, "数值错误"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boolean_error_display() {
        let errors = [
            (BooleanError::InvalidGeometry, "无效的输入几何体"),
            (BooleanError::IntersectionFailed, "求交失败"),
            (BooleanError::TopologyFailed, "拓扑重建失败"),
            (BooleanError::NumericalError, "数值错误"),
        ];
        for (error, expected) in errors.iter() {
            assert_eq!(error.to_string(), *expected);
        }
    }

    #[test]
    fn test_boolean_error_clone() {
        let error = BooleanError::InvalidGeometry;
        let cloned = error.clone();
        assert_eq!(error.to_string(), cloned.to_string());
    }
}
