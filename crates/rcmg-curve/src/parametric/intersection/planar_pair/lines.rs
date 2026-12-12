//! 同一次Geometry证据的曲线投影；不复制线相交/共线/参数舍入算法。
use super::*;
use crate::IntersectionType;
use rcmg_geometry::line_incidence::{
    CertifiedLineIntersection, LineIncidenceError, LineIncidenceExact,
    certify_line_incidence_exact_f32,
};

pub(super) fn query(
    a: &ParametricCurve,
    b: &ParametricCurve,
    tolerance: f32,
) -> Result<Option<Report<f32>>, Error> {
    let (
        ParametricCurve::Line { start: aa, end: ab },
        ParametricCurve::Line { start: ba, end: bb },
    ) = (a, b)
    else {
        return Ok(None);
    };
    let first = [[aa.x, aa.y], [ab.x, ab.y]];
    let second = [[ba.x, ba.y], [bb.x, bb.y]];
    // 常量XY轨迹不是非法原曲线；留给候选入口，不能把退化认证错误伪装为空关系。
    if first[0] == first[1] || second[0] == second[1] {
        return Ok(None);
    }
    let ranges = [a.domain(), b.domain()];
    let mut report = Report {
        intersections: Vec::new(),
        unresolved: Vec::new(),
        visited_regions: 1,
    };
    match certify_line_incidence_exact_f32(first, second) {
        Ok(LineIncidenceExact::Disjoint) => {}
        Ok(LineIncidenceExact::Point(proof)) => {
            if let Some(hit) = project(proof, false, tolerance, [first, second])? {
                report.intersections.push(hit);
            } else {
                report.unresolved.push(UnresolvedCurveRegion {
                    ranges,
                    reason: UnresolvedReason::ParameterResolution,
                });
            }
        }
        Ok(LineIncidenceExact::Overlap(proof)) => {
            for end in proof.into_ends() {
                if let Some(hit) = project(end, true, tolerance, [first, second])? {
                    report.intersections.push(hit)
                }
            }
            // 两个Overlap边界点不是连续重叠区间的完整空间覆盖。
            report.unresolved.push(UnresolvedCurveRegion {
                ranges,
                reason: UnresolvedReason::UncertifiedCoverage,
            });
        }
        Err(LineIncidenceError::InvalidInput) => return Err(Error::InvalidInput),
        Err(LineIncidenceError::Uncertain) => report.unresolved.push(UnresolvedCurveRegion {
            ranges,
            reason: UnresolvedReason::UncertifiedCoverage,
        }),
    }
    Ok(Some(report))
}
fn project(
    proof: CertifiedLineIntersection,
    overlap: bool,
    tolerance: f32,
    sources: [[[f32; 2]; 2]; 2],
) -> Result<Option<IntersectionPoint<f32>>, Error> {
    let [x, y] = proof.round_point().map_err(|_| Error::NumericalRange)?;
    let hit = IntersectionPoint {
        point: XYZ::new(x, y, 0.),
        t1: proof
            .round_parameter(0, [0., 1.])
            .map_err(|_| Error::NumericalRange)?,
        t2: Some(
            proof
                .round_parameter(1, [0., 1.])
                .map_err(|_| Error::NumericalRange)?,
        ),
        intersection_type: if overlap {
            IntersectionType::Overlap
        } else {
            let unit = |line: [[f32; 2]; 2]| {
                let d = [0, 1].map(|i| f64::from(line[1][i]) - f64::from(line[0][i]));
                let n = rcmg_core::reduction::norm(d.into_iter());
                d.map(|x| x / n)
            };
            let [a, b] = sources.map(unit);
            if (a[0] * b[0] + a[1] * b[1]).abs() >= 0.99 {
                IntersectionType::Tangent
            } else {
                IntersectionType::Transversal
            }
        },
    };
    // 原交点坐标证书控制真正的舍入误差；近并行不能靠两条曲线的小残差冒充根坐标精度。
    use rcmg_scalar::Interval64;
    let mut square = Interval64::point(0.).map_err(|_| Error::NumericalRange)?;
    for (bounds, coordinate) in proof.point_bounds().into_iter().zip([x, y]) {
        let delta = bounds.sub_outward(
            Interval64::point(f64::from(coordinate)).map_err(|_| Error::NumericalRange)?,
        );
        square = square.add_outward(delta.mul_outward(delta));
    }
    let limit = f64::from(tolerance) * f64::from(tolerance);
    if square.upper() > limit {
        return Ok(None);
    }
    for (line, t) in sources
        .into_iter()
        .zip([hit.t1, hit.t2.expect("同次双参数")])
    {
        let p = |value: f64| Interval64::point(value).map_err(|_| Error::NumericalRange);
        let t = p(f64::from(t))?;
        let u = p(1.)?.sub_outward(t);
        let mut square = p(0.)?;
        for axis in 0..2 {
            let value = p(f64::from(line[0][axis]))?
                .mul_outward(u)
                .add_outward(p(f64::from(line[1][axis]))?.mul_outward(t));
            let delta = value.sub_outward(p(f64::from([x, y][axis]))?);
            square = square.add_outward(delta.mul_outward(delta));
        }
        if square.upper() > limit {
            return Ok(None);
        }
    }
    Ok(Some(hit))
}
