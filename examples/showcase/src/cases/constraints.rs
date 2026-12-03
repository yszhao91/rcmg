use crate::model::*;
use rcmg_core::XYZ;
use serde_json::{Value, json};

/// 有界线性互补：真实 PGS 返回变量、残差和收敛诊断。
pub fn lcp(v: &Value) -> Result<Output, String> {
    let bias = array(v, "bias", 2)?;
    let limit = number(v, "upper", 0.1, 100.)?;
    let iterations = count(v, "iterations", 1, 512)?;
    use rcmg_constraints::{BoundedLcpProblem, ProjectedGaussSeidelOptions, solve_bounded_lcp};
    let problem = BoundedLcpProblem::new(
        2,
        vec![2., -1., -1., 2.],
        bias.iter().map(|x| *x as f64).collect(),
        vec![0.; 2],
        vec![limit; 2],
    )
    .map_err(|e| e.to_string())?;
    let report = solve_bounded_lcp(
        &problem,
        None,
        ProjectedGaussSeidelOptions {
            maximum_iterations: iterations,
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let lines = report
        .variables
        .iter()
        .enumerate()
        .map(|(i, x)| line(vec![[i as f64, 0., 0.], [i as f64, *x, 0.]], "#148563"))
        .collect();
    Ok(Output::plot(
        json!({"variables":report.variables,"residual":report.residual,"iterations":report.iterations,
        "converged":report.converged,"violation":report.complementarity_violation}),
        lines,
    ))
}

/// 凸矩形 SAT：展示原穿透向量与按该向量平移后的接触位置。
pub fn sat(v: &Value) -> Result<Output, String> {
    let offset = array(v, "offset", 2)?;
    let size = number(v, "size", 0.1, 5.)? as f32;
    use rcmg_collision::sat::{Polygon2D, SAT};
    let polygon = |x: f32, y: f32| {
        Polygon2D::new(vec![
            XYZ::new(x, y, 0.),
            XYZ::new(x + size, y, 0.),
            XYZ::new(x + size, y + size, 0.),
            XYZ::new(x, y + size, 0.),
        ])
    };
    let a = polygon(0., 0.);
    let b = polygon(offset[0], offset[1]);
    let result = SAT::intersects_2d(&a, &b);
    let contour = |vertices: &[XYZ<f32>], delta: XYZ<f32>, color| {
        let mut p = vertices.iter().map(|p| xyz(*p + delta)).collect::<Vec<_>>();
        p.push(p[0]);
        line(p, color)
    };
    Ok(Output::plot(
        json!({"intersects":result.intersects,"depth":result.depth,"mtv":xyz(result.mtv)}),
        vec![
            contour(&a.vertices, XYZ::ZERO, "#285ed0"),
            contour(&b.vertices, XYZ::ZERO, "#bd3657"),
            contour(&a.vertices, result.mtv, "#148563"),
        ],
    ))
}
