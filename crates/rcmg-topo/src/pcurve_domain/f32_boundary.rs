//! 给定f32直线离散域的正面积相交；原Mesh孔桥/耳切与Geometry谓词各只有一个Owner。
use super::TessellatedParameterFace;
use alloc::vec::Vec;
use rcmg_geometry::{OpenTriangleOverlapError, open_triangles_overlap_f32};
use rcmg_mesh::{
    CertifiedF32Boundary, PlanarPolygonVertex, PolygonTriangulationError,
    PolygonTriangulationOptions, PolygonWorkError,
    triangulate_planar_polygon_with_work_and_boundary,
};

const MAX_VERTICES: usize = 16_384;
const MAX_CANDIDATES: usize = 1_048_576;

/// 给定f32离散面域正面积关系没有完成；错误不是不相交。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterF32BoundaryOverlapError {
    /// 面域点、环或原正容差无效。
    InvalidInput,
    /// 原边数/边界对上限、三角候选对或本次逻辑工作账本超限/溢出。
    ComplexityLimit,
    /// 原唯一多边形三角化拒绝所给outer+holes。
    Polygon(PolygonTriangulationError),
    /// 原Geometry开三角形认证拒绝，不擅当成零面积或外部。
    Triangle(OpenTriangleOverlapError),
}
impl core::fmt::Display for ParameterF32BoundaryOverlapError {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput => out.write_str("给定f32参数面域输入无效"),
            Self::ComplexityLimit => out.write_str("给定f32面域相交超过原候选/工作预算"),
            Self::Polygon(error) => write!(out, "给定f32面域三角化失败: {error}"),
            Self::Triangle(error) => write!(out, "给定f32面域开三角认证失败: {error}"),
        }
    }
}
#[cfg(feature = "std")]
impl std::error::Error for ParameterF32BoundaryOverlapError {}

impl TessellatedParameterFace {
    /// 从已按拓扑身份排序的有限f32外环/孔环构造同一离散域，不隐式焊点或改参数。
    /// 这里只审核有限/正tol/条目预算，调用者仍负责简单环及真实Source/Frame资格；
    /// 后续严格相交复用原Mesh几何准入。输入向量移交原分类器，不创建第二作者。
    pub fn from_ordered_f32_boundary(
        outer: Vec<[f32; 2]>,
        holes: Vec<Vec<[f32; 2]>>,
        tolerance: f32,
    ) -> Result<Self, ParameterF32BoundaryOverlapError> {
        count(&outer, &holes, tolerance)?;
        Ok(Self::new(outer, holes, tolerance))
    }

    /// 判断给定有限f32直线离散域是否有严格正面积交集，不寻找f32内部探针。
    ///
    /// 两域须是同一非周期坐标架内已验证的简单outer+holes。显式选择本入口仅证明
    /// 给定离散边界，不认证原解析曲线、RN交点、pcurve采样误差、来源或Frame关系。
    /// 原曲线/Metric `interiors_overlap` 不改；调用者须独立证明Line/native/端点资格。
    /// 原tol仍须有限正数，但不把tol带宽当作面域材料或身份焊接距离。
    /// 保原边数≤16384/边界候选对≤1048576；新增三角对与Mesh逻辑检查点共享
    /// 同一1048576账本。不是机器指令/字节/时间上限，原谓词内部不提供中断。
    pub fn interiors_overlap_f32_boundary(
        &self,
        other: &Self,
    ) -> Result<bool, ParameterF32BoundaryOverlapError> {
        use ParameterF32BoundaryOverlapError as Error;
        let counts = [
            count(&self.outer, &self.holes, self.tolerance)?,
            count(&other.outer, &other.holes, other.tolerance)?,
        ];
        if counts[0]
            .checked_add(counts[1])
            .is_none_or(|n| n > MAX_VERTICES)
            || counts[0]
                .checked_mul(counts[1])
                .is_none_or(|n| n > MAX_CANDIDATES)
        {
            return Err(Error::ComplexityLimit);
        }
        let mut charged = 0usize;
        let mut work = |amount: usize| {
            charged = charged.checked_add(amount).ok_or(Error::ComplexityLimit)?;
            if charged > MAX_CANDIDATES {
                Err(Error::ComplexityLimit)
            } else {
                Ok(())
            }
        };
        let first = triangulate(self, &mut work)?;
        let second = triangulate(other, &mut work)?;
        let pairs = first
            .len()
            .checked_mul(second.len())
            .ok_or(Error::ComplexityLimit)?;
        // 先收费再查任何三角对；不因早命中而绕过本次候选准入。
        work(pairs)?;
        for a in &first {
            for b in &second {
                if open_triangles_overlap_f32(*a, *b).map_err(Error::Triangle)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

fn count(
    outer: &[[f32; 2]],
    holes: &[Vec<[f32; 2]>],
    tolerance: f32,
) -> Result<usize, ParameterF32BoundaryOverlapError> {
    use ParameterF32BoundaryOverlapError as Error;
    if !tolerance.is_finite() || tolerance <= 0. || outer.len() < 3 {
        return Err(Error::InvalidInput);
    }
    let mut count = 0usize;
    for ring in core::iter::once(outer).chain(holes.iter().map(Vec::as_slice)) {
        if ring.len() < 3 {
            return Err(Error::InvalidInput);
        }
        count = count
            .checked_add(ring.len())
            .ok_or(Error::ComplexityLimit)?;
        if count > MAX_VERTICES {
            return Err(Error::ComplexityLimit);
        }
        if ring.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Error::InvalidInput);
        }
    }
    Ok(count)
}

fn triangulate(
    domain: &TessellatedParameterFace,
    work: &mut impl FnMut(usize) -> Result<(), ParameterF32BoundaryOverlapError>,
) -> Result<Vec<[[f32; 2]; 3]>, ParameterF32BoundaryOverlapError> {
    let ring = |points: &[[f32; 2]]| {
        points
            .iter()
            .map(|&point| PlanarPolygonVertex {
                point: point.map(f64::from),
                payload: point,
            })
            .collect::<Vec<_>>()
    };
    triangulate_planar_polygon_with_work_and_boundary::<CertifiedF32Boundary, _, _>(
        &ring(&domain.outer),
        &domain
            .holes
            .iter()
            .map(|points| ring(points))
            .collect::<Vec<_>>(),
        PolygonTriangulationOptions {
            distance_tolerance: f64::from(domain.tolerance),
        },
        work,
    )
    .map_err(|error| match error {
        PolygonWorkError::Geometry(error) => ParameterF32BoundaryOverlapError::Polygon(error),
        PolygonWorkError::Stopped(error) => error,
    })
}

#[cfg(test)]
#[path = "f32_boundary/tests.rs"]
mod tests;
