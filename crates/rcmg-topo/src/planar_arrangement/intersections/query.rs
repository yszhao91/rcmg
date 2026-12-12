//! collect及增量失效共用的原query写入；认证Line不先经过默认近似overlap/miss。
use super::super::connections::{PlanarConnectionPolicy, project_curve};
use super::*;
use rcmg_geometry::line_incidence::{
    CertifiedLineIntersection, ExactLineParameter, LineIncidenceExact,
    certify_line_incidence_exact_f32,
};

#[derive(Debug, Clone)]
pub(in crate::planar_arrangement) struct LineEvidence {
    pub parameters: [ExactLineParameter; 2],
    pub point_bounds: [rcmg_scalar::Interval64; 2],
}
pub(in crate::planar_arrangement) fn self_query<I, C, P>(
    records: &mut PlanarIntersectionRecords<I>,
    input: (&I, &C),
    tolerance: f32,
    policy: &P,
) where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    if P::CERTIFIED_LINES {
        if project_curve(input.0, input.1, policy).is_err() {
            records
                .uncertified
                .insert((input.0.clone(), input.0.clone()));
        }
        return;
    }
    let key = (input.0.clone(), input.0.clone());
    let mut report = match input.1.self_intersections(tolerance) {
        Ok(report) => report,
        Err(error) => {
            records.query_coverage.insert(key, Err(error));
            return;
        }
    };
    let mut hits = Vec::new();
    let mut rejected = false;
    for hit in report.intersections {
        let Some(t2) = hit.t2 else {
            records
                .query_coverage
                .insert(key, Err(rcmg_curve::CurveIntersectionError::InvalidInput));
            return;
        };
        let projected = PlanarCurveIntersection {
            point: [hit.point.x, hit.point.y],
            first_parameter: hit.t1,
            second_parameter: t2,
            tangent: hit.intersection_type != rcmg_curve::IntersectionType::Transversal,
        };
        if intersection_matches(input.1, input.1, &projected, tolerance) {
            hits.push(projected);
        } else {
            rejected = true;
        }
    }
    if rejected {
        report.unresolved.push(rcmg_curve::UnresolvedCurveRegion {
            ranges: [input.1.parameter_range(); 2],
            reason: rcmg_curve::UnresolvedReason::UncertifiedCoverage,
        });
    }
    if !report.unresolved.is_empty() {
        records.query_coverage.insert(key, Ok(report.unresolved));
    }
    if !hits.is_empty() {
        records.self_hits.insert(input.0.clone(), hits);
    }
}
pub(in crate::planar_arrangement) fn pair_query<I, C, P>(
    records: &mut PlanarIntersectionRecords<I>,
    a: (&I, &C),
    b: (&I, &C),
    tolerance: f32,
    policy: &P,
    storage_port_limit: usize,
) where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let (first, second, reversed) = if a.0 <= b.0 {
        (a.0, b.0, false)
    } else {
        (b.0, a.0, true)
    };
    let key = || -> (I, I) { (first.clone(), second.clone()) };
    if !P::CERTIFIED_LINES {
        if a.1.overlaps(b.1, tolerance) {
            records.overlaps.insert(key());
            return;
        }
        let mut report = match a.1.intersections(b.1, tolerance) {
            Ok(report) => report,
            Err(error) => {
                records.query_coverage.insert(key(), Err(error));
                return;
            }
        };
        let mut hits = Vec::new();
        let mut rejected = false;
        for hit in report.intersections {
            let Some(t2) = hit.t2 else {
                // 这不是合法的曲线对报告；不能把误传的平面结果静默变成空相交。
                records
                    .query_coverage
                    .insert(key(), Err(rcmg_curve::CurveIntersectionError::InvalidInput));
                return;
            };
            let hit = PlanarCurveIntersection {
                point: [hit.point.x, hit.point.y],
                first_parameter: hit.t1,
                second_parameter: t2,
                tangent: hit.intersection_type != rcmg_curve::IntersectionType::Transversal,
            };
            if intersection_matches(a.1, b.1, &hit, tolerance) {
                hits.push(hit)
            } else {
                rejected = true
            }
        }
        if rejected {
            // 原防御式admission仍不允许坏点切图，但丢弃点后不能保留“完整无交”的假证书。
            report.unresolved.push(rcmg_curve::UnresolvedCurveRegion {
                ranges: [a.1.parameter_range(), b.1.parameter_range()],
                reason: rcmg_curve::UnresolvedReason::UncertifiedCoverage,
            });
        }
        if !report.unresolved.is_empty() {
            let mut ranges = report.unresolved;
            if reversed {
                for region in &mut ranges {
                    region.ranges.swap(0, 1);
                }
            }
            records.query_coverage.insert(key(), Ok(ranges));
        }
        if reversed {
            swap_parameters(&mut hits);
        }
        if !hits.is_empty() {
            records.pair_hits.insert(key(), hits);
        }
        return;
    }
    let mut relation = match exact_query(a, b, policy) {
        Ok(value) => value,
        Err(()) => {
            records.uncertified.insert(key());
            return;
        }
    };
    if reversed {
        for (hit, evidence) in relation.rows_mut() {
            swap_parameters(core::slice::from_mut(hit));
            evidence.parameters.swap(0, 1);
        }
    }
    // slot恒沿canonical pair第一source的exact参数升序；不能用RN点排序。
    if let ExactPair::Overlap(rows) = &mut relation
        && rows[0].1.parameters[0]
            .compare(&rows[1].1.parameters[0])
            .is_gt()
    {
        rows.swap(0, 1);
    }
    let pair = key();
    if records
        .admit_pair(&pair, relation.rows_mut().len(), storage_port_limit)
        .is_err()
    {
        records.uncertified.insert(pair);
        return;
    }
    records.line_evidence.remove(&pair);
    records.overlap_evidence.remove(&pair);
    match relation {
        ExactPair::Disjoint => {
            records.pair_hits.remove(&pair);
        }
        ExactPair::Point((hit, evidence)) => {
            records.pair_hits.insert(pair.clone(), vec![hit]);
            records.line_evidence.insert(pair, evidence);
        }
        ExactPair::Overlap([(first, a), (second, b)]) => {
            records.pair_hits.insert(pair.clone(), vec![first, second]);
            records.overlap_evidence.insert(pair, [a, b]);
        }
    }
}

