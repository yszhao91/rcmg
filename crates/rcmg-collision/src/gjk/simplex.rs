//! 固定四点工作集；最近点复用 Geometry，不另写线段/三角形距离核。
use super::support::finite;
use rcmg_core::XYZ;
use rcmg_geometry::certified_predicates::{PredicateSign, orient3d_sign};
use rcmg_geometry::segment_pair::closest_segment_pair;
use rcmg_geometry::{Point3, Triangle3};

pub(super) struct Simplex {
    pub points: [XYZ<f64>; 4],
    pub len: usize,
}

impl Simplex {
    pub fn new() -> Self {
        Self {
            points: [XYZ::new(0.0, 0.0, 0.0); 4],
            len: 0,
        }
    }

    pub fn contains(&self, point: XYZ<f64>) -> bool {
        self.points[..self.len].contains(&point)
    }

    /// 精确包含只针对已计算的工作点；不是原始曲面精确证书。
    pub fn project_reduce(&mut self) -> Result<XYZ<f64>, ()> {
        let zero = XYZ::new(0.0, 0.0, 0.0);
        if self.len == 4 && contains_origin(self.points)? {
            return Ok(zero);
        }
        let mut best = self.points[0];
        let mut distance = best.dot(best);
        let mut mask = 1_u8;
        let mut consider = |point: XYZ<f64>, candidate: u8| -> Result<(), ()> {
            let next = point.dot(point);
            if !finite(point) || !next.is_finite() {
                return Err(());
            }
            if next < distance {
                best = point;
                distance = next;
                mask = candidate;
            }
            Ok(())
        };
        for i in 1..self.len {
            consider(self.points[i], 1 << i)?;
        }
        for i in 0..self.len {
            for j in i + 1..self.len {
                let pair = closest_segment_pair(self.points[i], self.points[j], zero, zero);
                let t = pair.parameters[0];
                let subset = if t == 0.0 {
                    1 << i
                } else if t == 1.0 {
                    1 << j
                } else {
                    (1 << i) | (1 << j)
                };
                consider(pair.points[0], subset)?;
            }
        }
        for i in 0..self.len {
            for j in i + 1..self.len {
                for k in j + 1..self.len {
                    let triangle = Triangle3::new(
                        Point3::from_xyz(self.points[i]),
                        Point3::from_xyz(self.points[j]),
                        Point3::from_xyz(self.points[k]),
                    );
                    let p = triangle.closest_point(&Point3::from_xyz(zero));
                    consider(
                        XYZ::new(p.x(), p.y(), p.z()),
                        (1 << i) | (1 << j) | (1 << k),
                    )?;
                }
            }
        }
        let mut count = 0;
        for i in 0..self.len {
            if mask & (1 << i) != 0 {
                self.points[count] = self.points[i];
                count += 1;
            }
        }
        self.len = count;
        Ok(best)
    }
}

fn contains_origin(points: [XYZ<f64>; 4]) -> Result<bool, ()> {
    let p = points.map(|p| [p.x, p.y, p.z]);
    let volume = orient3d_sign(p[0], p[1], p[2], p[3]).map_err(|_| ())?.sign;
    if volume == PredicateSign::Zero {
        return Ok(false);
    }
    for i in 0..4 {
        let mut q = p;
        q[i] = [0.0; 3];
        let side = orient3d_sign(q[0], q[1], q[2], q[3]).map_err(|_| ())?.sign;
        if side != PredicateSign::Zero && side != volume {
            return Ok(false);
        }
    }
    Ok(true)
}
