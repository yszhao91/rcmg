//! 2D 草图约束求解器
//!
//! 用于参数化草图建模

#![cfg_attr(not(feature = "std"), no_std)]
#![allow(missing_docs)]

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::solver::{ConstraintSolver, SolverParams};
use super::types::{Constraint, EntityId, GeometricEntity};

/// 草图平面
#[derive(Debug, Clone, Copy)]
pub enum SketchPlane {
    /// XY 平面 (z = 0)
    XY,
    /// XZ 平面 (y = 0)
    XZ,
    /// YZ 平面 (x = 0)
    YZ,
    /// 自定义平面
    Custom {
        origin: XYZ<f32>,
        normal: XYZ<f32>,
        u_axis: XYZ<f32>,
    },
}

impl SketchPlane {
    /// 将 2D 坐标转换为 3D 坐标
    pub fn to_3d(&self, u: f32, v: f32) -> XYZ<f32> {
        match self {
            SketchPlane::XY => XYZ::new(u, v, 0.0),
            SketchPlane::XZ => XYZ::new(u, 0.0, v),
            SketchPlane::YZ => XYZ::new(0.0, u, v),
            SketchPlane::Custom {
                origin,
                normal,
                u_axis,
            } => {
                // 计算 v 轴（垂直于 u 轴和法向量）
                let v_axis = XYZ::new(
                    normal.y * u_axis.z - normal.z * u_axis.y,
                    normal.z * u_axis.x - normal.x * u_axis.z,
                    normal.x * u_axis.y - normal.y * u_axis.x,
                );

                XYZ::new(
                    origin.x + u * u_axis.x + v * v_axis.x,
                    origin.y + u * u_axis.y + v * v_axis.y,
                    origin.z + u * u_axis.z + v * v_axis.z,
                )
            }
        }
    }

    /// 将 3D 坐标投影到 2D 平面
    pub fn to_2d(&self, point: XYZ<f32>) -> (f32, f32) {
        match self {
            SketchPlane::XY => (point.x, point.y),
            SketchPlane::XZ => (point.x, point.z),
            SketchPlane::YZ => (point.y, point.z),
            SketchPlane::Custom {
                origin,
                normal,
                u_axis,
            } => {
                // 计算 v 轴
                let v_axis = XYZ::new(
                    normal.y * u_axis.z - normal.z * u_axis.y,
                    normal.z * u_axis.x - normal.x * u_axis.z,
                    normal.x * u_axis.y - normal.y * u_axis.x,
                );

                let rel = XYZ::new(point.x - origin.x, point.y - origin.y, point.z - origin.z);

                let u = rel.x * u_axis.x + rel.y * u_axis.y + rel.z * u_axis.z;
                let v = rel.x * v_axis.x + rel.y * v_axis.y + rel.z * v_axis.z;

                (u, v)
            }
        }
    }
}

/// 2D 草图实体
#[derive(Debug, Clone)]
pub enum SketchEntity {
    /// 点
    Point { u: f32, v: f32 },
    /// 线段
    Line { start: (f32, f32), end: (f32, f32) },
    /// 圆
    Circle { center: (f32, f32), radius: f32 },
    /// 圆弧
    Arc {
        center: (f32, f32),
        radius: f32,
        start_angle: f32,
        end_angle: f32,
    },
}

impl SketchEntity {
    /// 转换为 3D 几何实体
    pub fn to_3d(&self, plane: &SketchPlane) -> GeometricEntity {
        match self {
            SketchEntity::Point { u, v } => GeometricEntity::Point(plane.to_3d(*u, *v)),
            SketchEntity::Line { start, end } => GeometricEntity::Line {
                start: plane.to_3d(start.0, start.1),
                end: plane.to_3d(end.0, end.1),
            },
            SketchEntity::Circle { center, radius } => {
                let normal = match plane {
                    SketchPlane::XY => XYZ::new(0.0, 0.0, 1.0),
                    SketchPlane::XZ => XYZ::new(0.0, 1.0, 0.0),
                    SketchPlane::YZ => XYZ::new(1.0, 0.0, 0.0),
                    SketchPlane::Custom { normal, .. } => *normal,
                };

                GeometricEntity::Circle {
                    center: plane.to_3d(center.0, center.1),
                    radius: *radius,
                    normal,
                }
            }
            SketchEntity::Arc {
                center,
                radius,
                start_angle,
                end_angle,
            } => {
                let normal = match plane {
                    SketchPlane::XY => XYZ::new(0.0, 0.0, 1.0),
                    SketchPlane::XZ => XYZ::new(0.0, 1.0, 0.0),
                    SketchPlane::YZ => XYZ::new(1.0, 0.0, 0.0),
                    SketchPlane::Custom { normal, .. } => *normal,
                };

                GeometricEntity::Arc {
                    center: plane.to_3d(center.0, center.1),
                    radius: *radius,
                    start_angle: *start_angle,
                    end_angle: *end_angle,
                    normal,
                }
            }
        }
    }
}

