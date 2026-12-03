//! 配合实体定义
//!
//! 定义配合约束可以引用的几何实体类型

extern crate alloc;
use rcmg_core::XYZ;

use super::ComponentId;

/// 配合实体
///
/// 表示配合约束引用的几何实体（面、边、顶点、轴、平面等）
#[derive(Debug, Clone)]
pub struct MateEntity {
    /// 所属组件 ID
    component_id: ComponentId,

    /// 实体类型
    entity_type: EntityType,

    /// 实体 ID（在组件内的唯一标识）
    entity_id: u64,
}

impl MateEntity {
    /// 从完整实体类型和稳定 ID 创建引用。
    pub fn from_type(component_id: ComponentId, entity_type: EntityType, entity_id: u64) -> Self {
        Self { component_id, entity_type, entity_id }
    }
    /// 创建平面面实体
    pub fn planar_face(component_id: ComponentId, face_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Face(FaceType::Planar),
            entity_id: face_id,
        }
    }

    /// 创建圆柱面实体
    pub fn cylindrical_face(component_id: ComponentId, face_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Face(FaceType::Cylindrical),
            entity_id: face_id,
        }
    }

    /// 创建圆锥面实体
    pub fn conical_face(component_id: ComponentId, face_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Face(FaceType::Conical),
            entity_id: face_id,
        }
    }

    /// 创建球面实体
    pub fn spherical_face(component_id: ComponentId, face_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Face(FaceType::Spherical),
            entity_id: face_id,
        }
    }

    /// 创建环面实体
    pub fn toroidal_face(component_id: ComponentId, face_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Face(FaceType::Toroidal),
            entity_id: face_id,
        }
    }

    /// 创建直线边实体
    pub fn linear_edge(component_id: ComponentId, edge_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Edge(EdgeType::Linear),
            entity_id: edge_id,
        }
    }

    /// 创建圆弧边实体
    pub fn circular_edge(component_id: ComponentId, edge_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Edge(EdgeType::Circular),
            entity_id: edge_id,
        }
    }

    /// 创建顶点实体
    pub fn vertex(component_id: ComponentId, vertex_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Vertex,
            entity_id: vertex_id,
        }
    }

    /// 创建轴实体
    pub fn axis(component_id: ComponentId, axis_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Axis,
            entity_id: axis_id,
        }
    }

    /// 创建平面实体（参考平面）
    pub fn plane(component_id: ComponentId, plane_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::Plane,
            entity_id: plane_id,
        }
    }

    /// 创建坐标系实体
    pub fn coordinate_system(component_id: ComponentId, cs_id: u64) -> Self {
        Self {
            component_id,
            entity_type: EntityType::CoordinateSystem,
            entity_id: cs_id,
        }
    }

    /// 获取组件 ID
    pub fn component_id(&self) -> ComponentId {
        self.component_id
    }

    /// 获取实体类型
    pub fn entity_type(&self) -> &EntityType {
        &self.entity_type
    }

    /// 获取实体 ID
    pub fn entity_id(&self) -> u64 {
        self.entity_id
    }

    /// 检查是否为面实体
    pub fn is_face(&self) -> bool {
        matches!(self.entity_type, EntityType::Face(_))
    }

    /// 检查是否为边实体
    pub fn is_edge(&self) -> bool {
        matches!(self.entity_type, EntityType::Edge(_))
    }

    /// 检查是否为顶点实体
    pub fn is_vertex(&self) -> bool {
        matches!(self.entity_type, EntityType::Vertex)
    }

    /// 检查是否为轴实体
    pub fn is_axis(&self) -> bool {
        matches!(self.entity_type, EntityType::Axis)
    }

    /// 检查是否为平面实体
    pub fn is_plane(&self) -> bool {
        matches!(self.entity_type, EntityType::Plane)
    }
}

/// 实体类型
#[derive(Debug, Clone, PartialEq)]
pub enum EntityType {
    /// 面（曲面）
    Face(FaceType),

