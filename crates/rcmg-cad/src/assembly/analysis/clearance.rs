//! 配置感知的装配间隙分析。

use alloc::vec::Vec;
use rcmg_collision::interference::ClearanceAnalysis as CollisionClearance;
use rcmg_core::XYZ;

use super::component_mesh;
use crate::assembly::{Assembly, AssemblyResult, ComponentId};
/// 间隙分析
pub struct ClearanceAnalysis {
    analysis: CollisionClearance,
}

impl ClearanceAnalysis {
    /// 创建新的间隙分析器
    pub fn new() -> Self {
        Self {
            analysis: CollisionClearance::new(100),
        }
    }

    /// 创建带采样密度的间隙分析器
    pub fn with_sample_density(sample_density: usize) -> Self {
        Self {
            analysis: CollisionClearance::new(sample_density),
        }
    }

    /// 分析间隙
    pub fn analyze(&self, assembly: &Assembly) -> AssemblyResult<Vec<ClearanceResult>> {
        Ok(self
            .analyze_report(assembly, ClearanceAnalysisOptions::default())?
            .clearances)
    }

    /// 生成带规模保护和汇总统计的完整间隙报告。
    pub fn analyze_report(
        &self,
        assembly: &Assembly,
        options: ClearanceAnalysisOptions,
    ) -> AssemblyResult<ClearanceReport> {
        if options
            .report_threshold
            .is_some_and(|value| !value.is_finite() || value < 0.0)
        {
            return Err(crate::assembly::AssemblyError::Other(
                "间隙报告阈值必须是有限非负数".into(),
            ));
        }
        if options
            .maximum_search_distance
            .is_some_and(|value| !value.is_finite() || value < 0.0)
        {
            return Err(crate::assembly::AssemblyError::Other(
                "间隙最大搜索距离必须是有限非负数".into(),
            ));
        }
        let mut results = Vec::new();

        let components = component_mesh::collect_component_meshes(assembly, options.mesh_options)?;
        let bounds = components
            .iter()
            .map(|mesh| MeshBounds::from_points(&mesh.vertices))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| crate::assembly::AssemblyError::Other("间隙分析网格不能为空".into()))?;
        let prepared = components
            .iter()
            .enumerate()
            .map(|(index, mesh)| {
                self.analysis
                    .prepare_surface(
                        u8::try_from(index + 1).unwrap_or(u8::MAX),
                        &mesh.vertices,
                        &mesh.indices,
                    )
                    .map_err(|error| {
                        crate::assembly::AssemblyError::Other(alloc::format!(
                            "装配间隙表面准备失败: {error}"
                        ))
                    })
            })
            .collect::<AssemblyResult<Vec<_>>>()?;
        let requested_pairs = components
            .len()
            .checked_mul(components.len().saturating_sub(1))
            .map(|value| value / 2)
            .ok_or_else(|| crate::assembly::AssemblyError::Other("间隙组件对数量溢出".into()))?;
        if requested_pairs > options.maximum_component_pairs {
            return Err(crate::assembly::AssemblyError::Other(alloc::format!(
                "间隙组件对数量 {requested_pairs} 超过上限 {}",
                options.maximum_component_pairs,
            )));
        }
        let mut minimum_clearance = None::<f32>;
        let mut evaluated_pairs = 0;
        let mut spatially_culled_pairs = 0;

        // 两两分析间隙
        for i in 0..components.len() {
            for j in (i + 1)..components.len() {
                if let Some(distance) = options.maximum_search_distance {
                    if bounds[i].distance_lower_bound(bounds[j]) > distance {
                        spatially_culled_pairs += 1;
                        continue;
                    }
                    let potentially_near = prepared[i]
                        .may_be_within_distance(&prepared[j], distance)
                        .map_err(|error| {
                            crate::assembly::AssemblyError::Other(alloc::format!(
                                "装配间隙三角簇宽相失败: {error}"
                            ))
                        })?;
                    if !potentially_near {
                        spatially_culled_pairs += 1;
                        continue;
                    }
                }
                let mesh1 = &components[i];
                let mesh2 = &components[j];

                // 执行间隙分析
                let result = self
                    .analysis
                    .analyze_prepared(&prepared[i], &prepared[j])
                    .map_err(|error| {
                        crate::assembly::AssemblyError::Other(alloc::format!(
                            "装配间隙分析失败: {error}"
                        ))
                    })?;
                evaluated_pairs += 1;
                minimum_clearance =
                    Some(minimum_clearance.map_or(result.min_clearance, |current| {
                        current.min(result.min_clearance)
                    }));

                if options
                    .report_threshold
                    .is_none_or(|threshold| result.min_clearance <= threshold)
                {
                    results.push(ClearanceResult {
                        component1: mesh1.component_id,
                        component2: mesh2.component_id,
                        min_clearance: result.min_clearance,
                    });
                }
            }
        }