/// 2D 草图
pub struct Sketch {
    /// 草图平面
    pub plane: SketchPlane,
    /// 2D 实体
    entities: Vec<SketchEntity>,
    /// 实体 ID 映射
    entity_ids: Vec<EntityId>,
    /// 约束求解器
    solver: ConstraintSolver,
}

/// 草图错误
#[derive(Debug, Clone)]
pub enum SketchError {
    /// 求解失败
    SolveFailed(alloc::string::String),
    /// 实体不存在
    EntityNotFound,
    /// 当前二维草图门面无法无损表示求解器实体。
    UnsupportedEntity(&'static str),
}

impl Sketch {
    /// 创建新草图
    pub fn new(plane: SketchPlane) -> Self {
        Self {
            plane,
            entities: Vec::new(),
            entity_ids: Vec::new(),
            solver: ConstraintSolver::new(),
        }
    }

    /// 设置求解器参数
    pub fn with_solver_params(mut self, params: SolverParams) -> Self {
        self.solver = self.solver.with_params(params);
        self
    }

    /// 添加实体
    pub fn add_entity(&mut self, entity: SketchEntity) -> EntityId {
        let entity_3d = entity.to_3d(&self.plane);
        let id = self.solver.add_entity(entity_3d);
        self.entities.push(entity);
        self.entity_ids.push(id);
        id
    }

    /// 添加约束
    pub fn add_constraint(&mut self, constraint: Constraint) -> Result<(), SketchError> {
        self.solver
            .add_constraint(constraint)
            .map_err(|e| SketchError::SolveFailed(alloc::format!("{:?}", e)))
    }

    /// 固定实体
    pub fn fix_entity(&mut self, id: EntityId) {
        self.solver.fix_entity(id);
    }

    /// 求解草图
    pub fn solve(&mut self) -> Result<(), SketchError> {
        let result = self
            .solver
            .solve()
            .map_err(|e| SketchError::SolveFailed(alloc::format!("{:?}", e)))?;

        if !result.converged {
            return Err(SketchError::SolveFailed(alloc::format!(
                "未收敛，残差: {}",
                result.residual
            )));
        }

        // 更新 2D 实体
        for (i, &id) in self.entity_ids.iter().enumerate() {
            if let Some(entity_3d) = self.solver.get_entity(id) {
                self.entities[i] = self.entity_3d_to_2d(entity_3d)?;
            }
        }

        Ok(())
    }

    /// 将 3D 实体转换回 2D
    fn entity_3d_to_2d(
        &self,
        entity: &GeometricEntity,
    ) -> Result<SketchEntity, SketchError> {
        let entity = match entity {
            GeometricEntity::Point(p) => {
                let (u, v) = self.plane.to_2d(*p);
                SketchEntity::Point { u, v }
            }
            GeometricEntity::Line { start, end } => {
                let start_2d = self.plane.to_2d(*start);
                let end_2d = self.plane.to_2d(*end);
                SketchEntity::Line {
                    start: start_2d,
                    end: end_2d,
                }
            }
            GeometricEntity::Circle { center, radius, .. } => {
                let center_2d = self.plane.to_2d(*center);
                SketchEntity::Circle {
                    center: center_2d,
                    radius: *radius,
                }
            }
            GeometricEntity::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                let center_2d = self.plane.to_2d(*center);
                SketchEntity::Arc {
                    center: center_2d,
                    radius: *radius,
                    start_angle: *start_angle,
                    end_angle: *end_angle,
                }
            }
            GeometricEntity::Curve(_) => {
                return Err(SketchError::UnsupportedEntity(
                    "参数曲线需要由专业草图文档保留原生曲线类型",
                ));
            }
            GeometricEntity::Parameter(_) => {
                return Err(SketchError::UnsupportedEntity(
                    "独立曲线参数不是可绘制的二维草图实体",
                ));
            }
        };
        Ok(entity)
    }

