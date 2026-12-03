//! 配合引用解析、几何提取与刚体变换适配。

use super::*;

impl AssemblySolver {
    pub(super) fn extract_axis_geometry(
        &self,
        geom: super::mate_entity::GeometryData,
    ) -> AssemblyResult<(XYZ<f32>, XYZ<f32>)> {
        use super::mate_entity::GeometryData;

        match geom {
            GeometryData::Cylinder {
                axis_origin,
                axis_direction,
                ..
            } => Ok((axis_origin, axis_direction)),
            GeometryData::Axis { origin, direction } => Ok((origin, direction)),
            GeometryData::Line { origin, direction } => Ok((origin, direction)),
            _ => Err(AssemblyError::InvalidMateEntity(
                "Expected axis geometry (Cylinder, Axis, or Line)".into(),
            )),
        }
    }

    /// 从权威旋转轮廓引用提取轴线与半径。
    pub(super) fn extract_rotational_profile_geometry(
        &self,
        geom: super::mate_entity::GeometryData,
    ) -> AssemblyResult<(XYZ<f32>, XYZ<f32>, f32)> {
        use super::mate_entity::GeometryData;

        let (origin, direction, radius) = match geom {
            GeometryData::Cylinder {
                axis_origin,
                axis_direction,
                radius,
            } => (axis_origin, axis_direction, radius),
            GeometryData::Circle {
                center,
                normal,
                radius,
            } => (center, normal, radius),
            _ => {
                return Err(AssemblyError::InvalidMateEntity(
                    "旋转轮廓必须提供圆柱面或圆弧几何".into(),
                ));
            }
        };
        if !radius.is_finite() || radius <= 0.0 || direction.length() <= 1.0e-7 {
            return Err(AssemblyError::InvalidMateEntity(
                "旋转轮廓的半径必须为正有限值且轴向不能退化".into(),
            ));
        }
        Ok((origin, direction.normalize(), radius))
    }

    /// 从 GeometryData 提取位置
    pub(super) fn extract_position(
        &self,
        geom: super::mate_entity::GeometryData,
    ) -> AssemblyResult<XYZ<f32>> {
        use super::mate_entity::GeometryData;

        match geom {
            GeometryData::Point { position } => Ok(position),
            GeometryData::Plane { origin, .. } => Ok(origin),
            GeometryData::Cylinder { axis_origin, .. } => Ok(axis_origin),
            GeometryData::Sphere { center, .. } => Ok(center),
            GeometryData::Axis { origin, .. } => Ok(origin),
            GeometryData::Line { origin, .. } => Ok(origin),
            GeometryData::Circle { center, .. } => Ok(center),
            _ => Err(AssemblyError::InvalidMateEntity(
                "Expected geometry with position".into(),
            )),
        }
    }

    /// 解析配合实体的世界空间几何。
    pub(super) fn get_entity_geometry(
        &self,
        assembly: &Assembly,
        comp_id: ComponentId,
        entity: &MateEntity,
    ) -> AssemblyResult<super::mate_entity::GeometryData> {
        use super::mate_entity::{EdgeType, EntityType, FaceType, GeometryData};

        let comp = assembly
            .get_component(comp_id)
            .ok_or(AssemblyError::ComponentNotFound(comp_id))?;

        // 简化实现：根据实体类型返回默认几何数据
        // 实际实现应该从组件的几何模型中查询实体的真实几何信息
        let local_geom = if let Some(geometry) =
            assembly.get_mate_entity_geometry(comp_id, entity.entity_id())
        {
            geometry.clone()
        } else if self.params.require_resolved_geometry {
            return Err(AssemblyError::InvalidMateEntity(alloc::format!(
                "组件 {:?} 的配合实体 {} 没有解析几何",
                comp_id,
                entity.entity_id()
            )));
        } else {
            match entity.entity_type() {
                EntityType::Face(face_type) => match face_type {
                    FaceType::Planar => GeometryData::Plane {
                        origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                        normal: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                    },
                    FaceType::Cylindrical => GeometryData::Cylinder {
                        axis_origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                        axis_direction: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                        radius: 10.0,
                    },
                    FaceType::Spherical => GeometryData::Sphere {
                        center: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                        radius: 10.0,
                    },
                    _ => GeometryData::Plane {
                        origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                        normal: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                    },
                },
                EntityType::Edge(EdgeType::Circular) => GeometryData::Circle {
                    center: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                    normal: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                    radius: 10.0,
                },
                EntityType::Edge(_) => GeometryData::Line {
                    origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                    direction: rcmg_core::XYZ::new(1.0, 0.0, 0.0),
                },
                EntityType::Vertex => GeometryData::Point {
                    position: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                },
                EntityType::Axis => GeometryData::Axis {
                    origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                    direction: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                },
                EntityType::Plane => GeometryData::Plane {
                    origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                    normal: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                },
                EntityType::CoordinateSystem => GeometryData::Axis {
                    origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                    direction: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
                },
                EntityType::Point(pos) => GeometryData::Point { position: *pos },
                EntityType::Direction(dir) => GeometryData::Axis {
                    origin: rcmg_core::XYZ::new(0.0, 0.0, 0.0),
                    direction: *dir,
                },
            }
        };

        // 将局部几何数据变换到全局坐标系
        let global_geom = self.transform_geometry(&local_geom, &comp.transform);

        Ok(global_geom)
    }

    /// 将几何数据从局部坐标系变换到全局坐标系
    pub(super) fn transform_geometry(
        &self,
        geom: &super::mate_entity::GeometryData,
        transform: &CoordinateSystem,
    ) -> super::mate_entity::GeometryData {
        super::super::transform_geometry_data(geom, transform)
    }

    /// 应用四元数旋转到坐标系
    pub(super) fn apply_rotation(
        &self,
        transform: &CoordinateSystem,
        rotation: rcmg_core::Quat<f32>,
    ) -> CoordinateSystem {
        // 旋转各个轴
        let new_x = rotation.mul_vec3(transform.x_axis);
        let new_y = rotation.mul_vec3(transform.y_axis);
        let new_z = rotation.mul_vec3(transform.z_axis);

        CoordinateSystem::new(transform.origin, new_x, new_y, new_z)
    }
}
