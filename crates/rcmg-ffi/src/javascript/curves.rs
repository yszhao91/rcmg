//! 固定三次 Bezier 是单区间、单位权重的 NURBS；不复制 Bernstein 求值算法。
use super::batch;
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;

pub(super) fn sample_bezier3(
    controls: &[f64],
    parameters: &[f64],
    max_work: u32,
) -> Result<Vec<f64>, String> {
    if controls.len() != 12 {
        return Err("ExpectedFourXyzControls".into());
    }
    let mut output = batch::output(
        controls.len() + parameters.len(),
        parameters.len(),
        3,
        max_work,
    )?;
    batch::finite(controls)?;
    batch::finite(parameters)?;
    if parameters.iter().any(|value| !(0.0..=1.0).contains(value)) {
        return Err("BezierParameterOutsideDomain".into());
    }
    // 固定四控制点和八节点满足原构造器前置；不接受未经验证的一般节点/权重。
    let curve = NurbsCurve::uniform(
        controls
            .as_chunks::<3>()
            .0
            .iter()
            .map(|point| XYZ::new(point[0], point[1], point[2]))
            .collect(),
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
    );
    for &parameter in parameters {
        let point = curve.evaluate(parameter);
        let values = [point.x, point.y, point.z];
        batch::finite(&values)?;
        output.extend_from_slice(&values);
    }
    Ok(output)
}