    /// 边（曲线）
    Edge(EdgeType),

    /// 顶点（点）
    Vertex,

    /// 轴（直线 + 方向）
    Axis,

    /// 平面（参考平面）
    Plane,

    /// 坐标系
    CoordinateSystem,

    /// 点（临时点，不属于几何体）
    Point(XYZ<f32>),

    /// 方向（临时方向）
    Direction(XYZ<f32>),
}

/// 面类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceType {
    /// 平面
    Planar,

    /// 圆柱面
    Cylindrical,

    /// 圆锥面
    Conical,

    /// 球面
    Spherical,

    /// 环面（圆环面）
    Toroidal,

    /// B样条曲面
    BSpline,

    /// NURBS曲面
    NURBS,

    /// 其他曲面
    Other,
}

impl FaceType {
    /// 检查是否为平面
    pub fn is_planar(&self) -> bool {
        matches!(self, FaceType::Planar)
    }

    /// 检查是否为圆柱面
    pub fn is_cylindrical(&self) -> bool {
        matches!(self, FaceType::Cylindrical)
    }

    /// 检查是否为球面
    pub fn is_spherical(&self) -> bool {
        matches!(self, FaceType::Spherical)
    }

    /// 检查是否为旋转曲面
    pub fn is_surface_of_revolution(&self) -> bool {
        matches!(
            self,
            FaceType::Cylindrical | FaceType::Conical | FaceType::Spherical | FaceType::Toroidal
        )
    }
}

/// 边类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeType {
    /// 直线边
    Linear,

    /// 圆弧边
    Circular,

    /// 椭圆弧边
    Elliptical,

    /// B样条曲线
    BSpline,

    /// NURBS曲线
    NURBS,

    /// 其他曲线
    Other,
}

impl EdgeType {
    /// 检查是否为直线
    pub fn is_linear(&self) -> bool {
        matches!(self, EdgeType::Linear)
    }

    /// 检查是否为圆弧
    pub fn is_circular(&self) -> bool {
        matches!(self, EdgeType::Circular)
    }
}

/// 配合实体几何信息
///
/// 用于求解器计算，包含实体的几何属性
#[derive(Debug, Clone)]
pub struct MateEntityGeometry {
    /// 实体引用
    pub entity: MateEntity,

    /// 几何数据
    pub geometry: GeometryData,
}

/// 几何数据
#[derive(Debug, Clone)]
pub enum GeometryData {
    /// 平面数据
    Plane {
        /// 平面上的点
        origin: XYZ<f32>,
        /// 法向量
        normal: XYZ<f32>,
    },

    /// 圆柱面数据
    Cylinder {
        /// 轴线上的点
        axis_origin: XYZ<f32>,
        /// 轴线方向
        axis_direction: XYZ<f32>,
        /// 半径
        radius: f32,
    },

    /// 圆锥面数据
    Cone {
        /// 顶点
        apex: XYZ<f32>,
        /// 轴线方向
        axis_direction: XYZ<f32>,
        /// 半角（弧度）
        half_angle: f32,
    },

    /// 球面数据
    Sphere {
        /// 球心
        center: XYZ<f32>,
        /// 半径
        radius: f32,
    },

    /// 环面数据
    Torus {
        /// 中心
        center: XYZ<f32>,
        /// 轴线方向
        axis_direction: XYZ<f32>,
        /// 主半径
        major_radius: f32,
        /// 次半径
        minor_radius: f32,
    },

    /// 任意参数曲面在稳定参数位置处的接触采样。
    SurfaceSample {
        /// 曲面上的局部接触点。
        point: XYZ<f32>,
        /// 接触点处的局部单位法向。
        normal: XYZ<f32>,
        /// 沿接触法向截面的有符号曲率；无法可靠计算时为空。
        normal_curvature: Option<f32>,
    },

    /// 直线数据
    Line {
        /// 直线上的点
        origin: XYZ<f32>,
        /// 方向
        direction: XYZ<f32>,
    },

