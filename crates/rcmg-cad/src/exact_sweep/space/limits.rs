//! 各直段及转角包络的分离检验。旋转轨迹由端点和两条切线交点形成的三角形包住。
use super::*;
use rcmg_geometry::segment_pair::closest_segment_pair;

struct Envelope {
    points: Vec<Point>,
    start: Point,
    end: Point,
}
impl Envelope {
    fn of(piece: &plan::Piece) -> Self {
        let mut points = piece.from.clone();
        points.extend_from_slice(&piece.to);
        if let Some(o) = piece.orbit {
            for (&a, &b) in piece.from.iter().zip(&piece.to) {
                if a != b {
                    let arm = a - o.origin;
                    points.push(a + o.axis.cross(arm) * (o.angle / 2.).tan());
                }
            }
        }
        let mean = |v: &[Point]| {
            v.iter().copied().fold(Point::new(0., 0., 0.), |a, b| a + b) / v.len() as f64
        };
        Self {
            points,
            start: mean(&piece.from),
            end: mean(&piece.to),
        }
    }
    fn range(&self, axis: Point) -> (f64, f64) {
        self.points
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), &p| {
                let n = axis.dot(p);
                (min.min(n), max.max(n))
            })
    }
}

pub(super) fn separate(pieces: &[plan::Piece], tol: f64) -> ResultOf<()> {
    let bounds = pieces.iter().map(Envelope::of).collect::<Vec<_>>();
    let mut work = 0;
    for (i, a) in bounds.iter().enumerate() {
        for (j, b) in bounds.iter().enumerate().skip(i + 2) {
            let (p, q) = (&pieces[i], &pieces[j]);
            // 同一折点两侧直段的相接已由截面交线与内轨单调性检验。
            if !p.corner && !q.corner && q.index == p.index + 1 {
                continue;
            }
            let [u, v] = closest_segment_pair(a.start, a.end, b.start, b.end).points;
            let axes = [
                p.tangent,
                q.tangent,
                p.tangent.cross(q.tangent),
                v - u,
                Point::X,
                Point::Y,
                Point::Z,
                b.start - a.end,
            ];
            let mut clear = false;
            for axis in axes {
                if axis.length() <= 1e-12 {
                    continue;
                }
                work += a.points.len() + b.points.len();
                if work > 4_000_000 {
                    return Err("非邻接包络检验超出工作预算");
                }
                let axis = axis.normalize();
                let (l, h) = a.range(axis);
                let (s, t) = b.range(axis);
                if h + tol < s || t + tol < l {
                    clear = true;
                    break;
                }
            }
            if !clear {
                return Err("非邻接扫掠段包络相交或无法证明分离");
            }
        }
    }
    Ok(())
}
