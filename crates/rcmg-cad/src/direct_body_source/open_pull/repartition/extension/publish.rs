//! 延长计划借原TX/Region/native/compact唯一发布；外部ID仍只在最后一次编码分配。
use super::*;
pub(super) fn run(
    r: Request<'_>,
    extension: Extension,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    let mut app = apply::begin(
        r.decoded,
        r.extruded,
        &extension.plan,
        r.source.tolerance,
        r.selected,
    )?;
    let count = rcmg_topo::exact_brep_entry_count(&app.candidate.topology)
        .map_err(|_| partition_error(LineError::Budget))?
        .checked_add(extension.longitudinal.len())
        .ok_or_else(|| partition_error(LineError::Budget))?;
    if count > Budget::default().max_source_elements {
        return Err(partition_error(LineError::Budget));
    }
    let mut replacements = BTreeMap::new();
    for row in &extension.longitudinal {
        let old = &r.decoded.topology.edges[row.old.0];
        let top = app.candidate.vertices[row.top.0];
        let (start, end, range) = if old.start_vertex == row.base {
            (top, old.end_vertex, (row.parameter, old.parameter_range.1))
        } else if old.end_vertex == row.base {
            (
                old.start_vertex,
                top,
                (old.parameter_range.0, row.parameter),
            )
        } else {
            return Err(Error::InvalidTopology("纵边base身份失效"));
        };
        let id = app
            .candidate
            .topology
            .add_edge(start, end, old.curve.clone(), range);
        // 唯一原native split Owner沿旧Line支撑更新trim；不是同槽偷偷改变原参数。
        app.candidate.mappings.insert(row.old, vec![id]);
        app.changes
            .record(DirectBodyElementKind::Edge, row.old.0, vec![id.0]);
        replacements.insert(row.old, id);
        replacements.insert(EdgeId(r.decoded.topology.edges.len() + row.tool.0), id);
    }
    for pair in &extension.pairs {
        let report = ring::assemble(&mut app.candidate, &r, &extension, pair, &replacements)?;
        if report.faces.len() != 1 {
            return Err(Error::InvalidTopology("延长侧壁装配缺唯一Face"));
        }
        app.changes
            .faces_for_owners(&r.decoded.topology, &[pair.old], &[pair.old], &report)?;
        apply::replace(&mut app, pair.old, report.faces.clone())?;
    }
    apply::finish(
        r.source,
        r.decoded,
        r.prepared,
        r.extruded,
        extension.plan,
        app,
        allocate,
    )
}
