//! 布尔结果正则化适配：通用拓扑聚面 + 原平面投影Owner + 操作数谱系组合。
use super::*;
use alloc::collections::BTreeMap;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    CurveGeometry, EdgeId, ExactTopologyEntity, ParametricCurve2D,
    exact_validation::ExactBRepRootPolicy,
    planar_merge::{PlanarBRepMergeOptions, PlanarBRepProjection, merge_planar_brep_faces},
};
#[cfg(test)]
mod tests;

struct Projection(f32);
impl PlanarBRepProjection for Projection {
    type Error = crate::exact_planar_pcurve::PlanarPCurveError;
    fn project(
        &mut self,
        curve: &CurveGeometry,
        range: (f32, f32),
        plane: PlaneSurface<f32>,
    ) -> Result<ParametricCurve2D, Self::Error> {
        crate::exact_planar_pcurve::project_planar_curve(curve, range, plane, self.0)
    }
    fn parameter_tolerance(&mut self, plane: PlaneSurface<f32>) -> Result<f32, Self::Error> {
        crate::exact_planar_pcurve::PlanarCoordinates::try_new(plane, self.0)?.parameter_tolerance()
    }
    fn reframe(
        &mut self,
        curve: &ParametricCurve2D,
        source: PlaneSurface<f32>,
        target: PlaneSurface<f32>,
    ) -> Result<ParametricCurve2D, Self::Error> {
        crate::exact_planar_pcurve::PlanarCoordinates::try_new(target, self.0)?
            .frame_map(source)?
            .curve(curve)
    }
}

pub(super) fn apply(
    result: &mut ExactBrepBooleanResult,
    tolerance: f32,
) -> Result<(), ExactBrepBooleanError> {
    let separators = result
        .topology
        .planar_partition_edges()
        .into_iter()
        .enumerate()
        .filter_map(|(i, selected)| selected.then_some(EdgeId(i)))
        .collect::<Vec<_>>();
    if separators.is_empty() {
        return Ok(());
    }
    let _trace = crate::exact_boolean_trace::stage("result-planar-merge");
    let before = (result.topology.faces.len(), result.topology.edges.len());
    let roots = (0..result.topology.solids.len())
        .map(ExactTopologyEntity::Solid)
        .collect::<Vec<_>>();
    let merged = merge_planar_brep_faces(
        &result.topology,
        &roots,
        &separators,
        PlanarBRepMergeOptions {
            max_entries: usize::MAX,
            root_policy: ExactBRepRootPolicy::RequireSolidOwner,
        },
        &mut Projection(tolerance),
    )
    .map_err(|error| super::finalize::invalid_result("planar_merge", error.to_string()))?;
    let mut lineage = Vec::with_capacity(merged.face_origins.len());
    for origins in &merged.face_origins {
        // 排序索引一次去重，不对大合面域逐项线性搜索来源集合。
        let mut sources = BTreeMap::new();
        for id in origins {
            for &source in &result.face_sources[id.0] {
                let side = match source.operand {
                    BooleanOperandSide::Target => 0,
                    BooleanOperandSide::Tool => 1,
                };
                sources.insert((side, source.face.0), source);
            }
        }
        lineage.push(sources.into_values().collect());
    }
    result
        .retained
        .compact(&merged.unchanged)
        .map_err(|details| super::finalize::invalid_result("retained_lineage", details))?;
    result.face_sources = lineage;
    result.topology = merged.topology;
    crate::exact_boolean_trace::data(format_args!(
        "planar-merge faces={}->{} edges={}->{} separators={}",
        before.0,
        result.topology.faces.len(),
        before.1,
        result.topology.edges.len(),
        separators.len(),
    ));
    Ok(())
}
