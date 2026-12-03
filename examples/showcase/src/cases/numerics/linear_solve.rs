use crate::model::*;
use rcmg_core::{Mat3, XYZ};
use serde_json::{Value, json};

/// 固定三维 LU：输入按列主序，画出 Ax 与目标 b，返回真实残差。
pub fn linear_solve(v: &Value) -> Result<Output, String> {
    let a = array(v, "matrix", 9)?;
    let b = array(v, "rhs", 3)?;
    let column = |i: usize| XYZ::new(a[i * 3], a[i * 3 + 1], a[i * 3 + 2]);
    let matrix = Mat3::from_cols(column(0), column(1), column(2));
    let rhs = XYZ::new(b[0], b[1], b[2]);
    let lu =
        rcmg_linalg::LUDecomposition3::decompose(matrix).ok_or("LU rejected singular matrix")?;
    let x = lu.solve(rhs);
    let ax = matrix * x;
    if !x.x.is_finite() || !x.y.is_finite() || !x.z.is_finite() {
        return Err("Non-finite solution".into());
    }
    Ok(Output::mesh(
        json!({"solution":xyz(x),"Ax":xyz(ax),"rhs":b,"residual":(ax-rhs).length()}),
        vec![],
        vec![
            line(vec![[0.; 3], xyz(ax)], "#148563"),
            line(vec![[0.; 3], xyz(rhs)], "#bd3657"),
        ],
    ))
}
