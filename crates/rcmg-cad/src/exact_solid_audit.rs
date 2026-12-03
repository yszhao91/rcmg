//! 精确实体的组合式商业完整性审计。

extern crate alloc;

use alloc::vec::Vec;

use rcmg_topo::{
    BRepTopology, ExactBRepValidationOptions, ExactBRepValidationReport, validate_exact_brep,
};

use crate::exact_brep_diagnostics::{ExactBRepDiagnostics, diagnose_exact_brep};
use crate::exact_mass_properties::{
    ExactMassProperties, ExactMassPropertiesError, ExactMassPropertiesOptions,
    compute_exact_mass_properties,
};

/// 精确实体审计策略。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSolidAuditOptions {
    /// 几何、参数范围和退化判定的统一容差。
    pub tolerance: f32,
    /// 期望实体数；`None` 接受任意非零实体数。
    pub expected_solid_count: Option<usize>,
    /// 是否要求每个有向面边都有参数曲线。
    pub require_pcurves: bool,
    /// 是否拒绝未被更高维拓扑引用的对象。
    pub reject_orphans: bool,
    /// 正体积与积分精度策略。
    pub mass_properties: ExactMassPropertiesOptions,
}

impl Default for ExactSolidAuditOptions {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-6,
            expected_solid_count: Some(1),
            require_pcurves: true,
            reject_orphans: true,
            mass_properties: ExactMassPropertiesOptions::default(),
        }
    }
}

impl ExactSolidAuditOptions {
    /// 生成参数化特征提交所需的实体完整性审计策略。
    ///
    /// 拓扑、流形、方向和参数曲线仍执行完整验证；只有用于确认正体积的边界
    /// 积分采用尺度相关预算，避免把高精度质量属性查询成本带入交互事务。
    pub fn for_feature_result(topology: &BRepTopology) -> Self {
        Self {
            mass_properties: ExactMassPropertiesOptions::for_integrity_extent(topology_extent(
                topology,
            )),
            ..Self::default()
        }
    }
}

/// 一条稳定、可由 CLI 和 UI 映射的实体审计问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactSolidAuditIssue {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 精确拓扑验证器返回错误。
    TopologyErrors {
        /// 错误级问题数量。
        count: usize,
    },
    /// 结构诊断未达到可作为实体继续建模的条件。
    StructureNotSolidReady,
    /// 壳不满足闭合、二流形、可定向、单连通分量条件。
    ShellInvariant {
        /// 壳在权威拓扑中的稳定索引。
        shell: usize,
        /// 根据实际边关联计算出的闭合状态。
        closed: bool,
        /// 根据径向边使用计算出的流形状态。
        manifold: bool,
        /// 相邻面沿共享边的方向是否一致。
        orientable: bool,
        /// 面邻接图连通分量数量。
        connected_components: usize,
    },
    /// 实体数量与调用方契约不一致。
    SolidCount {
        /// 期望实体数量；`None` 表示至少一个。
        expected: Option<usize>,
        /// 实际实体数量。
        actual: usize,
    },
    /// 闭壳全局绕序朝内；质量数值虽可取绝对值，但不得作为有效实体继续传播。
    InvertedBoundary,
    /// 闭合边界无法形成有效正体积。
    MassProperties(ExactMassPropertiesError),
}

/// 一次只读审计的完整输出。
#[derive(Debug, Clone)]
pub struct ExactSolidAuditReport {
    /// RCMG Topology 的引用、流形、方向和孤立元素报告。
    pub topology: ExactBRepValidationReport,
    /// CAD 层参数曲线、环、边界及实体归属诊断。
    pub diagnostics: Option<ExactBRepDiagnostics>,
    /// 验证成功后的正体积、质心和惯性张量。
    pub mass_properties: Option<ExactMassProperties>,
    /// 按稳定类型返回的全部阻断问题。
    pub issues: Vec<ExactSolidAuditIssue>,
}

impl ExactSolidAuditReport {
    /// 所有层均无阻断问题时，实体才可进入后续商业建模操作。
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// 统一审计闭合、流形、方向、重复引用、悬空对象和正体积。
pub fn audit_exact_solid(
    topology: &BRepTopology,
    options: ExactSolidAuditOptions,
) -> ExactSolidAuditReport {
    let _trace = crate::exact_boolean_trace::stage("solid-audit");
    if !options.tolerance.is_finite() || options.tolerance <= 0.0 {
        return invalid_tolerance_report(topology);
    }

    let topology_trace = crate::exact_boolean_trace::stage("solid-audit-topology");
    let topology_report = validate_exact_brep(
        topology,
        ExactBRepValidationOptions {
            parameter_tolerance: options.tolerance,
            require_pcurves: options.require_pcurves,
            reject_orphans: options.reject_orphans,
            allow_nonmanifold: false,
        },
    );
    let mut issues = Vec::new();
    let topology_errors = topology_report.error_count();
    if topology_errors > 0 {
        issues.push(ExactSolidAuditIssue::TopologyErrors {
            count: topology_errors,
        });
    }
    for shell in &topology_report.shells {
        if !shell.closed || !shell.manifold || !shell.orientable || shell.connected_components != 1
        {
            issues.push(ExactSolidAuditIssue::ShellInvariant {
                shell: shell.shell_id.0,
                closed: shell.closed,
                manifold: shell.manifold,
                orientable: shell.orientable,
                connected_components: shell.connected_components,
            });
        }
    }
    drop(topology_trace);

    let diagnostics = {
        let _trace = crate::exact_boolean_trace::stage("solid-audit-diagnostics");
        diagnose_exact_brep(topology, options.tolerance).ok()
    };
    if diagnostics
        .as_ref()
        .is_none_or(|diagnostics| !diagnostics.solid_ready)
    {
        issues.push(ExactSolidAuditIssue::StructureNotSolidReady);
    }
    let actual_solid_count = topology.solids.len();
    let count_valid = options
        .expected_solid_count
        .map_or(actual_solid_count > 0, |expected| {
            actual_solid_count == expected
        });
    if !count_valid {
        issues.push(ExactSolidAuditIssue::SolidCount {
            expected: options.expected_solid_count,
            actual: actual_solid_count,
        });
    }

    let mass_properties = match compute_exact_mass_properties(topology, options.mass_properties) {
        Ok(properties) => {
            if properties.boundary_signed_volume < 0.0 {
                issues.push(ExactSolidAuditIssue::InvertedBoundary);
            }
            Some(properties)
        }
        Err(error) => {
            issues.push(ExactSolidAuditIssue::MassProperties(error));
            None
        }
    };
    ExactSolidAuditReport {
        topology: topology_report,
        diagnostics,
        mass_properties,
        issues,
    }
}

fn invalid_tolerance_report(topology: &BRepTopology) -> ExactSolidAuditReport {
    ExactSolidAuditReport {
        topology: validate_exact_brep(topology, ExactBRepValidationOptions::default()),
        diagnostics: None,
        mass_properties: None,
        issues: alloc::vec![ExactSolidAuditIssue::InvalidTolerance],
    }
}

fn topology_extent(topology: &BRepTopology) -> f32 {
    let mut minimum = [f32::INFINITY; 3];
    let mut maximum = [f32::NEG_INFINITY; 3];
    for vertex in &topology.vertices {
        let coordinates = [vertex.point.x, vertex.point.y, vertex.point.z];
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(coordinates[axis]);
            maximum[axis] = maximum[axis].max(coordinates[axis]);
        }
    }
    (0..3)
        .map(|axis| maximum[axis] - minimum[axis])
        .filter(|value| value.is_finite())
        .fold(0.0, f32::max)
}