    /// 圆弧数据
    Circle {
        /// 圆心
        center: XYZ<f32>,
        /// 法向量
        normal: XYZ<f32>,
        /// 半径
        radius: f32,
    },

    /// 点数据
    Point {
        /// 点坐标
        position: XYZ<f32>,
    },

    /// 轴数据
    Axis {
        /// 轴线上的点
        origin: XYZ<f32>,
        /// 方向
        direction: XYZ<f32>,
    },
}

impl GeometryData {
    /// 获取位置（如果适用）
    pub fn position(&self) -> Option<XYZ<f32>> {
        match self {
            GeometryData::Plane { origin, .. } => Some(*origin),
            GeometryData::Cylinder { axis_origin, .. } => Some(*axis_origin),
            GeometryData::Cone { apex, .. } => Some(*apex),
            GeometryData::Sphere { center, .. } => Some(*center),
            GeometryData::Torus { center, .. } => Some(*center),
            GeometryData::SurfaceSample { point, .. } => Some(*point),
            GeometryData::Line { origin, .. } => Some(*origin),
            GeometryData::Circle { center, .. } => Some(*center),
            GeometryData::Point { position } => Some(*position),
            GeometryData::Axis { origin, .. } => Some(*origin),
        }
    }

    /// 获取方向（如果适用）
    pub fn direction(&self) -> Option<XYZ<f32>> {
        match self {
            GeometryData::Plane { normal, .. } => Some(*normal),
            GeometryData::Cylinder { axis_direction, .. } => Some(*axis_direction),
            GeometryData::Cone { axis_direction, .. } => Some(*axis_direction),
            GeometryData::Torus { axis_direction, .. } => Some(*axis_direction),
            GeometryData::SurfaceSample { normal, .. } => Some(*normal),
            GeometryData::Line { direction, .. } => Some(*direction),
            GeometryData::Circle { normal, .. } => Some(*normal),
            GeometryData::Axis { direction, .. } => Some(*direction),
            _ => None,
        }
    }

    /// 获取半径（如果适用）
    pub fn radius(&self) -> Option<f32> {
        match self {
            GeometryData::Cylinder { radius, .. } => Some(*radius),
            GeometryData::Sphere { radius, .. } => Some(*radius),
            GeometryData::Circle { radius, .. } => Some(*radius),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mate_entity_creation() {
        let entity = MateEntity::planar_face(ComponentId::new(1), 100);

        assert_eq!(entity.component_id(), ComponentId::new(1));
        assert_eq!(entity.entity_id(), 100);
        assert!(entity.is_face());
        assert!(!entity.is_edge());
    }

    #[test]
    fn test_face_type_checks() {
        assert!(FaceType::Planar.is_planar());
        assert!(FaceType::Cylindrical.is_cylindrical());
        assert!(FaceType::Cylindrical.is_surface_of_revolution());
        assert!(!FaceType::Planar.is_surface_of_revolution());
    }

    #[test]
    fn test_geometry_data() {
        let plane = GeometryData::Plane {
            origin: XYZ::new(0.0, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
        };

        assert_eq!(plane.position(), Some(XYZ::new(0.0, 0.0, 0.0)));
        assert_eq!(plane.direction(), Some(XYZ::new(0.0, 0.0, 1.0)));
        assert_eq!(plane.radius(), None);
    }

    #[test]
    fn test_cylinder_geometry() {
        let cylinder = GeometryData::Cylinder {
            axis_origin: XYZ::new(0.0, 0.0, 0.0),
            axis_direction: XYZ::new(0.0, 0.0, 1.0),
            radius: 10.0,
        };

        assert_eq!(cylinder.position(), Some(XYZ::new(0.0, 0.0, 0.0)));
        assert_eq!(cylinder.direction(), Some(XYZ::new(0.0, 0.0, 1.0)));
        assert_eq!(cylinder.radius(), Some(10.0));
    }
}
