use crate::model::*;
use serde_json::{Value, json};

/// 原 CPU 张量矩阵乘法；形状固定2×2，避免浏览器无界分配。
pub fn tensor(v: &Value) -> Result<Output, String> {
    let a = array(v, "a", 4)?;
    let b = array(v, "b", 4)?;
    let left = rcmg_tensor::Tensor::from_slice(&a, vec![2, 2]).ok_or("Invalid A shape")?;
    let right = rcmg_tensor::Tensor::from_slice(&b, vec![2, 2]).ok_or("Invalid B shape")?;
    let result = left.matmul(&right).ok_or("Tensor matmul failed")?;
    Ok(Output::mesh(
        json!({"shape":result.shape,"a":a,"b":b,"product":result.data}),
        vec![],
        matrix_grid(&result.data, 2, 0.),
    ))
}