enum ExactPair {
    Disjoint,
    Point((PlanarCurveIntersection, LineEvidence)),
    Overlap([(PlanarCurveIntersection, LineEvidence); 2]),
}
impl ExactPair {
    fn rows_mut(&mut self) -> &mut [(PlanarCurveIntersection, LineEvidence)] {
        match self {
            Self::Disjoint => &mut [],
            Self::Point(value) => core::slice::from_mut(value),
            Self::Overlap(rows) => rows,
        }
    }
}

fn exact_query<I, C, P>(a: (&I, &C), b: (&I, &C), policy: &P) -> Result<ExactPair, ()>
where
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let a = project_curve(a.0, a.1, policy).map_err(|_| ())?.points;
    let b = project_curve(b.0, b.1, policy).map_err(|_| ())?.points;
    match certify_line_incidence_exact_f32(a, b).map_err(|_| ())? {
        LineIncidenceExact::Disjoint => Ok(ExactPair::Disjoint),
        LineIncidenceExact::Point(evidence) => point(evidence, false).map(ExactPair::Point),
        LineIncidenceExact::Overlap(overlap) => {
            let [first, second] = overlap.into_ends().map_err(|_| ())?;
            Ok(ExactPair::Overlap([
                point(first, true)?,
                point(second, true)?,
            ]))
        }
    }
}
fn point(
    evidence: CertifiedLineIntersection,
    tangent: bool,
) -> Result<(PlanarCurveIntersection, LineEvidence), ()> {
    let point = evidence.round_point().map_err(|_| ())?;
    let first_parameter = evidence.round_parameter(0, [0., 1.]).map_err(|_| ())?;
    let second_parameter = evidence.round_parameter(1, [0., 1.]).map_err(|_| ())?;
    let point_bounds = evidence.point_bounds();
    let parameters = evidence.into_parameters();
    Ok((
        PlanarCurveIntersection {
            point,
            first_parameter,
            second_parameter,
            tangent,
        },
        LineEvidence {
            parameters,
            point_bounds,
        },
    ))
}
