//! RCMG 自有物理碰撞体合同。
//!
//! 长度使用米（m）。内部拆分形状验证与包围盒运算；宿主负责自己的容量上限，
//! 该合同不等同于完整窄相碰撞后端。

extern crate alloc;

use alloc::sync::Arc;
use core::fmt;
use rcmg_core::XYZ;

mod bounds;
mod validation;

/// RCMG 物理世界可消费的碰撞形状，所有长度字段均以米（m）表示。
#[derive(Debug, Clone, PartialEq)]
pub enum PhysicsShape {
    /// 球体。
    Sphere {
        /// 球半径（m）。
        radius_m: f32,
    },
    /// 轴向半尺寸盒体，局部坐标轴与刚体姿态一致。
    Box {
        /// XYZ 三轴半尺寸（m）。
        half_extents_m: XYZ<f32>,
    },
    /// 沿局部 Y 轴的胶囊体；`half_height_m` 是两端球心到中点的距离。
    Capsule {
        /// 端部球半径（m）。
        radius_m: f32,
        /// 半圆端部球心距形状中心的距离（m）。
        half_height_m: f32,
    },
    /// 静态三角表面。坐标按 RCMG 米制合同解释。
    TriMesh {
        /// 顶点坐标（m）。
        vertices: alloc::vec::Vec<XYZ<f32>>,
        /// 三角形顶点索引。
        triangles: alloc::vec::Vec<[u32; 3]>,
    },
    /// 静态高度场；样本按 `z * width + x` 行优先排列。
    Heightfield {
        /// 明确区分 X 与 Z 的样本数量。
        resolution: HeightfieldResolution,
        /// 共享的规范无量纲高度样本，按 `z * samples_x + x` 行优先排列。
        heights: Arc<[f32]>,
        /// X/Z 总跨度与单位高度样本对应的垂直跨度（m）。
        scale: HeightfieldScale,
    },
}

/// 高度场样本维度；X 对应列，Z 对应行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeightfieldResolution {
    /// X 方向样本数。
    pub samples_x: u32,
    /// Z 方向样本数。
    pub samples_z: u32,
}

/// 高度场局部坐标尺度，所有长度均为米（m）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightfieldScale {
    /// X 方向总跨度（m）。
    pub span_x_m: f32,
    /// 无量纲高度样本乘以该值后得到垂直坐标（m）。
    pub height_scale_m: f32,
    /// Z 方向总跨度（m）。
    pub span_z_m: f32,
}

/// 碰撞形状或材质合同错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColliderError {
    /// 尺寸或缩放不是正的有限数。
    InvalidDimensions,
    /// 顶点或高度含非有限值。
    NonFiniteGeometry,
    /// 三角网格为空、索引越界或含退化三角形。
    InvalidTriangleMesh,
    /// 高度场分辨率无效或样本数量不匹配。
    InvalidHeightfield,
    /// 摩擦或恢复系数不是有限数。
    InvalidMaterial,
    /// 世界位姿、旋转范数无效，或变换结果超出当前标量可表示范围。
    InvalidTransform,
    /// 输入分量有限，但派生形状范围超出当前f32合同的可表示范围。
    UnrepresentableBounds,
    /// 原Geometry谓词不能认证输入；不能将未知误判为退化。
    GeometryPredicate(
        /// 保留原谓词的失败类别。
        rcmg_geometry::PredicateError,
    ),
}

impl fmt::Display for ColliderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions => formatter.write_str("碰撞体尺寸和尺度必须为正的有限数"),
            Self::NonFiniteGeometry => formatter.write_str("碰撞几何必须全部为有限数"),
            Self::InvalidTriangleMesh => formatter.write_str("三角网格为空、索引越界或包含退化面"),
            Self::InvalidHeightfield => formatter.write_str("高度场分辨率、样本数量或尺度无效"),
            Self::InvalidMaterial => formatter.write_str("碰撞材质摩擦和恢复系数必须是有限数"),
            Self::InvalidTransform => formatter.write_str("碰撞体位姿必须有限且旋转不能为零四元数"),
            Self::UnrepresentableBounds => {
                formatter.write_str("碰撞体派生范围超出当前标量可表示范围")
            }
            Self::GeometryPredicate(source) => {
                write!(formatter, "碰撞面退化判定不能认证：{source}")
            }
        }
    }
}

/// 单刚体碰撞体与物理材质合同。
#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsColliderDescriptor {
    /// 形状及其尺寸（m）。
    pub shape: PhysicsShape,
    /// 是否只产生触发事件、不产生接触冲量。
    pub sensor: bool,
    /// 无量纲表面摩擦系数。
    pub friction: f32,
    /// 无量纲恢复系数，常规取值范围为 `[0, 1]`。
    pub restitution: f32,
}

impl PhysicsColliderDescriptor {
    /// 验证形状和材质字段。
    pub fn validate(&self) -> Result<(), ColliderError> {
        self.shape.validate()?;
        self.material_coefficients()?;
        Ok(())
    }

    /// 返回经物理合同归一化的摩擦与恢复系数。
    ///
    /// 负摩擦截为零，恢复系数截到 `[0, 1]`；非有限输入拒绝。此规则与既有 Xor
    /// 后端行为一致，内部替代引擎和产品适配器共用同一实现。
    pub fn material_coefficients(&self) -> Result<(f32, f32), ColliderError> {
        if !self.friction.is_finite() || !self.restitution.is_finite() {
            return Err(ColliderError::InvalidMaterial);
        }
        Ok((self.friction.max(0.0), self.restitution.clamp(0.0, 1.0)))
    }
}
