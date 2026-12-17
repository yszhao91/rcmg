//! 在弯曲平面二维偏移，沿旋转轴保留高度。只按相邻切线做最小旋转。
use super::*;
use rcmg_core::Quat;
use rcmg_curve::{
    fillet::constant_fillet,
    offset::stroke::{StrokeOptions, offset_join_points},
};

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub x: Point,
    pub y: Point,
    pub t: Point,
}
impl Frame {
    fn new(t: Point, x: Point) -> ResultOf<Self> {
        let x = x - t * t.dot(x);
        if !x.length().is_finite() || x.length() < 1e-12 {
            return Err("初始横轴平行路径或不可表示");
        }
        let x = x.normalize();
        Ok(Self {
            x,
            y: t.cross(x),
            t,
        })
    }
    fn offset(self, p: Local) -> Point {
        self.x * p.x + self.y * p.y
    }
}
#[derive(Clone, Copy)]
pub(super) struct Orbit {
    pub origin: Point,
    pub axis: Point,
    pub angle: f64,
}
pub(super) struct Bend {
    pub before: Frame,
    pub after: Frame,
    pub axis: Point,
    pub radial: Local,
    pub style: SweepCorner,
    pub orbit: Option<Orbit>,
    start: Point,
    end: Point,
    inside: f64,
    extension: f64,
}
pub(super) struct Plan {
    pub first: Frame,
    pub bends: Vec<Bend>,
}
pub(super) struct Piece {
    pub from: Vec<Point>,
    pub to: Vec<Point>,
    pub orbit: Option<Orbit>,
    pub tangent: Point,
    pub index: usize,
    pub corner: bool,
}
pub(super) fn plan(r: &ExactPolylineSweepRequest<'_>) -> ResultOf<Plan> {
    let path = r.path_m;
    if path.len() < 2
        || path.len() > 2048
        || r.path_source.trim().is_empty()
        || (r.corners.len() != 1 && r.corners.len() != path.len() - 2)
        || !r.tolerance_m.is_finite()
        || r.tolerance_m < 1e-9
        || (path[0] - path[path.len() - 1]).length() <= r.tolerance_m
    {
        return Err("折线路径、容差或拐点策略数量无效");
    }
    for mode in r.corners {
        match mode {
            SweepCorner::Fillet { radius_m }
                if !radius_m.is_finite() || *radius_m <= r.tolerance_m =>
            {
                return Err("弯道半径须大于容差");
            }
            SweepCorner::Join(j) => {
                j.effective(1.).map_err(|_| "尖长比上限无效")?;
            }
            _ => {}
        }
    }
    let directions = path
        .windows(2)
        .map(|p| {
            let v = p[1] - p[0];
            if !v.length().is_finite() || v.length() <= r.tolerance_m {
                return Err("非有限或零长路径段");
            }
            Ok(v.normalize())
        })
        .collect::<ResultOf<Vec<_>>>()?;
    let first = Frame::new(directions[0], r.profile_x)?;
    let mut before = first;
    let mut bends = Vec::new();
    for (i, points) in path.windows(3).enumerate() {
        let p = points[1];
        let t = directions[i + 1];
        let cross = before.t.cross(t);
        let sin = cross.length();
        let cos = before.t.dot(t).clamp(-1., 1.);
        if cos <= -1. + 1e-14 {
            return Err("折返路径没有唯一转角");
        }
        let axis = if sin <= 1e-13 { before.y } else { cross / sin };
        let angle = sin.atan2(cos);
        let after = Frame::new(t, Quat::from_axis_angle(axis, angle) * before.x)?;
        let outward = before.t.cross(axis);
        let radial = Local::new(outward.dot(before.x), outward.dot(before.y));
        let mode = r.corners[if r.corners.len() == 1 { 0 } else { i }];
        let mut bend = Bend {
            before,
            after,
            radial,
            axis,
            start: p,
            end: p,
            style: mode,
            inside: 0.,
            extension: 0.,
            orbit: None,
        };
        if sin <= 1e-13 {
            bend.style = SweepCorner::Join(OffsetJoin::Miter { limit: 1. });
        } else {
            let orbit = Orbit {
                origin: p,
                axis,
                angle,
            };
            match mode {
                SweepCorner::Fillet { radius_m } => {
                    let fillet = constant_fillet(points[0], p, points[2], radius_m)
                        .map_err(|_| "相切半径超出邻段长度")?
                        .ok_or("无效弯道角")?;
                    bend.start = fillet.start;
                    bend.end = fillet.end;
                    bend.orbit = Some(Orbit {
                        origin: fillet.arc.center,
                        ..orbit
                    });
                }
                SweepCorner::Join(j) => {
                    let style = j.effective(cos).map_err(|_| "偏移角无效")?;
                    bend.style = SweepCorner::Join(style);
                    let tri = [
                        Local::new(-1., 0.),
                        Local::new(0., 0.),
                        Local::new(cos, sin),
                    ];
                    let opts = StrokeOptions {
                        join: style,
                        ..Default::default()
                    };
                    bend.inside =
                        -offset_join_points(tri, -1., opts).map_err(|_| "内侧求交失败")?[0].x;
                    if style == OffsetJoin::Round {
                        bend.orbit = Some(orbit);
                    } else {
                        bend.extension =
                            offset_join_points(tri, 1., opts).map_err(|_| "外侧求交失败")?[0].x;
                    }
                }
            }
        }
        bends.push(bend);
        before = after;
    }
    Ok(Plan { first, bends })
}
impl Bend {
    pub fn split(&self) -> bool {
        matches!(
            self.style,
            SweepCorner::Join(OffsetJoin::Round | OffsetJoin::Square | OffsetJoin::Bevel)
        )
    }
    fn at(&self, p: Local, tol: f64) -> ResultOf<(Point, Point)> {
        let d = p.dot(self.radial);
        let offset = self.before.offset(p);
        if let SweepCorner::Fillet { radius_m } = self.style {
            if radius_m + d <= tol {
                return Err("弯道内轨越过旋转轴或半径过小");
            }
            return Ok((self.start + offset, self.end + self.after.offset(p)));
        }
        if d.abs() <= tol && self.split() {
            let pole = self.start + self.axis * self.axis.dot(offset);
            return Ok((pole, pole));
        }
        if d < 0. || !self.split() {
            let q = self.start + offset + self.before.t * (d * self.inside);
            return Ok((q, q));
        }
        Ok((
            self.start + offset + self.before.t * (d * self.extension),
            self.end + self.after.offset(p) - self.after.t * (d * self.extension),
        ))
    }
}
pub(super) fn evaluate(
    r: &ExactPolylineSweepRequest<'_>,
    plan: &Plan,
    section: &profile::Section,
) -> ResultOf<Vec<Piece>> {
    let mut frame = plan.first;
    let mut prev = section
        .points
        .iter()
        .map(|&p| r.path_m[0] + frame.offset(p))
        .collect::<Vec<_>>();
    let mut result = Vec::new();
    for i in 0..=plan.bends.len() {
        let (start, end): (Vec<_>, Vec<_>) = if let Some(b) = plan.bends.get(i) {
            section
                .points
                .iter()
                .map(|&p| b.at(p, r.tolerance_m))
                .collect::<ResultOf<Vec<_>>>()?
                .into_iter()
                .unzip()
        } else {
            (
                section
                    .points
                    .iter()
                    .map(|&p| r.path_m[i + 1] + frame.offset(p))
                    .collect(),
                Vec::new(),
            )
        };
        let spans = prev
            .iter()
            .zip(&start)
            .map(|(a, b)| (*b - *a).dot(frame.t))
            .collect::<Vec<_>>();
        if spans.iter().any(|s| !s.is_finite() || *s <= r.tolerance_m) {
            if !prev
                .iter()
                .zip(&start)
                .all(|(a, b)| (*a - *b).length() <= r.tolerance_m)
            {
                return Err("内轨倒退或相邻转角裁剪重叠");
            }
        } else {
            result.push(Piece {
                from: prev,
                to: start.clone(),
                orbit: None,
                tangent: frame.t,
                index: i,
                corner: false,
            });
        }
        if let Some(b) = plan.bends.get(i) {
            if start != end {
                result.push(Piece {
                    from: start,
                    to: end.clone(),
                    orbit: b.orbit,
                    tangent: frame.t,
                    index: i + 1,
                    corner: true,
                });
            }
            frame = b.after;
        }
        prev = end;
    }
    if result.is_empty() {
        return Err("扫掠未产生有效区间");
    }
    Ok(result)
}
