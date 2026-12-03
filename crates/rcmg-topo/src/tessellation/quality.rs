//! 所有曲面离散实现共用的有限性和零面积处理。

extern crate alloc;
use super::TessellationError;
use super::polygon::SourceTriangle;
use alloc::vec::Vec;
use rcmg_core::XYZ;

#[cfg(test)]
pub(super) fn clean(
    triangles: Vec<[XYZ<f32>; 3]>,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    Ok(
        clean_with_sources(triangles.into_iter().map(SourceTriangle::plain).collect())?
            .into_iter()
            .map(|triangle| triangle.vertices)
            .collect(),
    )
}

pub(super) fn clean_with_sources(
    triangles: Vec<SourceTriangle>,
) -> Result<Vec<SourceTriangle>, TessellationError> {
    let mut result = Vec::with_capacity(triangles.len());
    for triangle in triangles {
        if triangle
            .vertices
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
        {
            return Err(TessellationError::InvalidTrim("面网格含非有限坐标"));
        }
        // 用更宽的累积精度判定零面积，不用固定面积阈值误删合法微小曲面。
        let p = triangle
            .vertices
            .map(|p| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)));
        let normal = (p[1] - p[0]).cross(p[2] - p[0]);
        if normal.x != 0.0 || normal.y != 0.0 || normal.z != 0.0 {
            result.push(triangle);
        }
    }
    if result.is_empty() {
        return Err(TessellationError::InvalidTrim("整片曲面网格退化"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn tessellation_quality_removes_only_zero_area_and_preserves_small_faces() {
        let p = XYZ::new(0.0, 0.0, 0.0);
        let small = [p, XYZ::new(1.0e-5, 0.0, 0.0), XYZ::new(0.0, 1.0e-5, 0.0)];
        assert_eq!(clean(vec![[p; 3], small]).unwrap(), vec![small]);
    }

    #[test]
    fn tessellation_quality_rejects_nonfinite_and_fully_collapsed_faces() {
        let p = XYZ::new(0.0, 0.0, 0.0);
        assert!(clean(vec![[p; 3]]).is_err());
        assert!(clean(vec![[p, XYZ::new(f32::NAN, 0.0, 0.0), p]]).is_err());
    }
}
