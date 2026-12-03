//! 机械配合引用数量与几何角色的统一能力规范。

pub use crate::assembly::reference_support::{
    ReferenceGeometryClass as MechanicalGeometryClass,
    ReferenceRole as MechanicalReferenceRole,
    ReferenceSupport as MechanicalMateSupport,
};
use crate::assembly::reference_support::reference_support;

/// 需要统一校验的机械或传动关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MechanicalRelationKind {
    /// 齿轮传动。
    Gear,
    /// 皮带或链条传动。
    BeltChain,
    /// 凸轮传动。
    Cam,
    /// 凸轮从动件接触。
    CamFollower,
    /// 铰链运动副。
    Hinge,
    /// 滑块运动副。
    Slider,
    /// 螺旋运动副。
    Screw,
    /// 万向节运动副。
    UniversalJoint,
    /// 齿条齿轮传动。
    RackPinion,
    /// 线性位移耦合。
    LinearCoupler,
}

/// 返回机械关系每个实体位置的权威角色要求。
pub const fn mechanical_reference_roles(
    kind: MechanicalRelationKind,
) -> &'static [MechanicalReferenceRole] {
    use MechanicalReferenceRole::{
        Axial, Contact, Direction, Linear, Planar, RotationalProfile,
    };
    match kind {
        MechanicalRelationKind::Gear | MechanicalRelationKind::BeltChain => &[Axial, Axial],
        MechanicalRelationKind::Cam | MechanicalRelationKind::CamFollower =>
            &[RotationalProfile, Contact],
        MechanicalRelationKind::Hinge => &[Planar, Planar, Axial],
        MechanicalRelationKind::Slider => &[Planar, Planar, Direction],
        MechanicalRelationKind::Screw => &[Planar, Planar, Axial],
        MechanicalRelationKind::UniversalJoint => &[Axial, Axial, Axial, Axial],
        MechanicalRelationKind::RackPinion => &[Axial, Linear],
        MechanicalRelationKind::LinearCoupler => &[Direction, Direction],
    }
}

/// 用同一能力矩阵检查命令、交互工具和求解器输入。
pub fn mechanical_mate_support(
    kind: MechanicalRelationKind,
    geometries: &[MechanicalGeometryClass],
) -> MechanicalMateSupport {
    mate_reference_support(mechanical_reference_roles(kind), geometries)
}

/// 按显式角色序列执行领域无关的配合引用能力检查。
pub fn mate_reference_support(
    roles: &[MechanicalReferenceRole],
    geometries: &[MechanicalGeometryClass],
) -> MechanicalMateSupport {
    reference_support(roles, geometries)
}
