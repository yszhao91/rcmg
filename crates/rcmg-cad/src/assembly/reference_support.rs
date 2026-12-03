//! 装配稳定几何引用的通用角色与能力检查。

use alloc::{format, string::String};

/// 与具体配合、运动副或接触类型无关的几何类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceGeometryClass {
    /// 具有稳定轴线的几何。
    Axial,
    /// 具有轴线和有效半径的旋转轮廓。
    RotationalProfile,
    /// 具有稳定直线方向的几何。
    Linear,
    /// 具有稳定法向的平面几何。
    Planar,
    /// 稳定点几何。
    Point,
    /// 一般可接触曲面。
    Surface,
    /// 完整局部坐标系。
    Frame,
    /// 不属于受支持类别的几何。
    Other,
}

/// 一个领域输入位置要求的几何角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceRole {
    /// 要求轴线引用。
    Axial,
    /// 要求带半径的旋转轮廓引用。
    RotationalProfile,
    /// 要求直线引用。
    Linear,
    /// 要求平面引用。
    Planar,
    /// 要求点引用。
    Point,
    /// 要求可解析稳定方向的引用。
    Direction,
    /// 要求可参与接触的几何引用。
    Contact,
    /// 要求完整坐标系引用。
    Frame,
}

/// 稳定引用序列的能力检查结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceSupport {
    /// 引用数量和几何角色全部满足要求。
    Supported,
    /// 实际引用数量与关系合同不一致。
    EntityCountMismatch {
        /// 合同要求的引用数量。
        required: usize,
        /// 实际提供的引用数量。
        actual: usize,
    },
    /// 指定位置的几何不满足角色要求。
    UnsupportedGeometry {
        /// 不满足要求的零基引用索引。
        index: usize,
        /// 合同要求的几何角色。
        required: ReferenceRole,
        /// 实际解析得到的几何类别。
        actual: ReferenceGeometryClass,
    },
}

impl ReferenceSupport {
    /// 返回适用于命令行、GUI 和 AI 的稳定中文诊断。
    pub fn diagnostic(self) -> String {
        match self {
            Self::Supported => "稳定几何引用受支持".into(),
            Self::EntityCountMismatch { required, actual } =>
                format!("关系需要 {required} 个稳定引用，实际提供 {actual} 个"),
            Self::UnsupportedGeometry { index, required, actual } => format!(
                "第 {} 个稳定引用要求 {}，实际为 {}",
                index + 1, role_label(required), geometry_label(actual),
            ),
        }
    }
}

/// 使用统一角色矩阵检查任意装配关系的稳定几何输入。
pub fn reference_support(
    roles: &[ReferenceRole],
    geometries: &[ReferenceGeometryClass],
) -> ReferenceSupport {
    if roles.len() != geometries.len() {
        return ReferenceSupport::EntityCountMismatch {
            required: roles.len(), actual: geometries.len(),
        };
    }
    for (index, (role, geometry)) in roles.iter().zip(geometries).enumerate() {
        if !supports(*role, *geometry) {
            return ReferenceSupport::UnsupportedGeometry {
                index, required: *role, actual: *geometry,
            };
        }
    }
    ReferenceSupport::Supported
}

const fn supports(role: ReferenceRole, geometry: ReferenceGeometryClass) -> bool {
    use ReferenceGeometryClass::{
        Axial, Frame, Linear, Other, Planar, RotationalProfile,
    };
    match role {
        ReferenceRole::Axial => matches!(geometry, Axial | RotationalProfile),
        ReferenceRole::RotationalProfile => matches!(geometry, RotationalProfile),
        ReferenceRole::Linear => matches!(geometry, Linear),
        ReferenceRole::Planar => matches!(geometry, Planar),
        ReferenceRole::Point => matches!(geometry, ReferenceGeometryClass::Point),
        ReferenceRole::Direction => matches!(geometry, Axial | Linear | Planar | Frame),
        ReferenceRole::Contact => !matches!(geometry, Other | Frame),
        ReferenceRole::Frame => matches!(geometry, Frame),
    }
}

const fn role_label(value: ReferenceRole) -> &'static str { match value {
    ReferenceRole::Axial => "轴类引用", ReferenceRole::Linear => "线性引用",
    ReferenceRole::RotationalProfile => "带半径的旋转轮廓引用",
    ReferenceRole::Planar => "平面引用", ReferenceRole::Point => "点引用",
    ReferenceRole::Direction => "方向引用", ReferenceRole::Contact => "接触几何引用",
    ReferenceRole::Frame => "坐标系引用",
} }

const fn geometry_label(value: ReferenceGeometryClass) -> &'static str { match value {
    ReferenceGeometryClass::Axial => "轴类几何", ReferenceGeometryClass::Linear => "线性几何",
    ReferenceGeometryClass::RotationalProfile => "带半径的旋转轮廓",
    ReferenceGeometryClass::Planar => "平面几何", ReferenceGeometryClass::Point => "点几何",
    ReferenceGeometryClass::Surface => "一般曲面", ReferenceGeometryClass::Frame => "坐标系",
    ReferenceGeometryClass::Other => "不支持的几何",
} }
