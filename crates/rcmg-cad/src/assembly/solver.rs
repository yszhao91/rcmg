//! 装配求解器
//!
//! 提供专业级装配约束求解能力：
//! - 刚体变换求解（6 DOF）
//! - 配合约束雅可比矩阵
//! - 自由度分析
//! - 多种求解策略
//! - 拖拽求解

extern crate alloc;
use super::mate_entity;
use super::{CamType, ComponentState, LimitType};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_core::{Mat3, Quat, XYZ};
use rcmg_geometry::CoordinateSystem;

mod advanced_mates;
mod advanced_residual_block;
mod dof_analysis;
mod geometry_adapter;
mod geometry_helpers;
mod linear_adapter;
mod mate_jacobian;
mod mechanical_dispatch;
mod mechanical_relations;
mod mechanical_residual_block;
mod model;
mod multibody_residual;
mod multibody_update;
mod request;
mod residual_block;
mod rigid_body;
mod rigid_frame;
mod rigid_transform;
mod sequential;
mod standard_orientation;
mod standard_position;
mod standard_residual;
mod standard_residual_block;
mod tangent_geometry;
mod tolerance;

use geometry_helpers::direction_rotation;
pub use mate_jacobian::MateJacobian;
pub use model::{
    DOFAnalysis, DOFStatus, SolverParams, SolverResult, SolverStrategy, SolverToleranceReport,
};
use request::MateEntityPair;
use residual_block::evaluate_mate_residual_block;
pub use rigid_body::RigidBodySolver;
use standard_residual::evaluate_standard_residual;
use standard_residual_block::evaluate_standard_residual_block;
use tangent_geometry::evaluate_tangent;

use rcmg_constraints::solver::RankAnalysisMethod;
#[cfg(feature = "pgs-solver")]
use rcmg_constraints::{
    constraint::{Constraint, ConstraintType, SolverConfig},
    geometric::GeometricConstraint,
    inertia::{InertiaTensor, RigidBodyState},
    solver::PGSSolverV2,
};

use super::{
    AdvancedMate, Alignment, Assembly, AssemblyError, AssemblyResult, ComponentId, MateConstraint,
    MateEntity, MateType, MechanicalMate, StandardMate, TangentContactMode, TangentGeometryClass,
    TangentPairSupport, evaluate_mate_scalar_relation, tangent_pair_support,
};

/// 装配求解器
///
/// 根据配合约束计算所有组件的位姿
pub struct AssemblySolver {
    /// 求解策略
    strategy: SolverStrategy,

    /// 求解器参数
    params: SolverParams,
}

impl AssemblySolver {
    /// 创建新的装配求解器
    pub fn new() -> Self {
        Self {
            strategy: SolverStrategy::Hierarchical,
            params: SolverParams::default(),
        }
    }

