//! 列主序布局适配；矩阵乘法仅调用 rcmg-core 原实现。
use super::batch;
use rcmg_core::{Mat4, XYZW};

pub(super) fn transform_points4(
    matrix: &[f64],
    points: &[f64],
    max_work: u32,
) -> Result<Vec<f64>, String> {
    let values: &[f64; 16] = matrix.try_into().map_err(|_| "ExpectedMatrix4")?;
    if !points.len().is_multiple_of(4) {
        return Err("ExpectedXyzwVectors".into());
    }
    let mut output = batch::output(16 + points.len(), points.len() / 4, 4, max_work)?;
    batch::finite(values)?;
    batch::finite(points)?;
    let column = |index| {
        XYZW::new(
            values[index],
            values[index + 1],
            values[index + 2],
            values[index + 3],
        )
    };
    let matrix = Mat4::from_cols(column(0), column(4), column(8), column(12));
    for point in points.as_chunks::<4>().0 {
        let result = matrix * XYZW::new(point[0], point[1], point[2], point[3]);
        let values = [result.x, result.y, result.z, result.w];
        batch::finite(&values)?;
        output.extend_from_slice(&values);
    }
    Ok(output)
}
