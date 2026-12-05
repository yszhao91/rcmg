//! 准入失败的有限上下文；不重求值非法输入，不改变原资格结论。
use super::*;

pub(super) fn invalid(
    edge: &BRepEdge,
    parameter: f32,
    tolerance: f32,
    rule: &str,
    relations: Option<[PointDistanceRelation; 2]>,
) -> FaceFragmentLineageError {
    #[cfg(feature = "std")]
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
        eprintln!(
            "RCMG boundary endpoint admission: edge={:?}, curve={}, parameter={parameter:?}, range={:?}, vertices=({:?}, {:?}), tolerance={tolerance:?}, rule={rule}, relations={relations:?}",
            edge.id,
            crate::exact_face_fragment_lineage::route_curve_kind(&edge.curve),
            edge.parameter_range,
            edge.start_vertex,
            edge.end_vertex
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (edge, parameter, tolerance, rule, relations);
    FaceFragmentLineageError::InvalidInput
}
