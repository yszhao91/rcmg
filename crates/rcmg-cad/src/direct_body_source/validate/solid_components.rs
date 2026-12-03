//! 混合维度来源仍对真实solid组件执行原审核，不删散边、不造假solid。
use super::super::DirectBodySourceError as Error;
use rcmg_topo::BRepTopology;

pub(super) fn audit(topology: &BRepTopology, precision: f32, mixed: bool) -> Result<(), Error> {
    if topology.solids.is_empty() {
        return Ok(());
    }
    if !mixed {
        return audit_closed(topology, precision);
    }
    // 复用原组件提取，只创建审核用投影；完整来源所有权此前已全量验证。
    // 此成本不包含在O(N+incidence)根政策承诺内；不用于逐帧查询。
    for at in 0..topology.solids.len() {
        let component = crate::exact_solid_extract::extract_brep_solid(topology, at)
            .ok_or(Error::InvalidSolid)?;
        audit_closed(&component.topology, precision)?;
    }
    Ok(())
}

fn audit_closed(topology: &BRepTopology, precision: f32) -> Result<(), Error> {
    let mut options = crate::ExactSolidAuditOptions::for_feature_result(topology);
    options.tolerance = precision;
    options.expected_solid_count = Some(topology.solids.len());
    if !crate::audit_exact_solid(topology, options).is_valid() {
        return Err(Error::InvalidSolid);
    }
    Ok(())
}
