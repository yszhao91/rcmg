//! 唯一缝合装配；旧Metric与来源边界策略共享复制、pcurve及壳验证正文。
use super::{
    BRepSewingSeams, ExactBRepSewingError, ExactBRepSewingInput, ExactBRepSewingOptions,
    ExactBRepSewingResult, copy_state::CopyState, seams::SeamPlan, shell,
};
use rcmg_mesh::{MetricBoundary, PolygonBoundaryPolicy};

/// 缝合选定精确面；保持原度量焊接合同和默认消费者行为。
pub fn sew_brep_faces(
    inputs: &[ExactBRepSewingInput<'_>],
    options: ExactBRepSewingOptions,
) -> Result<ExactBRepSewingResult, ExactBRepSewingError> {
    sew_brep_faces_with_boundary::<MetricBoundary>(inputs, options, &BRepSewingSeams::default())
}

/// 严格Line/Plane边界只按原输入身份复制；跨输入共享必须由显式单跳来源对应指定。
/// 对应不替代几何残差、原生参数方向、pcurve及流形验证；输入和外部作者均不改写。
/// Metric策略要求空对应，原入口不增加严格资格扫描。
pub fn sew_brep_faces_with_boundary<P: PolygonBoundaryPolicy>(
    inputs: &[ExactBRepSewingInput<'_>],
    options: ExactBRepSewingOptions,
    seams: &BRepSewingSeams,
) -> Result<ExactBRepSewingResult, ExactBRepSewingError> {
    if !options.tolerance.is_finite() || options.tolerance <= 0.0 {
        return Err(ExactBRepSewingError::InvalidOptions);
    }
    if inputs.is_empty() || inputs.iter().all(|input| input.faces.is_empty()) {
        return Err(ExactBRepSewingError::EmptyInput);
    }
    if inputs
        .iter()
        .any(|input| input.source_name.trim().is_empty())
    {
        return Err(ExactBRepSewingError::MissingSource);
    }
    let plan = if P::CERTIFIED_F32 {
        SeamPlan::prepare(inputs, seams, options.tolerance)?
    } else {
        if !seams.vertices.is_empty() || !seams.edges.is_empty() {
            return Err(ExactBRepSewingError::InvalidCorrespondence);
        }
        SeamPlan::default()
    };
    let mut state = CopyState::<P>::new(options.tolerance, plan);
    for input in inputs {
        let map = state.copy_input(input)?;
        state.input_maps.push(map);
    }
    let shells = shell::assemble_shells(&mut state.topology, options, &mut state.provenance)?;
    state
        .topology
        .validate()
        .map_err(|_| ExactBRepSewingError::InvalidResult)?;
    Ok(ExactBRepSewingResult {
        topology: state.topology,
        shells,
        provenance: state.provenance,
        input_maps: state.input_maps,
    })
}
