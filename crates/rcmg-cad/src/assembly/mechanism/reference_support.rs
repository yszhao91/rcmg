//! 原生运动副对稳定几何引用的统一要求。

use crate::assembly::{
    ReferenceGeometryClass, ReferenceRole, ReferenceSupport, reference_support,
};

/// 可由交互工具创建的原生运动副类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeJointRelationKind {
    /// 固定副。
    Fixed,
    /// 旋转副。
    Revolute,
    /// 移动副。
    Prismatic,
    /// 圆柱副。
    Cylindrical,
    /// 平面副。
    Planar,
    /// 球面副。
    Spherical,
    /// 万向副。
    Universal,
    /// 螺旋副。
    Helical,
}

/// 返回运动副两侧局部坐标架的权威几何输入要求。
pub const fn native_joint_reference_roles(
    kind: NativeJointRelationKind,
) -> &'static [ReferenceRole] {
    use ReferenceRole::{Axial, Direction, Planar, Point};
    match kind {
        NativeJointRelationKind::Fixed | NativeJointRelationKind::Planar => &[Planar, Planar],
        NativeJointRelationKind::Revolute
        | NativeJointRelationKind::Cylindrical
        | NativeJointRelationKind::Helical => &[Axial, Axial],
        NativeJointRelationKind::Prismatic => &[Direction, Direction],
        NativeJointRelationKind::Spherical => &[Point, Point],
        NativeJointRelationKind::Universal => &[Axial, Axial, Axial, Axial],
    }
}

/// 使用装配级通用引用内核验证原生运动副输入。
pub fn native_joint_reference_support(
    kind: NativeJointRelationKind,
    geometries: &[ReferenceGeometryClass],
) -> ReferenceSupport {
    reference_support(native_joint_reference_roles(kind), geometries)
}