    /// 获取实体数量
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// 获取约束数量
    pub fn constraint_count(&self) -> usize {
        self.solver.constraint_count()
    }

    /// 获取实体
    pub fn get_entity(&self, index: usize) -> Option<&SketchEntity> {
        self.entities.get(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sketch_plane_xy() {
        let plane = SketchPlane::XY;
        let p3d = plane.to_3d(1.0, 2.0);
        assert_eq!(p3d, XYZ::new(1.0, 2.0, 0.0));

        let (u, v) = plane.to_2d(p3d);
        assert!((u - 1.0).abs() < 1e-6);
        assert!((v - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_sketch_plane_xz() {
        let plane = SketchPlane::XZ;
        let p3d = plane.to_3d(1.0, 2.0);
        assert_eq!(p3d, XYZ::new(1.0, 0.0, 2.0));

        let (u, v) = plane.to_2d(p3d);
        assert!((u - 1.0).abs() < 1e-6);
        assert!((v - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_sketch_plane_yz() {
        let plane = SketchPlane::YZ;
        let p3d = plane.to_3d(1.0, 2.0);
        assert_eq!(p3d, XYZ::new(0.0, 1.0, 2.0));

        let (u, v) = plane.to_2d(p3d);
        assert!((u - 1.0).abs() < 1e-6);
        assert!((v - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_sketch_creation() {
        let sketch = Sketch::new(SketchPlane::XY);
        assert_eq!(sketch.entity_count(), 0);
        assert_eq!(sketch.constraint_count(), 0);
    }

    #[test]
    fn test_add_point() {
        let mut sketch = Sketch::new(SketchPlane::XY);
        let entity = SketchEntity::Point { u: 1.0, v: 2.0 };
        let id = sketch.add_entity(entity);
        assert_eq!(id.0, 0);
        assert_eq!(sketch.entity_count(), 1);
    }

    #[test]
    fn test_add_line() {
        let mut sketch = Sketch::new(SketchPlane::XY);
        let entity = SketchEntity::Line {
            start: (0.0, 0.0),
            end: (1.0, 1.0),
        };
        sketch.add_entity(entity);
        assert_eq!(sketch.entity_count(), 1);
    }

    #[test]
    fn test_add_circle() {
        let mut sketch = Sketch::new(SketchPlane::XY);
        let entity = SketchEntity::Circle {
            center: (0.0, 0.0),
            radius: 1.0,
        };
        sketch.add_entity(entity);
        assert_eq!(sketch.entity_count(), 1);
    }

    #[test]
    fn test_sketch_with_constraints() {
        let mut sketch = Sketch::new(SketchPlane::XY);

        let p1 = sketch.add_entity(SketchEntity::Point { u: 0.0, v: 0.0 });
        let p2 = sketch.add_entity(SketchEntity::Point { u: 1.0, v: 0.0 });

        // 固定第一个点
        sketch.fix_entity(p1);

        // 添加距离约束
        let constraint = Constraint::Distance {
            entity_a: p1,
            entity_b: p2,
            distance: 2.0,
        };
        assert!(sketch.add_constraint(constraint).is_ok());

        // 求解
        assert!(sketch.solve().is_ok());
    }

    #[test]
    fn test_entity_to_3d() {
        let plane = SketchPlane::XY;

        let point = SketchEntity::Point { u: 1.0, v: 2.0 };
        let point_3d = point.to_3d(&plane);
        if let GeometricEntity::Point(p) = point_3d {
            assert_eq!(p, XYZ::new(1.0, 2.0, 0.0));
        } else {
            panic!("Expected Point");
        }

        let line = SketchEntity::Line {
            start: (0.0, 0.0),
            end: (1.0, 1.0),
        };
        let line_3d = line.to_3d(&plane);
        if let GeometricEntity::Line { start, end } = line_3d {
            assert_eq!(start, XYZ::new(0.0, 0.0, 0.0));
            assert_eq!(end, XYZ::new(1.0, 1.0, 0.0));
        } else {
            panic!("Expected Line");
        }
    }
}