    /// 设置求解策略
    pub fn with_strategy(mut self, strategy: SolverStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    /// 设置求解器参数
    pub fn with_params(mut self, params: SolverParams) -> Self {
        self.params = params;
        self
    }

    /// 求解装配体
    ///
    /// # Arguments
    ///
    /// * `assembly` - 装配体（可变引用，会更新组件位姿）
    ///
    /// # Returns
    ///
    /// 返回求解结果
    pub fn solve(&self, assembly: &mut Assembly) -> AssemblyResult<SolverResult> {
        // 完整自由度、冗余和冲突诊断包含多次矩阵秩分解，必须由
        // `analyze_dof` 显式触发；正常求解路径不能为未使用的报告付费。
        // 1. 检查是否有固定组件
        let fixed_components: Vec<ComponentId> = assembly
            .get_all_components()
            .iter()
            .filter(|c| c.is_fixed && !assembly.is_component_effectively_suppressed(c.id))
            .map(|c| c.id)
            .collect();

        if fixed_components.is_empty() {
            return Err(AssemblyError::UnderConstrained(
                "装配体中没有固定组件，无法求解".into(),
            ));
        }

        // 2. 根据策略选择求解方法
        let result = match self.strategy {
            SolverStrategy::Sequential => self.solve_sequential(assembly)?,
            SolverStrategy::Simultaneous => self.solve_simultaneous(assembly)?,
            SolverStrategy::Hierarchical => self.solve_hierarchical(assembly)?,
            #[cfg(feature = "pgs-solver")]
            SolverStrategy::PGS => self.solve_with_pgs(assembly)?,
        };

        // 3. 更新组件状态
        self.update_component_states(assembly, &result)?;

        Ok(result)
    }

    /// 同时求解（全局优化）
    fn solve_simultaneous(&self, assembly: &mut Assembly) -> AssemblyResult<SolverResult> {
        self.solve_multibody_system(assembly)
    }

    /// 层级求解（子装配体优先）
    fn solve_hierarchical(&self, assembly: &mut Assembly) -> AssemblyResult<SolverResult> {
        // 先求解子装配体，再求解顶层装配体
        // 当前简化实现：使用顺序求解
        self.solve_sequential(assembly)
    }

    /// 使用 PGS 迭代求解器求解
    #[cfg(feature = "pgs-solver")]
    fn solve_with_pgs(&self, assembly: &mut Assembly) -> AssemblyResult<SolverResult> {
        use rcmg_constraints::constraint::SolverConfig;
        use rcmg_constraints::geometric::GeometricConstraint;
        use rcmg_constraints::inertia::{InertiaTensor, RigidBodyState};
        use rcmg_constraints::solver::PGSSolverV2;

        // 1. 收集所有组件，构建组件 ID 到索引的映射
        let mut component_indices: BTreeMap<ComponentId, usize> = BTreeMap::new();
        let mut bodies: Vec<RigidBodyState> = Vec::new();

        for component in assembly.get_all_components() {
            if assembly.is_component_effectively_suppressed(component.id) {
                continue;
            }
            let idx = bodies.len();
            component_indices.insert(component.id, idx);

            // 获取组件的当前变换
            let transform = component.transform;
            let position = transform.origin;

            // 从坐标系的坐标轴计算旋转四元数
            let rotation_matrix =
                Mat3::from_cols(transform.x_axis, transform.y_axis, transform.z_axis);
            let rotation = Quat::from_mat3(rotation_matrix);

            // 创建刚体状态
            let (inv_mass, inv_inertia_local) = if component.is_fixed {
                (0.0, InertiaTensor::zero())
            } else {
                let mass = 1.0;
                let inv_mass = 1.0 / mass;
                let inv_inertia_local = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
                (inv_mass, inv_inertia_local)
            };

            bodies.push(RigidBodyState::new(
                position,
                rotation,
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(0.0, 0.0, 0.0),
                inv_mass,
                inv_inertia_local,
            ));
        }

        // 2. 将配合约束转换为几何约束
        let mut constraints: Vec<Constraint> = Vec::new();
        let mates = assembly.get_all_mates();

        for mate in mates {
            if !assembly.is_mate_effectively_enabled(mate.id) {
                continue;
            }
            if !mate.enabled {
                continue;
            }

            if mate.entities.len() < 2 {
                continue;
            }

            let entity_a = &mate.entities[0];
            let entity_b = &mate.entities[1];

            let body_a_idx = match component_indices.get(&entity_a.component_id()) {
                Some(&idx) => idx,
                None => continue,
            };
            let body_b_idx = match component_indices.get(&entity_b.component_id()) {
                Some(&idx) => idx,
                None => continue,
            };

            let geometric_constraint =
                self.mate_to_geometric_constraint(mate, &bodies[body_a_idx], &bodies[body_b_idx]);

            if let Some(gc) = geometric_constraint {
                let constraint = Constraint::new(
                    mate.id.0,
                    ConstraintType::Geometric { constraint: gc },
                    vec![body_a_idx, body_b_idx],
                );
                constraints.push(constraint);
            }
        }

        // 3. 创建 PGS 求解器并求解
        let config = SolverConfig {
            max_iterations: self.params.max_iterations,
            tolerance: self.params.tolerance,
            relaxation: self.params.relaxation,
            ..Default::default()
        };

        let mut solver = PGSSolverV2::new(config);
        let iterations = solver.solve(&constraints, &mut bodies);

        // 4. 更新组件变换
        let mut component_transforms = BTreeMap::new();
        for (component_id, &idx) in &component_indices {
            let body = &bodies[idx];
            let rotation_matrix = Mat3::from_quat(body.rotation);
            let transform = CoordinateSystem::new(
                body.position,
                rotation_matrix.x_axis,
                rotation_matrix.y_axis,
                rotation_matrix.z_axis,
            );
            component_transforms.insert(*component_id, transform);
        }

        Ok(SolverResult {
            converged: iterations < self.params.max_iterations,
            iterations,
            max_residual: 0.0,
            component_transforms,
            tolerance: self.tolerance_report(assembly)?,
        })
    }

    /// 将配合约束转换为几何约束
    ///
    /// 注意：此实现使用简化的几何信息（组件位置、默认方向），
    /// 适合用于秩分析和约束检测。对于精确的几何约束求解，
    /// 应该使用完整的实体几何信息。
    #[cfg(feature = "pgs-solver")]
    fn mate_to_geometric_constraint(
        &self,
        mate: &MateConstraint,
        body_a: &RigidBodyState,
        body_b: &RigidBodyState,
    ) -> Option<GeometricConstraint> {
        let point_a = body_a.position;
        let point_b = body_b.position;

        let default_dir = XYZ::new(1.0, 0.0, 0.0);
        let default_normal = XYZ::new(0.0, 0.0, 1.0);

        match &mate.mate_type {
            MateType::Standard(standard_mate) => match standard_mate {
                StandardMate::Coincident { .. } => Some(GeometricConstraint::Coincident {
                    point1: point_a,
                    point2: point_b,
                    normal: Some(default_normal),
                }),
                StandardMate::Concentric { .. } => Some(GeometricConstraint::Concentric {
                    center1: point_a,
                    center2: point_b,
                    axis_direction: default_dir,
                }),
                StandardMate::CoaxialConcentric { .. } => Some(GeometricConstraint::Concentric {
                    center1: point_a,
                    center2: point_b,
                    axis_direction: default_dir,
                }),
                StandardMate::Parallel { .. } => Some(GeometricConstraint::Parallel {
                    vector1: default_dir,
                    vector2: default_dir,
                }),
                StandardMate::Perpendicular => Some(GeometricConstraint::Perpendicular {
                    vector1: default_dir,
                    vector2: XYZ::new(0.0, 1.0, 0.0),
                }),
                StandardMate::Distance { distance, .. } => Some(GeometricConstraint::Distance {
                    point1: point_a,
                    point2: point_b,
                    distance: *distance,
                }),
                StandardMate::Angle { angle, .. } => Some(GeometricConstraint::Angle {
                    vector1: default_dir,
                    vector2: XYZ::new(angle.cos(), angle.sin(), 0.0),
                    angle: *angle,
                }),
                StandardMate::Tangent { .. } => Some(GeometricConstraint::Tangent {
                    point1: point_a,
                    point2: point_b,
                    normal: default_normal,
                    radius1: 0.0,
                    radius2: 0.0,
                }),
                StandardMate::Lock => Some(GeometricConstraint::Lock),
                StandardMate::Fixed => Some(GeometricConstraint::Lock),
            },
            MateType::Advanced(_) => Some(GeometricConstraint::Coincident {
                point1: point_a,
                point2: point_b,
                normal: None,
            }),
            MateType::Mechanical(_) => Some(GeometricConstraint::Lock),
        }
    }

    /// 求解单个配合约束
    fn solve_single_mate(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
    ) -> AssemblyResult<f32> {
        match &mate.mate_type {
            MateType::Standard(standard_mate) => {
                self.solve_standard_mate(assembly, mate, standard_mate)
            }
            MateType::Advanced(advanced_mate) => {
                self.solve_advanced_mate(assembly, mate, advanced_mate)
            }
            MateType::Mechanical(mechanical_mate) => {
                self.solve_mechanical_mate(assembly, mate, mechanical_mate)
            }
        }
    }

    /// 求解标准配合
    fn solve_standard_mate(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
        standard_mate: &StandardMate,
    ) -> AssemblyResult<f32> {
        if mate.entities.len() < 2 {
            return Err(AssemblyError::InvalidMateEntity("实体数量不足".into()));
        }

        let entity1 = &mate.entities[0];
        let entity2 = &mate.entities[1];

        let comp1_id = entity1.component_id();
        let comp2_id = entity2.component_id();
        let entities = MateEntityPair::new(comp1_id, comp2_id, entity1, entity2);

        // 获取组件
        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 如果两个组件都固定，跳过
        if comp1.is_fixed && comp2.is_fixed {
            return Ok(0.0);
        }

        // 根据配合类型计算残差和修正
        match standard_mate {
            StandardMate::Coincident { alignment } => {
                self.solve_coincident(assembly, comp1_id, comp2_id, entity1, entity2, *alignment)
            }
            StandardMate::Concentric { alignment } => {
                self.solve_concentric(assembly, comp1_id, comp2_id, entity1, entity2, *alignment)
            }
            StandardMate::Distance {
                distance,
                alignment,
                flip_dimension,
            } => self.solve_distance(assembly, entities, *distance, *alignment, *flip_dimension),
            StandardMate::Parallel { alignment } => {
                self.solve_parallel(assembly, comp1_id, comp2_id, entity1, entity2, *alignment)
            }
            StandardMate::Perpendicular => {
                self.solve_perpendicular(assembly, comp1_id, comp2_id, entity1, entity2)
            }
            StandardMate::Tangent {
                alignment,
                contact_mode,
            } => self.solve_tangent(assembly, entities, *alignment, *contact_mode),
            StandardMate::Angle {
                angle, alignment, ..
            } => self.solve_angle(assembly, entities, *angle, *alignment),
            StandardMate::Lock | StandardMate::Fixed => {
                self.solve_lock(assembly, mate, comp1_id, comp2_id)
            }
            StandardMate::CoaxialConcentric { alignment } => {
                self.solve_concentric(assembly, comp1_id, comp2_id, entity1, entity2, *alignment)
            }
        }
    }
}

impl Default for AssemblySolver {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(test)]
#[path = "solver/tests/mod.rs"]
mod tests;
