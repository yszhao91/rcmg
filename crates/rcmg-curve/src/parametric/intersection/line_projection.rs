//! 同一Geometry存储证据与Curve局部接触分类；供有限/无界线入口共用。
use crate::{CurveIntersectionError as Error, IntersectionPoint, IntersectionType};
use rcmg_core::XYZ;
use rcmg_geometry::line_incidence::CertifiedLineIntersection;
pub(super) fn project(
    proof: CertifiedLineIntersection,
    overlap: bool,
    tolerance: f32,
    sources: [[[f32; 2]; 2]; 2],
) -> Result<Option<IntersectionPoint<f32>>, Error> {
    let Some(rounded) = proof
        .round_within(tolerance)
        .map_err(|_| Error::NumericalRange)?
    else {
        return Ok(None);
    };
    let [x, y] = rounded.point;
    let hit = IntersectionPoint {
        point: XYZ::new(x, y, 0.),
        t1: rounded.parameters[0],
        t2: Some(rounded.parameters[1]),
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
    Ok(Some(hit))
}