        Ok(ClearanceReport {
            clearances: results,
            active_components: components.len(),
            requested_pairs,
            evaluated_pairs,
            spatially_culled_pairs,
            minimum_clearance,
        })
    }
}

impl Default for ClearanceAnalysis {
    fn default() -> Self {
        Self::new()
    }
}

/// 间隙报告生成选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClearanceAnalysisOptions {
    /// 允许执行的最大组件对数量。
    pub maximum_component_pairs: usize,
    /// 只把不大于该距离的组件对写入明细；不影响全局最小值计算。
    pub report_threshold: Option<f32>,
    /// 只精确分析 AABB 间距不大于该值的近邻对；`None` 表示全组合分析。
    pub maximum_search_distance: Option<f32>,
    /// 参与间隙分析的装配网格离散策略。
    pub mesh_options: super::AssemblyAnalysisMeshOptions,
}

impl Default for ClearanceAnalysisOptions {
    fn default() -> Self {
        Self {
            maximum_component_pairs: 10_000_000,
            report_threshold: None,
            maximum_search_distance: None,
            mesh_options: super::AssemblyAnalysisMeshOptions::default(),
        }
    }
}

/// 完整装配间隙分析报告。
#[derive(Debug, Clone)]
pub struct ClearanceReport {
    /// 满足报告阈值的组件对明细。
    pub clearances: Vec<ClearanceResult>,
    /// 参与分析的有效物理组件数量。
    pub active_components: usize,
    /// 理论需要评估的组件对数量。
    pub requested_pairs: usize,
    /// 实际完成评估的组件对数量。
    pub evaluated_pairs: usize,
    /// 由最大搜索距离安全裁剪的远距组件对数量。
    pub spatially_culled_pairs: usize,
    /// 全部实际评估组件对中的最小间隙。
    pub minimum_clearance: Option<f32>,
}

/// 间隙分析结果
#[derive(Debug, Clone)]
pub struct ClearanceResult {
    /// 组件1
    pub component1: ComponentId,
    /// 组件2
    pub component2: ComponentId,
    /// 最小间隙
    pub min_clearance: f32,
}

#[derive(Debug, Clone, Copy)]
struct MeshBounds {
    minimum: XYZ<f32>,
    maximum: XYZ<f32>,
}

impl MeshBounds {
    fn from_points(points: &[XYZ<f32>]) -> Option<Self> {
        let first = *points.first()?;
        let mut bounds = Self {
            minimum: first,
            maximum: first,
        };
        for point in &points[1..] {
            bounds.minimum.x = bounds.minimum.x.min(point.x);
            bounds.minimum.y = bounds.minimum.y.min(point.y);
            bounds.minimum.z = bounds.minimum.z.min(point.z);
            bounds.maximum.x = bounds.maximum.x.max(point.x);
            bounds.maximum.y = bounds.maximum.y.max(point.y);
            bounds.maximum.z = bounds.maximum.z.max(point.z);
        }
        Some(bounds)
    }

    fn distance_lower_bound(self, other: Self) -> f32 {
        let x = axis_gap(
            self.minimum.x,
            self.maximum.x,
            other.minimum.x,
            other.maximum.x,
        );
        let y = axis_gap(
            self.minimum.y,
            self.maximum.y,
            other.minimum.y,
            other.maximum.y,
        );
        let z = axis_gap(
            self.minimum.z,
            self.maximum.z,
            other.minimum.z,
            other.maximum.z,
        );
        x.hypot(y).hypot(z)
    }
}

fn axis_gap(first_min: f32, first_max: f32, second_min: f32, second_max: f32) -> f32 {
    if first_max < second_min {
        second_min - first_max
    } else if second_max < first_min {
        first_min - second_max
    } else {
        0.0
    }
}

#[cfg(test)]
mod bounds_tests {
    use super::MeshBounds;
    use rcmg_core::XYZ;

    #[test]
    fn aabb_distance_is_zero_for_overlap_and_exact_for_separation() {
        let unit =
            MeshBounds::from_points(&[XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0)]).unwrap();
        let overlap =
            MeshBounds::from_points(&[XYZ::new(0.5, 0.5, 0.5), XYZ::new(2.0, 2.0, 2.0)]).unwrap();
        let separated =
            MeshBounds::from_points(&[XYZ::new(4.0, 5.0, 1.0), XYZ::new(5.0, 6.0, 2.0)]).unwrap();

        assert_eq!(unit.distance_lower_bound(overlap), 0.0);
        assert!((unit.distance_lower_bound(separated) - 5.0).abs() <= f32::EPSILON);
    }
}
