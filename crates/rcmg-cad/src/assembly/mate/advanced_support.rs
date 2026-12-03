//! 高级装配配合的实体角色与数量规范。

use super::{
    MechanicalGeometryClass, MechanicalMateSupport, MechanicalReferenceRole,
    mate_reference_support,
};

/// 需要多类型稳定引用的高级配合关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvancedRelationKind {
    /// 关于参考平面对称。
    Symmetric,
    /// 槽宽或凸台居中。
    Width,
    /// 点沿路径运动。
    Path,
    /// 标量运动范围限制。
    Limit,
    /// 两个轮廓中心对齐。
    ProfileCenter,
}

/// 返回高级配合中每个实体位置的权威几何角色。
pub const fn advanced_reference_roles(
    kind: AdvancedRelationKind,
) -> &'static [MechanicalReferenceRole] {
    use MechanicalReferenceRole::{Contact, Direction, Planar, Point};
    match kind {
        AdvancedRelationKind::Symmetric => &[Contact, Contact, Planar],
        AdvancedRelationKind::Width => &[Planar, Planar, Planar],
        AdvancedRelationKind::Path => &[Point, Direction],
        AdvancedRelationKind::Limit => &[Direction, Direction],
        AdvancedRelationKind::ProfileCenter => &[Contact, Contact],
    }
}

/// 使用共享角色校验内核检查高级配合输入。
pub fn advanced_mate_support(
    kind: AdvancedRelationKind,
    geometries: &[MechanicalGeometryClass],
) -> MechanicalMateSupport {
    mate_reference_support(advanced_reference_roles(kind), geometries)
}
