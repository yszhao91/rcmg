use super::input;
use crate::model::*;
use serde_json::{Value, json};

/// 原区间四则与交集；跨零除数保留该操作的显式拒绝。
pub fn interval(v: &Value) -> Result<Output, String> {
    use rcmg_scalar::Interval64;
    let values = array64(v, "bounds", 4)?;
    let a = Interval64::new(values[0], values[1]).map_err(|e| format!("{e:?}"))?;
    let b = Interval64::new(values[2], values[3]).map_err(|e| format!("{e:?}"))?;
    let pair = |x: Interval64| [x.lower(), x.upper()];
    let result = [a.add_outward(b), a.sub_outward(b), a.mul_outward(b)];
    let division = a.div_outward(b);
    let paths = result
        .iter()
        .enumerate()
        .map(|(i, r)| {
            line(
                vec![[r.lower(), i as f64, 0.], [r.upper(), i as f64, 0.]],
                "#148563",
            )
        })
        .collect();
    Ok(Output::plot(
        json!({"sum":pair(result[0]),"difference":pair(result[1]),"product":pair(result[2]),"intersection":a.intersection(b).map(pair),"quotient":division.as_ref().ok().copied().map(pair),"division_error":division.err().map(|e|format!("{e:?}"))}),
        paths,
    ))
}

/// 原COO合并/压缩、CSR乘向量与CSC转换；不在示例中自行排序或求积。
pub fn sparse(v: &Value) -> Result<Output, String> {
    use rcmg_linalg::{CooMatrix, DenseVector};
    let n = count(v, "size", 2, 8)?;
    let vector = array64(v, "vector", n)?;
    let mut coo = CooMatrix::new(n, n);
    for row in input::rows(v, "entries", 3)? {
        let value = row[2]
            .as_f64()
            .filter(|x| x.is_finite() && x.abs() <= 100.)
            .ok_or("Sparse value outside [-100,100]")?;
        coo.push(
            input::index(&row[0], n - 1)?,
            input::index(&row[1], n - 1)?,
            value,
        )
        .map_err(|e| format!("{e:?}"))?;
    }
    let csr = coo.to_csr(0.).map_err(|e| format!("{e:?}"))?;
    let csc = csr.to_csc().map_err(|e| format!("{e:?}"))?;
    let x = DenseVector::new(vector).map_err(|e| format!("{e:?}"))?;
    let result = csr.multiply_vector(&x).map_err(|e| format!("{e:?}"))?;
    let points = (0..n).map(|i| [i as f64, result[i], 0.]).collect();
    Ok(Output::plot(
        json!({"nnz":csr.nonzero_count(),"row_offsets":csr.row_offsets(),"column_indices":csr.column_indices(),"values":csr.values(),"product":(0..n).map(|i|result[i]).collect::<Vec<_>>(),"csc_offsets":csc.column_offsets(),"csc_values":csc.values()}),
        vec![line(points, "#148563")],
    ))
}
