//! 配置感知的装配干涉编排。

use alloc::vec::Vec;
use rcmg_collision::interference::InterferenceChecker as CollisionChecker;
use rcmg_collision::{SweepAndPruneOptions, sweep_and_prune_pairs};
use rcmg_geometry::AABB;

use crate::assembly::{Assembly, AssemblyError, AssemblyResult, ComponentId};
/// 干涉检查器
pub struct InterferenceChecker {
    checker: CollisionChecker,
    tolerance: f32,
}

impl InterferenceChecker {
    /// 创建新的干涉检查器
    pub fn new() -> Self {
        Self {
            checker: CollisionChecker::new(1e-6),
            tolerance: 1e-6,
        }
    }

    /// 创建带容差的干涉检查器
    pub fn with_tolerance(tolerance: f32) -> Self {
        Self {
            checker: CollisionChecker::new(tolerance),
            tolerance,
        }
    }

    /// 返回干涉分类使用的几何容差。
    pub const fn tolerance(&self) -> f32 {
        self.tolerance
    }

    /// 检查装配体中的干涉
    pub fn check(&self, assembly: &Assembly) -> AssemblyResult<Vec<Interference>> {
        Ok(self
            .analyze(assembly, InterferenceAnalysisOptions::default())?
            .interferences)
    }

    /// 生成可供 UI、命令行和自动化消费的完整干涉分析报告。
    pub fn analyze(
        &self,
        assembly: &Assembly,
        options: InterferenceAnalysisOptions,
    ) -> AssemblyResult<InterferenceReport> {
        let mut results = Vec::new();
        let meshes =
            super::component_mesh::collect_component_meshes(assembly, options.mesh_options)?;
        let bounds = meshes
            .iter()
            .map(|mesh| AABB::from_points(&mesh.vertices))
            .collect::<Vec<_>>();
        let candidates = sweep_and_prune_pairs(
            &bounds,
            SweepAndPruneOptions {
                margin: self.tolerance,
                maximum_pairs: options.maximum_candidate_pairs,
            },
        )
        .map_err(|error| AssemblyError::Other(alloc::format!("装配宽相失败: {error}")))?;
        let broad_phase_candidates = candidates.len();
        let mut contacts = 0;
        let mut penetrations = 0;

        for candidate in candidates {
            let mesh1 = &meshes[candidate.first];
            let mesh2 = &meshes[candidate.second];

            // 执行干涉检查
            let result = self
                .checker
                .check(
                    &mesh1.vertices,
                    &mesh1.indices,
                    &mesh2.vertices,
                    &mesh2.indices,
                )
                .map_err(|error| AssemblyError::Other(alloc::format!("装配窄相失败: {error}")))?;

            if result.has_interference {
                let interference_type = if result.max_penetration < self.tolerance {
                    contacts += 1;
                    InterferenceType::Contact
                } else {
                    penetrations += 1;
                    InterferenceType::Interference
                };

                if options.include_contacts || interference_type != InterferenceType::Contact {
                    results.push(Interference {
                        component1: mesh1.component_id,
                        component2: mesh2.component_id,
                        interference_type,
                        volume: result.interference_volume,
                        max_penetration: result.max_penetration,
                        triangle_pair_count: result.interfering_pairs.len(),
                    });
                }
            }
        }

        Ok(InterferenceReport {
            interferences: results,
            active_components: meshes.len(),
            broad_phase_candidates,
            narrow_phase_tests: broad_phase_candidates,
            contacts,
            penetrations,
        })
    }
}

impl Default for InterferenceChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// 干涉报告生成选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterferenceAnalysisOptions {
    /// 是否把容差范围内的表面接触写入结果明细。
    pub include_contacts: bool,
    /// 宽相候选对安全上限。
    pub maximum_candidate_pairs: usize,
    /// 参与干涉分析的装配网格离散策略。
    pub mesh_options: super::AssemblyAnalysisMeshOptions,
}

impl Default for InterferenceAnalysisOptions {
    fn default() -> Self {
        Self {
            include_contacts: true,
            maximum_candidate_pairs: 10_000_000,
            mesh_options: super::AssemblyAnalysisMeshOptions::default(),
        }
    }
}

/// 完整装配干涉分析报告。
#[derive(Debug, Clone)]
pub struct InterferenceReport {
    /// 接触和穿透明细。
    pub interferences: Vec<Interference>,
    /// 参与分析的有效物理组件数量。
    pub active_components: usize,
    /// 宽相生成的候选对数量。
    pub broad_phase_candidates: usize,
    /// 实际执行的窄相检查数量。
    pub narrow_phase_tests: usize,
    /// 容差范围内的接触数量。
    pub contacts: usize,
    /// 发生体积穿透的组件对数量。
    pub penetrations: usize,
}

/// 干涉信息
#[derive(Debug, Clone)]
pub struct Interference {
    /// 干涉的组件1
    pub component1: ComponentId,
    /// 干涉的组件2
    pub component2: ComponentId,
    /// 干涉类型
    pub interference_type: InterferenceType,
    /// 干涉体积
    pub volume: f32,
    /// 最大穿透深度。
    pub max_penetration: f32,
    /// 确认相交的三角形对数量。
    pub triangle_pair_count: usize,
}

/// 干涉类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterferenceType {
    /// 接触（表面接触）
    Contact,
    /// 干涉（体积重叠）
    Interference,
    /// 间隙（有间隙）
    Clearance,
}
