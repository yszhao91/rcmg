//! 两侧以最大偏距规划站点，内轨按比例共用同一组转角参数。
use super::{
    EPS_M, JoinedSweepError as Error, MAX_STATIONS_X_SECTION,
    section::{Section, normalized},
};
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_curve::offset::stroke::{OffsetJoin, StrokeError, StrokeOptions, offset_join_points};
use rcmg_geometry::Polygon2;

pub(super) struct Station {
    pub origin: XY<f64>,
    left: XY<f64>,
    right: XY<f64>,
}
impl Station {
    pub fn at(&self, x: f64) -> XY<f64> {
        self.origin
            + if x < 0. {
                self.left * (-x)
            } else {
                self.right * x
            }
    }
    fn end(origin: XY<f64>, direction: XY<f64>) -> Self {
        let right = XY::new(direction.y, -direction.x);
        Self {
            origin,
            right,
            left: right * (-1.),
        }
    }
}
fn direction(a: XY<f64>, b: XY<f64>) -> Result<XY<f64>, Error> {
    let d = b - a;
    let length = rcmg_scalar::Root::hypot(d.x, d.y);
    if !length.is_finite() || length <= EPS_M {
        return Err(Error::InvalidPath);
    }
    Ok(d / length)
}

pub(super) fn build(
    path: &[XY<f64>],
    joins: &[OffsetJoin],
    tolerance: f64,
    section: &Section,
) -> Result<Vec<Station>, Error> {
    if path.len() < 2
        || (joins.len() != 1 && joins.len() != path.len() - 2)
        || !tolerance.is_finite()
        || tolerance <= 0.
        || joins
            .iter()
            .any(|j| matches!(j,OffsetJoin::Miter{limit} if !limit.is_finite() || *limit<1.))
    {
        return Err(Error::InvalidPath);
    }
    let limit = MAX_STATIONS_X_SECTION / section.points.len();
    if path.len() > limit || path.len() > 100_000 {
        return Err(Error::BudgetExceeded);
    }
    let mut stations = Vec::with_capacity(path.len());
    let mut incoming = direction(path[0], path[1])?;
    stations.push(Station::end(path[0], incoming));
    let [lo, hi] = section.bounds;
    let radius = lo.abs().max(hi.abs());
    for (i, triple) in path.windows(3).enumerate() {
        let [a, p, b] = [triple[0], triple[1], triple[2]];
        let outgoing = direction(p, b)?;
        if incoming.dot(outgoing) <= -1.0 + 1e-14 {
            return Err(Error::InvalidPath);
        }
        let options = StrokeOptions {
            join: if joins.len() == 1 { joins[0] } else { joins[i] },
            arc_tolerance_m: tolerance,
            max_generated_vertices: limit.saturating_sub(stations.len() + 1),
            ..Default::default()
        };
        let offsets = |d| {
            offset_join_points([a, p, b], d, options).map_err(|err| match err {
                StrokeError::BudgetExceeded => Error::BudgetExceeded,
                StrokeError::NumericResolution => Error::NumericResolution,
                _ => Error::InvalidPath,
            })
        };
        let left = offsets(-radius)?;
        let right = offsets(radius)?;
        let count = if lo >= 0. {
            right.len()
        } else if hi <= 0. {
            left.len()
        } else {
            left.len().max(right.len())
        };
        for k in 0..count {
            let station = Station {
                origin: p,
                left: left[k.min(left.len() - 1)] / radius,
                right: right[k.min(right.len() - 1)] / radius,
            };
            if k == 0 {
                check_span(&stations, &station, incoming, section.bounds)?;
            }
            stations.push(station);
        }
        incoming = outgoing;
    }
    let end = Station::end(path[path.len() - 1], incoming);
    check_span(&stations, &end, incoming, section.bounds)?;
    stations.push(end);
    // 两条极轨和端截线围成扫掠包络。非相邻段相撞时不能只焊接索引伪造实体。
    let mut outline = Vec::new();
    for station in &stations {
        outline.push(station.at(hi));
    }
    for station in stations.iter().rev() {
        outline.push(station.at(lo));
    }
    outline.dedup();
    normalized(&[Polygon2::new(outline)], Error::OverlappingPath)?;
    Ok(stations)
}

fn check_span(
    stations: &[Station],
    end: &Station,
    tangent: XY<f64>,
    bounds: [f64; 2],
) -> Result<(), Error> {
    let start = stations.last().ok_or(Error::InvalidPath)?;
    for x in bounds {
        let span = (end.at(x) - start.at(x)).dot(tangent);
        if !span.is_finite() || span <= EPS_M {
            return Err(Error::OverlappingPath);
        }
    }
    Ok(())
}
